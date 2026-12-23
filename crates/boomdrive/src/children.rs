//! The runner's children: each process that the runner starts goes
//! through weir-resident's one child call, as the leader of a process
//! group of its own, with its record in `children/` of the data directory
//! written before its program runs, under the runner's bound, and ends
//! with the runner
//! (the-runners-processes-go-through-weir-residents-child-call).
//!
//! `boomdrive run` owns its [`Children`] on the data directory once it
//! holds the data directory's lock, and the owning sweeps each group that
//! an earlier runner left. A call that runs to its end goes through the
//! plain `Children`. A call to a remote, and crew's command, go through
//! [`Halting`], which also ends the call at the runner's halt, which the
//! runner's stop sets. A command with no runtime, `boomdrive setup`,
//! `enroll` or `forge-token`, starts its processes through [`direct`].

use std::fmt;
use std::fs;
use std::future::Future;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{Arc, Mutex, PoisonError};

use tokio::runtime::Handle;
use tokio::sync::oneshot;
use weir_bounded::{taken, Halt};
use weir_resident::children::{Call, Child, Children, Direct, Ended, Exit, Run, Stopped};
use weir_resident::tasks::Tasks;

/// The most children the runner runs at one time. Each child is held by
/// one of the runner's threads, and the runner's work bounds those: one
/// keeping pass, one thread for each part, one for each want in flight
/// under Flume's room, and one for each open terminal. A call past the
/// bound waits for a place.
pub const CHILDREN: usize = 64;

/// The runner's children on the state folder `state`, under `tasks`, at
/// most `bound` at one time: [`CHILDREN`] for the runner, or a test's
/// bound. Makes `children/` in the folder, and sweeps each group that a
/// runner that has ended left there, before the first child. Runs on the
/// runner's edge.
pub async fn own(state: &Path, tasks: &Tasks, bound: usize) -> io::Result<Children> {
    Children::own(state, tasks, bound).await
}

/// The child call of a command with no runtime, on the data directory
/// `data`, which it makes where it does not stand: each child's record is
/// in its `children/`, and names the command's own process.
pub fn direct(data: &Path) -> io::Result<Direct> {
    fs::create_dir_all(data).map_err(|error| {
        io::Error::new(
            error.kind(),
            format!(
                "the data directory {} cannot be made: {error}",
                data.display()
            ),
        )
    })?;
    Direct::new(data)
}

/// The child call of a command with no runtime, made on the data
/// directory `data` just before its first child starts, by [`direct`], so
/// a command that starts no process makes nothing there.
pub struct Deferred {
    data: PathBuf,
    made: Mutex<Option<Direct>>,
}

impl fmt::Debug for Deferred {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Deferred")
            .field("data", &self.data)
            .finish_non_exhaustive()
    }
}

impl Deferred {
    /// The child call on the data directory `data`, not yet made.
    pub fn on(data: &Path) -> Deferred {
        Deferred {
            data: data.to_path_buf(),
            made: Mutex::new(None),
        }
    }
}

impl Run for Deferred {
    fn output(&self, call: Call) -> io::Result<Ended> {
        let direct = {
            let mut made = self.made.lock().unwrap_or_else(PoisonError::into_inner);
            match &*made {
                Some(direct) => direct.clone(),
                None => made.insert(direct(&self.data)?).clone(),
            }
        };
        direct.output(call)
    }
}

/// The runner's children on its edge, for a caller that holds a child's
/// pipes or signals it: Flume's relay of a terminal, and sluice's ask of a
/// preview. Its calls run from a thread of the runner's own.
#[derive(Clone, Debug)]
pub struct OnEdge {
    children: Children,
    edge: Handle,
}

impl OnEdge {
    /// `children`, on the runtime `edge` names.
    pub fn new(children: Children, edge: Handle) -> OnEdge {
        OnEdge { children, edge }
    }

    /// Starts `call` through the children, waiting for a place under the
    /// runner's bound.
    pub fn start(&self, call: Call) -> io::Result<Child> {
        let children = self.children.clone();
        self.edge
            .block_on(async move { children.start(call).await })
    }

    /// Runs `future`, which awaits a child, on the edge.
    pub fn block_on<F: Future>(&self, future: F) -> F::Output {
        self.edge.block_on(future)
    }

