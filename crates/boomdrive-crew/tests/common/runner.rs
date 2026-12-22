//! The runner's child call as crew's tests stand it in: the runner's
//! children, owned on a scratch state folder under a runtime of the test's
//! own, and the runner's halting call over them, which runs a call to its
//! limit or to the runner's halt, whichever comes first, as the runner's
//! own `Halting` runs it
//! (the-runners-processes-go-through-weir-residents-child-call). crew's
//! implementation is handed it as the runner hands it its own.

use std::io;
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::{ExitStatus, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::runtime::{Handle, Runtime};
use tokio::sync::oneshot;
use weir_bounded::{taken, Halt};
use weir_resident::children::{Call, Children, Ended, Exit, Run, Stopped};
use weir_resident::tasks::Tasks;

/// How many times [`owned`] asks for the children before it fails.
const TRIES: u32 = 5;

/// The children on the state folder `state`, asked for again only where
/// weir-resident could not read this process's own start time. On macOS
/// it reads that through sysinfo, which counts the host's processes, then
/// lists them, and lists none where some twenty more started between the
/// two, as they do while a gate runs. The process runs, so the next read
/// finds it. Every other failure, and the last try's, is the caller's.
/// Each time it asks again it says so on stderr, with the try that failed
/// and its error. It goes, and [`Runner::new`] calls [`Children::own`]
/// itself, once the weir this workspace pins holds the fix
/// `main--a-start-time-that-does-not-read-ends-nothing`.
async fn owned(state: &Path, tasks: &Tasks) -> io::Result<Children> {
    let unread = format!(
        "the start time of this process, {}, does not read",
        std::process::id()
    );
    for tried in 1..TRIES {
        match Children::own(state, tasks, 64).await {
            Err(failed) if failed.to_string() == unread => {
                eprintln!("the runner's children, try {tried} of {TRIES}: {failed}; trying again");
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            owned => return owned,
        }
    }
    Children::own(state, tasks, 64).await
}

/// The runner's children on a scratch state folder, under a runtime of
/// their own, which end with it.
pub struct Runner {
    runtime: Option<Runtime>,
    tasks: Tasks,
    children: Children,
}

impl Runner {
    /// The runner's children on the state folder `state`, which stands,
    /// their records in its `children/`.
    pub fn new(state: &Path) -> Runner {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .enable_all()
            .build()
            .expect("the runner's runtime");
        let tasks = Tasks::new();
        let children = runtime
            .block_on(owned(state, &tasks))
            .expect("the runner's children");
        Runner {
            runtime: Some(runtime),
            tasks,
            children,
        }
    }

    /// The folder of the children's records.
    pub fn folder(&self) -> &Path {
        self.children.folder()
    }

    /// The runner's halting call over its children, ended at `halt`.
    pub fn halting(&self, halt: &Halt) -> Arc<dyn Run> {
        Arc::new(Halting {
            children: self.children.clone(),
            tasks: self.tasks.clone(),
            edge: self
                .runtime
                .as_ref()
                .expect("the runner's runtime")
                .handle()
                .clone(),
            halt: halt.clone(),
        })
    }
}

impl Drop for Runner {
    /// The runner's end: each child that is left ends with its grace.
    fn drop(&mut self) {
        if let Some(runtime) = self.runtime.take() {
            runtime.block_on(self.tasks.stop());
        }
    }
}

/// The runner's halting call, as the runner's own runs it.
struct Halting {
    children: Children,
    tasks: Tasks,
    edge: Handle,
    halt: Halt,
}

/// What a call begun with the halt set gives.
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

/// Starts `call` and awaits its end, or ends it at `halt`.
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
    fn output(&self, mut call: Call) -> io::Result<Ended> {
        if self.halt.halted() {
            return Ok(halted());
        }
        let (mut out, mut err) = (tempfile::tempfile()?, tempfile::tempfile()?);
        let (out_given, err_given) = (out.try_clone()?, err.try_clone()?);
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
        let exit = answered
            .blocking_recv()
            .unwrap_or_else(|_| Err(io::Error::other("the runner stopped")))?;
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

/// A call that a [`Recording`] kept: its word, its program's arguments and
/// its limit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recorded {
    pub what: String,
    pub arguments: Vec<String>,
    pub limit: Option<Duration>,
}

/// A child call that starts no process and keeps each call, answering
/// each with an exit of 0 and nothing printed: how a test reads the word,
/// the arguments and the limit of a call.
#[derive(Clone, Default)]
pub struct Recording(Arc<Mutex<Vec<Recorded>>>);

impl Recording {
    /// Each call made, in order.
    pub fn calls(&self) -> Vec<Recorded> {
        self.0.lock().unwrap().clone()
    }
}

impl Run for Recording {
    fn output(&self, call: Call) -> io::Result<Ended> {
        self.0.lock().unwrap().push(Recorded {
            what: call.what().to_string(),
            arguments: call
                .command()
                .get_args()
                .map(|argument| argument.to_string_lossy().into_owned())
                .collect(),
            limit: call.limit(),
        });
        Ok(Ended {
            status: Some(ExitStatus::from_raw(0)),
            stopped: None,
            stdout: Vec::new(),
            stderr: Vec::new(),
            stdout_cut: false,
            stderr_cut: false,
        })
    }
}
