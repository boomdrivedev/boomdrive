//! The end-to-end set of `boomdrive` as a host runs it: its version and
//! usage, `run --once`'s main path, `run` until it is stopped, a stop with
//! a fetch in flight under each, and the start refused by the lock on the
//! data directory, by a file that cannot be read and by an old git; and
//! the runner's children: none left at its end, the groups a killed runner
//! left ended at the next start, a record whose pid another process has
//! removed with no signal, a second runner leaving the first's children,
//! and a launch in flight at the stop run to its end
//! (logic-is-tested-as-units-and-few-tests-run-the-binary;
//! the-runners-processes-go-through-weir-residents-child-call).
//! What the start reads and what a pass says are proven as units: the
//! configuration's files and the environment in `config`'s tests, and a
//! pass's lines in `clones` and `views`, in-process.

mod common;
mod fakes;
#[path = "../../boomdrive-crew/tests/common/mod.rs"]
mod records;

use common::{keeping, Origin, Scratch};
use fakes::{CrewStub, SluiceStub, Stub, StubHost};
use std::ffi::OsString;
use std::fs::File;
use std::io::{BufRead, BufReader, Read};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::time::{Duration, Instant, SystemTime};

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// The line `boomdrive run` starts with, keeping `kept` from `file`.
fn started(scratch: &Scratch, kept: &str, file: &Path) -> String {
    format!(
        "boomdrive {}: keeping {kept} from {}; data {}; repository root {}",
        boomdrive::version::LINE,
        file.display(),
        scratch.data().display(),
        scratch.home.join("Code").display()
    )
}

/// `boomdrive --version` and `-V` print the runner's revision and its
/// build, and no version
/// (`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`).
#[test]
fn the_version() {
    let revision = boomdrive::version::REVISION;
    let build = boomdrive::version::BUILD;
    assert_eq!(
        boomdrive::version::LINE,
        format!("revision {revision}, built by {build}")
    );
    assert!(
        !revision.is_empty() && !revision.contains('.') && !revision.contains(char::is_whitespace),
        "a revision, never a version: {revision}"
    );
    assert!(
        build.starts_with("rustc ") && build.contains(" for "),
        "the compiler and the target: {build}"
    );
    let scratch = Scratch::new();
    for flag in ["--version", "-V"] {
        let output = scratch
            .boomdrive()
            .arg(flag)
            .output()
            .expect("boomdrive runs");
        assert_eq!(output.status.code(), Some(0), "{flag}");
        assert_eq!(
            stdout(&output),
            format!("boomdrive revision {revision}, built by {build}\n"),
            "{flag}"
        );
    }
}

/// A command line the runner does not take prints its usage: no
/// command, a command it does not know, and a flag or a word after a
/// command that takes none.
#[test]
fn no_command() {
    let scratch = Scratch::new();
    for args in [
        &[][..],
        &["keep"],
        &["run", "--every"],
        &["status", "--every"],
        &["status", "agentplot/flume"],
    ] {
        let output = scratch
            .boomdrive()
            .args(args)
            .output()
            .expect("boomdrive runs");
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert_eq!(stdout(&output), "", "{args:?}");
        assert!(
            stderr(&output).contains("Usage: boomdrive"),
            "{args:?}: {}",
            stderr(&output)
        );
    }
}

#[test]
fn every_repository_kept() {
    let scratch = Scratch::new();
    let flume = scratch.origin("agentplot/flume");
    let sluice = scratch.origin("agentplot/sluice");
    let file = scratch.configure(&keeping(&["agentplot/flume", "agentplot/sluice"]));

    let output = scratch
        .boomdrive()
        .args(["run", "--once"])
        .output()
        .expect("boomdrive runs");

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let views = scratch.home.join("Code");
    assert_eq!(
        stderr(&output),
        format!(
            "{}\n\
             agentplot/flume: cloned from https://github.com/agentplot/flume.git\n\
             agentplot/flume: view made at {}, at origin/main {}\n\
             agentplot/sluice: cloned from https://github.com/agentplot/sluice.git\n\
             agentplot/sluice: view made at {}, at origin/main {}\n",
            started(&scratch, "2 repositories", &file),
            views.join("agentplot/flume").display(),
            &flume.tip("main")[..7],
            views.join("agentplot/sluice").display(),
            &sluice.tip("main")[..7],
        )
    );
    for origin in [flume, sluice] {
        assert_eq!(
            scratch.git(&scratch.clone_of(&origin.address), &["rev-parse", "main"]),
            origin.tip("main")
        );
        assert_eq!(
            scratch.git(&views.join(&origin.address), &["rev-parse", "HEAD"]),
            origin.tip("main")
        );
    }
}