    /// The edge's context, entered, as a child's pipes need it to be
    /// taken from the edge.
    pub fn enter(&self) -> tokio::runtime::EnterGuard<'_> {
        self.edge.enter()
    }
}

/// The runner's child calls, as it hands them to its git and to each
/// implementation of its control plane: the plain call, through which a
/// child runs to its end; the halting call, for a call to a remote and
/// crew's command; and the halt, which weir's own calls to a remote still
/// take.
#[derive(Clone)]
pub struct Calls {
    pub run: Arc<dyn Run>,
    pub halting: Arc<dyn Run>,
    pub halt: Halt,
}

impl fmt::Debug for Calls {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Calls")
            .field("halted", &self.halt.halted())
            .finish_non_exhaustive()
    }
}

impl Calls {
    /// The calls over `children`, their owner tasks on `tasks`, on the
    /// runtime `edge` names, the halting one ended at `halt`.
    pub fn over(children: &Children, tasks: &Tasks, edge: &Handle, halt: &Halt) -> Calls {
        Calls {
            run: Arc::new(children.clone()),
            halting: Arc::new(Halting::new(
                children.clone(),
                tasks.clone(),
                edge.clone(),
                halt.clone(),
            )),
            halt: halt.clone(),
        }
    }

    /// Both calls through `run`, and a halt never set: a test's, or a
    /// command's with no runtime.
    pub fn through(run: Arc<dyn Run>) -> Calls {
        Calls {
            run: run.clone(),
            halting: run,
            halt: Halt::default(),
        }
    }
}

/// The runner's call for a child that its halt ends: a call to a remote,
/// or crew's command. It runs the call through the runner's children, to
/// the call's own limit, and also to the runner's halt, whichever comes
/// first. At the halt, the child ends through weir's own end of a child,
/// its whole group given its grace, and its exit says
/// [`Stopped::Halted`]. A call begun with the halt set starts no process
/// and writes no record. The halt is the runner's to hold until weir's
/// call carries one.
#[derive(Clone)]
pub struct Halting {
    children: Children,
    tasks: Tasks,
    edge: Handle,
    halt: Halt,
}

impl fmt::Debug for Halting {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Halting")
            .field("children", &self.children)
            .field("halted", &self.halt.halted())
            .finish_non_exhaustive()
    }
}

impl Halting {
    /// The call over `children`, its owner tasks on `tasks`, run on the
    /// edge `edge`, and ended at `halt`.
    pub fn new(children: Children, tasks: Tasks, edge: Handle, halt: Halt) -> Halting {
        Halting {
            children,
            tasks,
            edge,
            halt,
        }
    }
}

/// What a call begun with the halt set gives: no status, stopped as
/// halted, and nothing printed.
fn halted() -> Ended {
    Ended {
        status: None,
        stopped: Some(Stopped::Halted),
        stdout: Vec::new(),
        stderr: Vec::new(),
        stdout_cut: false,
        stderr_cut: false,
    }
}

/// The words of a call whose child did not start, naming its folder of
/// records, as weir words them.
fn unstarted(what: &str, folder: &Path, error: io::Error) -> io::Error {
    io::Error::new(
        error.kind(),
        format!(
            "the child `{what}` did not start, with its record in {}: {error}",
            folder.display()
        ),
    )
}

/// Starts `call` through `children` and awaits its end, or ends it at
/// `halt`, whichever comes first: its exit, or none where the halt came
/// before the child started.
async fn halting(children: Children, halt: Halt, call: Call) -> io::Result<Option<Exit>> {
    let started = tokio::select! {
        biased;
        () = halt.wait() => None,
        child = children.start(call) => Some(child?),
    };
    let Some(mut child) = started else {
        return Ok(None);
    };
    let ended = tokio::select! {
        biased;
        exit = child.wait() => Some(exit),
        () = halt.wait() => None,
    };
    match ended {
        Some(exit) => exit.map(Some),
        None => {
            let exit = child.end().await?;
            Ok(Some(Exit {
                stopped: exit.stopped.or(Some(Stopped::Halted)),
                ..exit
            }))
        }
    }
}