/// `boomdrive run` running, killed where a test ends before it stops.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn stopped_while_waiting() {
    let scratch = Scratch::new();
    let flume = scratch.origin("agentplot/flume");
    let file = scratch.configure(&keeping(&["agentplot/flume"]));
    let mut running = Running(
        scratch
            .boomdrive()
            .arg("run")
            .stderr(Stdio::piped())
            .spawn()
            .expect("boomdrive runs"),
    );
    let mut said = BufReader::new(running.0.stderr.take().expect("its standard error"));
    let first: Vec<String> = said
        .by_ref()
        .lines()
        .take(3)
        .map(|line| line.expect("a line"))
        .collect();
    assert_eq!(
        first,
        [
            started(&scratch, "1 repository", &file),
            "agentplot/flume: cloned from https://github.com/agentplot/flume.git".to_string(),
            format!(
                "agentplot/flume: view made at {}, at origin/main {}",
                scratch.home.join("Code/agentplot/flume").display(),
                &flume.tip("main")[..7]
            ),
        ]
    );

    let pid = libc::pid_t::try_from(running.0.id()).expect("a process id");
    // SAFETY: kill(2) takes plain integers and touches no memory of ours.
    assert_eq!(unsafe { libc::kill(pid, libc::SIGTERM) }, 0);

    let deadline = Instant::now() + Duration::from_secs(1);
    let status = loop {
        if let Some(status) = running.0.try_wait().expect("its status") {
            break status;
        }
        assert!(Instant::now() < deadline, "not stopped within a second");
        std::thread::sleep(Duration::from_millis(10));
    };
    assert_eq!(status.code(), Some(0));
    let mut rest = String::new();
    said.read_to_string(&mut rest).expect("its standard error");
    assert_eq!(rest, "boomdrive: stopped\n");
}