impl Run for Halting {
    /// Runs `call` as the plain children's call runs it, its output and
    /// its errors on two unnamed temporary files read once its group has
    /// ended, and its input null where it has none, to its limit or the
    /// runner's halt. Runs on a thread of the runner's own, or on the
    /// blocking pool, never on the edge's own threads.
    fn output(&self, mut call: Call) -> io::Result<Ended> {
        if self.halt.halted() {
            return Ok(halted());
        }
        let what = call.what().to_string();
        let folder = self.children.folder();
        let unmade = |error| unstarted(&what, folder, error);
        let (mut out, mut err) = (
            tempfile::tempfile().map_err(unmade)?,
            tempfile::tempfile().map_err(unmade)?,
        );
        let (out_given, err_given) = (
            out.try_clone().map_err(unmade)?,
            err.try_clone().map_err(unmade)?,
        );
        let input = call.input().is_some();
        let command = call.command_mut();
        if !input {
            command.stdin(Stdio::null());
        }
        command
            .stdout(Stdio::from(out_given))
            .stderr(Stdio::from(err_given));
        let kept = call.kept();
        let (answer, answered) = oneshot::channel();
        {
            let (children, halt) = (self.children.clone(), self.halt.clone());
            let _entered = self.edge.enter();
            self.tasks.spawn(move |_| async move {
                let _ = answer.send(halting(children, halt, call).await);
            });
        }
        let exit = answered.blocking_recv().unwrap_or_else(|_| {
            Err(io::Error::other(format!(
                "the runner stopped before the child `{what}` answered"
            )))
        })?;
        let Some(exit) = exit else {
            return Ok(halted());
        };
        let (stdout, stdout_cut) = taken(&mut out, kept)?;
        let (stderr, stderr_cut) = taken(&mut err, kept)?;
        Ok(Ended {
            status: Some(exit.status),
            stopped: exit.stopped,
            stdout,
            stderr,
            stdout_cut,
            stderr_cut,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::future::{poll_fn, Future};
    use std::os::unix::process::ExitStatusExt;
    use std::path::PathBuf;
    use std::pin::pin;
    use std::process::Command;
    use std::sync::Arc;
    use std::task::Poll;
    use std::time::Duration;
    use weir_resident::kit::{self, Kit, Setup};

    /// The call of `sh -c script`, a child that the runner calls `what`.
    fn sh(what: &str, script: &str) -> Call {
        let mut command = Command::new("sh");
        command.args(["-c", script]);
        Call::new(what, command)
    }

    /// The call of `sh -c 'read word'`, which holds until its input closes,
    /// its input piped.
    fn reader() -> Call {
        let mut call = sh("reader", "read word");
        call.command_mut().stdin(Stdio::piped());
        call
    }

    /// Pauses between two looks, on the blocking pool, so that the kit's
    /// runtime runs on.
    async fn pause() {
        tokio::task::spawn_blocking(|| std::thread::sleep(Duration::from_millis(10)))
            .await
            .expect("the pause");
    }

    /// Whether the process `pid` is still there.
    fn there(pid: u32) -> bool {
        // SAFETY: kill(2) with signal 0 takes plain integers and sends
        // nothing.
        unsafe { libc::kill(pid as libc::pid_t, 0) == 0 }
    }

    /// Waits until the process `pid` is gone: a group's end is the
    /// system's to run.
    async fn gone(pid: u32) {
        while there(pid) {
            pause().await;
        }
    }

    /// Holds the paused clock while the process `pid` is there, as weir's
    /// kit holds it while a child of its own runs: a task on the blocking
    /// pool keeps tokio from moving the clock by itself, so the owner's
    /// grace and its wait after a kill, measured on that clock, never pass
    /// while the child is still ending.
    fn clock_held_while_there(pid: u32) {
        tokio::task::spawn_blocking(move || {
            while there(pid) {
                std::thread::sleep(Duration::from_millis(1));
            }
        });
    }

    /// The records in `children`'s folder.
    fn records(children: &Children) -> Vec<PathBuf> {
        fs::read_dir(children.folder())
            .expect("the folder of records")
            .map(|entry| entry.expect("an entry").path())
            .collect()
    }

    /// A call of the class `git` whose shell writes `half` and
    /// `fatal: half`, starts a sleep, writes its pid, and never ends. It
    /// writes 300 ms after it starts, later than its record, the order a
    /// loaded host runs it in (code-behaves-correctly-under-load), and
    /// makes the file `said` once it has written all of it.
    fn half_said(said: &Path) -> Call {
        let script = "sleep 0.3; echo half; echo 'fatal: half' >&2; \
                      sleep 600 & echo $!; : > \"$SAID\"; wait";
        let mut command = Command::new("sh");
        command.args(["-c", script]).env("SAID", said);
        Call::new("git", command)
    }

    /// Waits until a call of [`half_said`] has written all it writes.
    async fn written(said: &Path) {
        while !said.exists() {
            pause().await;
        }
    }

    /// The runner's children on the kit's state folder, at `bound`.
    async fn owned(kit: &Kit, tasks: &Tasks, bound: usize) -> Children {
        own(kit.state(), tasks, bound)
            .await
            .expect("the runner's children")
    }

    /// Whether `future` waits when first polled.
    async fn waits<F: Future>(future: std::pin::Pin<&mut F>) -> bool {
        let mut future = future;
        poll_fn(|cx| Poll::Ready(future.as_mut().poll(cx).is_pending())).await
    }

    /// The runner's bound: the runner's children hold 64 children, and a
    /// 65th call waits for one of them to end.
    #[test]
    fn the_runners_bound_is_64() {
        assert_eq!(CHILDREN, 64);
        kit::run(Setup::default(), |kit| async move {
            let children = owned(&kit, kit.tasks(), CHILDREN).await;
            let mut held = Vec::new();
            for _ in 0..CHILDREN {
                held.push(children.start(reader()).await.expect("a child starts"));
            }
            let mut past = pin!(children.start(reader()));
            assert!(waits(past.as_mut()).await, "a 65th child started");
            let mut first = held.pop().expect("a child");
            drop(first.stdin());
            first.wait().await.unwrap();
            let mut last = past.await.expect("the 65th starts once one ends");
            drop(last.stdin());
            assert_eq!(last.wait().await.unwrap().status.code(), Some(1));
            for mut child in held {
                drop(child.stdin());
                child.wait().await.unwrap();
            }
            assert!(records(&children).is_empty());
        });
    }

    /// A call past the bound waits for a place: children owned with a
    /// bound of 2 hold two children, and a third starts only once one of
    /// them has ended.
    #[test]
    fn a_call_past_the_bound_waits_for_a_place() {
        kit::run(Setup::default(), |kit| async move {
            let children = owned(&kit, kit.tasks(), 2).await;
            let mut first = children.start(reader()).await.unwrap();
            let mut second = children.start(reader()).await.unwrap();
            let mut third = pin!(children.start(reader()));
            assert!(waits(third.as_mut()).await, "a third child started");
            assert_eq!(records(&children).len(), 2);
            drop(first.stdin());
            first.wait().await.unwrap();
            let mut third = third.await.expect("the third starts");
            for child in [&mut second, &mut third] {
                drop(child.stdin());
                child.wait().await.unwrap();
            }
            assert!(records(&children).is_empty());
        });
    }

    /// `call` run through `run` on the blocking pool, as a part's thread
    /// runs it, awaited apart from the test.
    fn in_flight(
        tasks: &Tasks,
        run: Arc<dyn Run>,
        call: Call,
    ) -> tokio::task::JoinHandle<io::Result<Ended>> {
        let tasks = tasks.clone();
        tokio::spawn(async move { tasks.core(move || run.output(call)).await })
    }

    /// The halting call over the runner's children on the kit's edge.
    fn halting_over(children: &Children, tasks: &Tasks, halt: &Halt) -> Arc<dyn Run> {
        Arc::new(Halting::new(
            children.clone(),
            tasks.clone(),
            Handle::current(),
            halt.clone(),
        ))
    }

    /// A fetch begun after the halt: a call begun with the halt set starts
    /// no process, writes no record, and gives no status, stopped as
    /// halted.
    #[test]
    fn a_call_begun_after_the_halt_starts_nothing() {
        kit::run(Setup::default(), |kit| async move {
            let children = owned(&kit, kit.tasks(), CHILDREN).await;
            let halt = Halt::default();
            halt.halt();
            let run = halting_over(&children, kit.tasks(), &halt);
            let ran = kit.state().join("ran");
            let mut touch = Command::new("touch");
            touch.arg(&ran);
            let ended = kit
                .tasks()
                .core(move || run.output(Call::new("git", touch)))
                .await
                .expect("the halted call");
            assert_eq!(ended.status, None);
            assert_eq!(ended.stopped, Some(Stopped::Halted));
            assert!(ended.stdout.is_empty() && ended.stderr.is_empty());
            assert!(!ran.exists(), "the call's program ran");
            assert!(records(&children).is_empty());
        });
    }

    /// A fetch in flight at the halt: a call under a limit of 60 seconds,
    /// whose program never ends, has the halt set once the program has
    /// written its words, and ends through weir's end of a child, stopped
    /// as halted, its group ended and its record gone.
    #[test]
    fn a_call_in_flight_ends_at_the_halt() {
        kit::run(Setup::default(), |kit| async move {
            let children = owned(&kit, kit.tasks(), CHILDREN).await;
            let halt = Halt::default();
            let run = halting_over(&children, kit.tasks(), &halt);
            let said = kit.state().join("said");
            let call = half_said(&said).with_limit(Duration::from_secs(60));
            let calling = in_flight(kit.tasks(), run, call);
            written(&said).await;
            assert_eq!(records(&children).len(), 1);
            halt.halt();
            let ended = calling.await.unwrap().expect("the halted call");
            assert_eq!(ended.stopped, Some(Stopped::Halted), "{ended:?}");
            assert_eq!(
                ended.status.and_then(|status| status.signal()),
                Some(libc::SIGTERM)
            );
            let stdout = String::from_utf8(ended.stdout).unwrap();
            let (_, sleep) = stdout.split_once('\n').expect("two lines");
            gone(sleep.trim().parse().expect("the sleep's pid")).await;
            assert!(records(&children).is_empty());
        });
    }

    /// What a call to a remote starts ends with it: a call under a limit
    /// of 300 ms starts a process that starts another, and neither ever
    /// ends. At the limit both are ended, the call is stopped at its limit
    /// with what each file held, and its record is gone. The test moves
    /// the paused clock, which stands still while the call runs on the
    /// blocking pool, only once the call has written its words.
    #[test]
    fn a_call_to_a_remote_ends_with_its_whole_group_at_its_limit() {
        kit::run(Setup::default(), |kit| async move {
            let children = owned(&kit, kit.tasks(), CHILDREN).await;
            let run = halting_over(&children, kit.tasks(), &Halt::default());
            let said = kit.state().join("said");
            let call = half_said(&said).with_limit(Duration::from_millis(300));
            let calling = in_flight(kit.tasks(), run, call);
            written(&said).await;
            while !calling.is_finished() {
                tokio::time::advance(Duration::from_millis(100)).await;
                pause().await;
            }
            let ended = calling.await.unwrap().expect("the call at its limit");
            assert_eq!(ended.stopped, Some(Stopped::AtLimit), "{ended:?}");
            assert_eq!(String::from_utf8_lossy(&ended.stderr), "fatal: half\n");
            let stdout = String::from_utf8(ended.stdout).unwrap();
            let (said, sleep) = stdout.split_once('\n').expect("two lines");
            assert_eq!(said, "half");
            gone(sleep.trim().parse().expect("the sleep's pid")).await;
            assert!(records(&children).is_empty());
        });
    }

    /// A call that waits for a place when the runner stops: children owned
    /// with a bound of 1 hold one child. A second call through the halting
    /// call, waiting for a place, starts no process when the halt is set,
    /// and gives the halted end. The same call through the plain children
    /// fails, saying the runner stops, once the runner's tasks stop. The
    /// child that holds the place ends 300 ms after it is asked to, the
    /// order a loaded host runs a child's end in
    /// (code-behaves-correctly-under-load), and the stop gives it its
    /// grace: it ends by its own exit, stopped as halted.
    #[test]
    fn a_call_waiting_for_a_place_at_the_stop_starts_nothing() {
        kit::run(Setup::default(), |kit| async move {
            let tasks = kit.tasks().scope();
            let children = owned(&kit, &tasks, 1).await;
            let mut holding = children
                .start(sh(
                    "holder",
                    "trap 'sleep 0.3; exit 0' TERM; while :; do sleep 0.01; done",
                ))
                .await
                .unwrap();
            clock_held_while_there(holding.pid());
            let halt = Halt::default();
            let run = halting_over(&children, &tasks, &halt);
            let ran = kit.state().join("ran");
            let touch = || {
                let mut touch = Command::new("touch");
                touch.arg(&ran);
                Call::new("git", touch)
            };
            let call = touch();
            let calling = in_flight(kit.tasks(), run, call);
            for _ in 0..5 {
                pause().await;
            }
            assert!(!calling.is_finished(), "the call did not wait for a place");
            halt.halt();
            let ended = calling.await.unwrap().expect("the halted call");
            assert_eq!(ended.status, None);
            assert_eq!(ended.stopped, Some(Stopped::Halted));
            assert!(!ran.exists(), "the halted call's program ran");

            let plain: Arc<dyn Run> = Arc::new(children.clone());
            let call = touch();
            let calling = in_flight(kit.tasks(), plain, call);
            for _ in 0..5 {
                pause().await;
            }
            assert!(!calling.is_finished(), "the call did not wait for a place");
            tasks.stop().await;
            let refused = calling
                .await
                .unwrap()
                .expect_err("the call is refused at the stop");
            assert!(refused.to_string().contains("stops"), "{refused}");
            assert!(!ran.exists(), "the refused call's program ran");
            let exit = holding.wait().await.unwrap();
            assert_eq!(exit.stopped, Some(Stopped::Halted));
            assert_eq!(exit.status.code(), Some(0), "{exit:?}");
            assert!(records(&children).is_empty());
        });
    }

    /// A command keeps a key through its child call: the child call a
    /// command with no runtime hands its key store, on a data directory
    /// that does not stand, makes nothing until its first child starts;
    /// then it makes the data directory and its `children/`, runs a
    /// stand-in `security -i`, the key's line on its input, as the leader
    /// of a process group of its own, and `children/` holds no record once
    /// it has ended. The call is the one `Keychain` makes, as
    /// `Call::new("security", …)` with the key's line on
    /// `Call::with_input`. The stand-in finds its group by the shell's own
    /// `kill`, since a group whose id is the stand-in's pid stands only
    /// where the stand-in leads it, and runs no `ps`, which is setuid root
    /// on macOS and which a sandbox does not let a check run.
    #[test]
    fn a_command_keeps_a_key_through_its_child_call() {
        let scratch = tempfile::tempdir().expect("a scratch folder");
        let data = scratch.path().join("home/.local/share/boomdrive");
        let security = scratch.path().join("security");
        std::fs::write(
            &security,
            "#!/bin/sh\n\
             dir=$(dirname \"$0\")\n\
             [ \"$1\" = -i ] || exit 2\n\
             cat > \"$dir/line\"\n\
             echo $$ > \"$dir/pid\"\n\
             if kill -s 0 -- -$$; then echo yes; else echo no; fi > \"$dir/leads\"\n",
        )
        .unwrap();
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&security, std::fs::Permissions::from_mode(0o755)).unwrap();
        let run = Deferred::on(&data);
        assert!(!data.exists(), "the data directory was made before a child");
        let line = "add-generic-password -U -s boomdrive -a 'home@control.example' -X 0707\n";
        let mut command = Command::new(&security);
        command.arg("-i");
        let ended = run
            .output(Call::new("security", command).with_input(line))
            .expect("the stand-in runs");
        assert_eq!(ended.status.map(|status| status.code()), Some(Some(0)));
        assert!(
            data.join("children").is_dir(),
            "no children/ in the data directory"
        );
        let read = |name: &str| {
            std::fs::read_to_string(scratch.path().join(name))
                .unwrap()
                .trim()
                .to_string()
        };
        assert_eq!(read("line"), line.trim());
        assert_eq!(
            read("leads"),
            "yes",
            "the stand-in leads no group of its own"
        );
        assert_ne!(
            read("pid"),
            // SAFETY: getpgrp(2) has no preconditions.
            unsafe { libc::getpgrp() }.to_string(),
            "the stand-in is in the command's own group"
        );
        let records: Vec<_> = std::fs::read_dir(data.join("children")).unwrap().collect();
        assert!(records.is_empty(), "{records:?}");
    }
}