/// Waits up to `within` for `running` to exit, and gives its exit, or
/// fails naming `within`.
fn exits_within(running: &mut Running, within: Duration) -> std::process::ExitStatus {
    let deadline = Instant::now() + within;
    loop {
        if let Some(status) = running.0.try_wait().expect("its status") {
            return status;
        }
        assert!(Instant::now() < deadline, "not stopped within {within:?}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// Sends `signal` to `running`.
fn signal(running: &Running, signal: libc::c_int) {
    let pid = libc::pid_t::try_from(running.0.id()).expect("a process id");
    // SAFETY: kill(2) takes plain integers and touches no memory of ours.
    assert_eq!(unsafe { libc::kill(pid, signal) }, 0);
}

/// Stopped with a fetch in flight, for `boomdrive run`, a new clone
/// halted in flight: the first fetch of a repository whose origin never
/// answers is ended at the stop, well before its limit, the repository
/// named not cloned with the halted words, nothing of it left, and
/// nothing the fetch started outliving the runner
/// (no-try-of-a-git-call-to-a-remote-runs-past-thirty-seconds).
#[test]
fn stopped_with_a_fetch_in_flight() {
    let scratch = Scratch::new();
    let origin = scratch.silent("agentplot/flume");
    let file = scratch.configure(&keeping(&["agentplot/flume"]));
    let mut running = Running(
        scratch
            .boomdrive()
            .arg("run")
            .stderr(Stdio::piped())
            .spawn()
            .expect("boomdrive runs"),
    );
    let mut said = BufReader::new(running.0.stderr.take().expect("its standard error"));
    let mut first = String::new();
    said.read_line(&mut first).expect("its start line");
    assert_eq!(
        first,
        format!("{}\n", started(&scratch, "1 repository", &file))
    );
    assert!(
        origin.taken(Duration::from_secs(10)),
        "the fetch never reached its origin"
    );

    signal(&running, libc::SIGTERM);
    let status = exits_within(&mut running, Duration::from_secs(5));
    assert_eq!(status.code(), Some(0));
    let mut rest = String::new();
    said.read_to_string(&mut rest).expect("its standard error");
    assert_eq!(
        rest,
        "agentplot/flume: not cloned: git fetch with origin was stopped as its caller asked\n\
         boomdrive: stopped\n"
    );
    assert!(!scratch.container("agentplot/flume").exists());
    assert!(
        origin.closed(Duration::from_secs(1)),
        "the fetch's connection outlived the runner"
    );
}

/// `run --once` stopped with a fetch in flight: SIGINT ends the first
/// fetch in flight of a repository whose origin never answers, the
/// repository named not cloned with the halted words, nothing of it left,
/// no `flume` run, and nothing the fetch started outliving the runner,
/// which exits 1
/// (no-try-of-a-git-call-to-a-remote-runs-past-thirty-seconds).
#[test]
fn once_stopped_with_a_fetch_in_flight() {
    let scratch = Scratch::new();
    let calls = scratch.root.join("flume-calls");
    let flume = scratch.bin.join("flume");
    std::fs::write(
        &flume,
        format!("#!/bin/sh\necho \"$*\" >> '{}'\nexit 1\n", calls.display()),
    )
    .expect("the stub flume");
    let origin = scratch.silent("agentplot/flume");
    let file = scratch.configure(&keeping(&["agentplot/flume"]));
    let mut running = Running(
        scratch
            .boomdrive()
            .args(["run", "--once"])
            .stderr(Stdio::piped())
            .spawn()
            .expect("boomdrive runs"),
    );
    let mut said = BufReader::new(running.0.stderr.take().expect("its standard error"));
    let mut first = String::new();
    said.read_line(&mut first).expect("its start line");
    assert_eq!(
        first,
        format!("{}\n", started(&scratch, "1 repository", &file))
    );
    assert!(
        origin.taken(Duration::from_secs(10)),
        "the fetch never reached its origin"
    );

    signal(&running, libc::SIGINT);
    let status = exits_within(&mut running, Duration::from_secs(5));
    assert_eq!(status.code(), Some(1));
    let mut rest = String::new();
    said.read_to_string(&mut rest).expect("its standard error");
    assert_eq!(
        rest,
        "agentplot/flume: not cloned: git fetch with origin was stopped as its caller asked\n\
         boomdrive: stopped\n"
    );
    assert!(!scratch.container("agentplot/flume").exists());
    assert!(!calls.exists(), "flume was run");
    assert!(
        origin.closed(Duration::from_secs(1)),
        "the fetch's connection outlived the runner"
    );
}

#[test]
fn a_second_runner() {
    let scratch = Scratch::new();
    scratch.origin("agentplot/flume");
    scratch.configure(&keeping(&["agentplot/flume"]));
    std::fs::create_dir_all(scratch.data()).expect("the data directory");
    let running = File::create(scratch.data().join("lock")).expect("the lock");
    running.lock().expect("the lock held");

    let output = scratch
        .boomdrive()
        .args(["run", "--once"])
        .output()
        .expect("boomdrive runs");

    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert_eq!(
        stderr(&output),
        format!(
            "boomdrive: the data directory {} is held by a running runner\n",
            scratch.data().display()
        )
    );
    assert!(
        !scratch.data().join("repositories").exists(),
        "a second runner touched the data directory"
    );
}

#[test]
fn no_file() {
    let scratch = Scratch::new();
    scratch.origin("agentplot/flume");

    let output = scratch
        .boomdrive()
        .args(["run"])
        .output()
        .expect("boomdrive runs");

    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    let said = stderr(&output);
    assert!(
        said.starts_with(&format!("boomdrive: {}: ", scratch.config_file().display())),
        "{said}"
    );
    assert_eq!(said.lines().count(), 1, "{said}");
    assert!(!scratch.data().exists(), "a missing file was kept");
}

/// The words of a runner refused for git 2.47.1.
const OLD_GIT: &str = "boomdrive: git is 2.47.1: boomdrive runs with git 2.48 or later, whose \
                       fetch keeps origin's HEAD current\n";

/// A program at `file` that runs `body` in `sh`.
fn program(file: &Path, body: &str) {
    std::fs::write(file, format!("#!/bin/sh\n{body}\n")).expect("the program");
    std::fs::set_permissions(file, std::fs::Permissions::from_mode(0o755)).expect("its mode");
}

/// A stand-in `git` first on the runner's `PATH`, which runs `before`,
/// then says it is 2.47.1.
fn old_git(scratch: &Scratch, before: &str) {
    program(
        &scratch.bin.join("git"),
        &format!("{before}\necho 'git version 2.47.1'"),
    );
}

/// The records in the runner's `children/`, by their names.
fn records_in(scratch: &Scratch) -> Vec<String> {
    match std::fs::read_dir(scratch.data().join("children")) {
        Ok(entries) => entries
            .map(|entry| {
                entry
                    .expect("an entry")
                    .file_name()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect(),
        Err(_) => Vec::new(),
    }
}

/// Whether the process `pid` runs: it is there, and no zombie.
fn runs(pid: u32) -> bool {
    let status = Command::new("ps")
        .args(["-o", "stat=", "-p", &pid.to_string()])
        .output()
        .expect("ps runs");
    let stat = String::from_utf8_lossy(&status.stdout);
    let stat = stat.trim();
    !stat.is_empty() && !stat.starts_with('Z')
}

/// Waits up to ten seconds for the process `pid` to end, and says whether
/// it did: a group's end is the system's to run.
fn ends(pid: u32) -> bool {
    let deadline = Instant::now() + Duration::from_secs(10);
    while runs(pid) {
        if Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    true
}

/// Waits up to ten seconds for `file` to be there.
fn appears(file: &Path) -> bool {
    let deadline = Instant::now() + Duration::from_secs(10);
    while !file.exists() {
        if Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    true
}

/// An old git leaves no repository and no record: where git says it is
/// 2.47.1, `boomdrive run` exits 2 naming 2.48, having made its data
/// directory, its lock and `children/`, and no `repositories/`, no
/// `control/` and no record.
#[test]
fn an_old_git_leaves_no_repository_and_no_record() {
    let scratch = Scratch::new();
    scratch.configure(&keeping(&["agentplot/flume"]));
    old_git(&scratch, "");

    let output = scratch
        .boomdrive()
        .arg("run")
        .output()
        .expect("boomdrive runs");

    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert_eq!(stderr(&output), OLD_GIT);
    let data = scratch.data();
    assert!(data.join("lock").exists(), "no lock");
    assert!(data.join("children").is_dir(), "no children/");
    assert!(!data.join("repositories").exists(), "a repository was made");
    assert!(!data.join("control").exists(), "control/ was made");
    assert_eq!(records_in(&scratch), [] as [String; 0]);
}

/// The repository every configuration that carries a part keeps.
const KEPT: &str = "agentplot/flume";

/// A configuration keeping [`KEPT`], carrying crew's work for the host
/// `host-a` in the partition `home`.
fn carrying() -> String {
    format!(
        "{}\naccounts.own.control_plane = \"crew\"\n\
         [control_plane.crew]\nhost = \"host-a\"\n\n\
         [[control_plane.crew.partitions]]\nlabel = \"home\"\n\
         state_repository = \"example/home-state\"\n",
        keeping(&[KEPT])
    )
}

/// The state repository `example/home-state` on the scratch forge, its
/// `home/main` holding the requests `requests` and the plan holding `a`.
fn state_repository<'a>(scratch: &'a Scratch, requests: &[String]) -> Origin<'a> {
    let state = scratch.empty_origin("example/home-state");
    state.commit(
        "home/main",
        "requests.rec",
        &records::file(records::REQUESTS, requests),
    );
    state.commit("home/main", "plan.rec", &records::plan(&["a"], &[]));
    state
}

/// A launch request for `host-a` of [`KEPT`]'s unit `a`.
fn launch_request() -> String {
    records::launch(
        1,
        Some("host-a"),
        "unit/a",
        KEPT,
        "a",
        &[("Base", "main"), ("Brief", "Parse the input.")],
    )
}

/// The stand-ins a runner that carries a part runs: `flume`, `sluice` and
/// `crew`, each in a folder of its own, and flume host's stand-in.
struct Tools {
    flume: Stub,
    sluice: SluiceStub,
    crew: CrewStub,
    host: StubHost,
}

impl Tools {
    fn new(scratch: &Scratch) -> Tools {
        let flume = Stub::new();
        let host = StubHost::under(&scratch.home, flume.dir.path());
        Tools {
            flume,
            sluice: SluiceStub::new(),
            crew: CrewStub::new(),
            host,
        }
    }

    /// The test's `PATH` with the stand-ins first.
    fn path(&self) -> OsString {
        let stand_ins =
            [&self.flume.dir, &self.sluice.dir, &self.crew.dir].map(|dir| dir.path().to_path_buf());
        let rest = std::env::var_os("PATH").unwrap_or_default();
        std::env::join_paths(
            stand_ins
                .iter()
                .cloned()
                .chain(std::env::split_paths(&rest)),
        )
        .expect("a PATH")
    }

    /// `boomdrive` with the stand-ins first on its `PATH`, reading flume
    /// host's stand-in.
    fn boomdrive(&self, scratch: &Scratch) -> Command {
        let mut command = scratch.boomdrive();
        command
            .env("PATH", self.path())
            .env(boomdrive::flume_host::USER_SCRATCH, self.host.dir.path());
        command
    }
}

/// `run --once` leaves no child and no record: `boomdrive run --once`
/// keeps a repository and carries a part, whose crew's command leaves a
/// process of its own behind as it exits; once the runner has exited, no
/// process that it started still runs, and `children/` holds no record of
/// it.
#[test]
fn once_leaves_no_child_and_no_record() {
    let scratch = Scratch::new();
    scratch.origin(KEPT);
    state_repository(&scratch, &[]);
    scratch.configure(&carrying());
    let tools = Tools::new(&scratch);
    let left = tools.crew.dir.path().join("left");
    program(
        &tools.crew.dir.path().join("crew"),
        &format!(
            "sleep 600 </dev/null >/dev/null 2>&1 &\necho $! > '{}'",
            left.display()
        ),
    );

    let output = tools
        .boomdrive(&scratch)
        .args(["run", "--once"])
        .output()
        .expect("boomdrive runs");

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(scratch.home.join("Code").join(KEPT).exists());
    let left: u32 = std::fs::read_to_string(&left)
        .expect("crew's command ran")
        .trim()
        .parse()
        .expect("the pid it left");
    assert!(
        ends(left),
        "a process crew's command started outlived the runner"
    );
    assert!(scratch.data().join("children").is_dir());
    assert_eq!(records_in(&scratch), [] as [String; 0]);
}

/// `boomdrive run` over a repository whose origin never answers, with its
/// fetch in flight, and the pid that leads the fetch's group, as its
/// record names it.
fn fetching(scratch: &Scratch) -> (Running, u32) {
    let origin = scratch.silent("agentplot/flume");
    scratch.configure(&keeping(&["agentplot/flume"]));
    let running = Running(
        scratch
            .boomdrive()
            .arg("run")
            .stderr(Stdio::null())
            .spawn()
            .expect("boomdrive runs"),
    );
    assert!(
        origin.taken(Duration::from_secs(10)),
        "the fetch never reached its origin"
    );
    let records = records_in(scratch);
    let [record] = &records[..] else {
        panic!("the records: {records:?}");
    };
    (running, record.parse().expect("a record named by its pid"))
}

/// A group left by a runner that was killed: a runner killed by `SIGKILL`
/// with a fetch in flight leaves the fetch's group running, and a runner
/// that then starts on the same data directory ends that group before its
/// first child, `git --version`, runs, and removes its record.
#[test]
fn a_group_left_by_a_killed_runner_is_ended_at_the_next_start() {
    let scratch = Scratch::new();
    let (mut running, leader) = fetching(&scratch);
    signal(&running, libc::SIGKILL);
    running.0.wait().expect("the runner killed");
    assert!(runs(leader), "the killed runner's fetch ended with it");

    let seen = scratch.root.join("seen");
    old_git(
        &scratch,
        &format!(
            "if kill -0 {leader} 2>/dev/null; then echo runs; else echo ended; fi > '{}'",
            seen.display()
        ),
    );
    let output = scratch
        .boomdrive()
        .arg("run")
        .output()
        .expect("boomdrive runs");

    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert_eq!(
        std::fs::read_to_string(&seen).expect("the first child ran"),
        "ended\n"
    );
    assert!(ends(leader), "the leftover group was not ended");
    assert_eq!(records_in(&scratch), [] as [String; 0]);
}

/// A record whose pid another process now has: a record in `children/`
/// names a runner that has ended and a pid whose process started long
/// after the record was written; the runner sends that process no signal,
/// and removes the record.
#[test]
fn a_record_whose_pid_another_process_has_is_removed_unsignalled() {
    let scratch = Scratch::new();
    scratch.configure(&keeping(&["agentplot/flume"]));
    let mut ended = Command::new("true").spawn().expect("a process");
    let owner = ended.id();
    ended.wait().expect("it ends");
    let mut other = Command::new("sleep")
        .arg("600")
        .spawn()
        .expect("another process");
    let children = scratch.data().join("children");
    std::fs::create_dir_all(&children).expect("children/");
    let record = children.join(other.id().to_string());
    std::fs::write(
        &record,
        format!("format: weir-child/1\nowner: {owner}\nowner-start: 1\nwhat: git\n"),
    )
    .expect("the record");
    File::options()
        .write(true)
        .open(&record)
        .expect("the record")
        .set_modified(SystemTime::now() - Duration::from_secs(3600))
        .expect("written an hour ago");
    old_git(&scratch, "");

    let output = scratch
        .boomdrive()
        .arg("run")
        .output()
        .expect("boomdrive runs");

    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    let still = other.try_wait().expect("its status");
    let _ = other.kill();
    let _ = other.wait();
    assert_eq!(still, None, "the other process was signalled");
    assert!(!record.exists(), "the record is left");
}

/// A second runner on the same data directory: while a runner's fetch
/// runs with its record, a second runner is refused, and the first
/// runner's child runs on with its record.
#[test]
fn a_second_runner_leaves_the_first_runners_children() {
    let scratch = Scratch::new();
    let (running, leader) = fetching(&scratch);

    let output = scratch
        .boomdrive()
        .args(["run", "--once"])
        .output()
        .expect("boomdrive runs");

    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert_eq!(
        stderr(&output),
        format!(
            "boomdrive: the data directory {} is held by a running runner\n",
            scratch.data().display()
        )
    );
    assert!(runs(leader), "the first runner's fetch was ended");
    assert_eq!(records_in(&scratch), [leader.to_string()]);
    drop(running);
}

/// A launch in flight at the stop runs to its end: `boomdrive run` is sent
/// `SIGTERM` while a stand-in `flume launch` that it started holds for one
/// second; the launch is sent no signal and runs to its end, and the
/// runner exits after it.
#[test]
fn a_launch_in_flight_at_the_stop_runs_to_its_end() {
    let scratch = Scratch::new();
    scratch.origin(KEPT);
    state_repository(&scratch, &[launch_request()]);
    scratch.configure(&carrying());
    let tools = Tools::new(&scratch);
    tools.flume.answers("launch", "launch.json", 0);
    let dir = tools.flume.dir.path().to_path_buf();
    let (launching, launched, signalled): (PathBuf, PathBuf, PathBuf) = (
        dir.join("launching"),
        dir.join("launched"),
        dir.join("signalled"),
    );
    program(
        &tools.flume.program(),
        "dir=$(dirname \"$0\")\n\
         what=$2\n\
         if [ \"$what\" = status ] && [ $# -gt 2 ]; then what=status-of; fi\n\
         if [ \"$what\" = launch ]; then\n\
           trap 'touch \"$dir/signalled\"' TERM INT HUP\n\
           touch \"$dir/launching\"\n\
           sleep 1\n\
           touch \"$dir/launched\"\n\
         fi\n\
         if [ -e \"$dir/$what.stdout\" ]; then cat \"$(cat \"$dir/$what.stdout\")\"; fi\n\
         if [ -e \"$dir/$what.exit\" ]; then exit \"$(cat \"$dir/$what.exit\")\"; fi\n\
         exit 0",
    );
    let mut running = Running(
        tools
            .boomdrive(&scratch)
            .arg("run")
            .stderr(Stdio::null())
            .spawn()
            .expect("boomdrive runs"),
    );
    assert!(appears(&launching), "flume launch never ran");

    signal(&running, libc::SIGTERM);
    let status = exits_within(&mut running, Duration::from_secs(10));

    assert_eq!(status.code(), Some(0));
    assert!(
        launched.exists(),
        "the runner exited before the launch ended"
    );
    assert!(!signalled.exists(), "the launch was sent a signal");
}
