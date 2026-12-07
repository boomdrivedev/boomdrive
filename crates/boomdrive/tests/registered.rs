//! The repositories the cloud registers to each drive the host's
//! attachments name, read from each `host.toml` as a layer over the
//! runner's configuration and kept as the configuration's own are
//! (a-connected-host-clones-each-repository-registered-to-its-drives), on
//! the scratch host with its origins: the runner runs in the test's
//! process, reads the host's attachments in the scratch home's accounts
//! folder, whose files `attach_registered` writes, and gives flume host's
//! stub, as `tests/local_layer.rs` runs it.

mod common;
mod fakes;

use boomdrive::config::Address;
use boomdrive::run::{Notices, Programs, Runner, Stopper};
use common::Scratch;
use fakes::{attach_registered, Stub, StubHost};
use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::sync::Mutex;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

/// How long a test waits for a line it expects: a guard against a hang,
/// never a bound a test asserts.
const PATIENCE: Duration = Duration::from_secs(30);

/// The scratch home's flume accounts folder, which the runner reads.
fn accounts(scratch: &Scratch) -> PathBuf {
    scratch.home.join(".config/flume/accounts")
}

/// A runner started on the scratch host's default configuration file, a
/// stub `flume` its tools, reading the scratch accounts folder and giving
/// the stub flume host, with the stubs it holds.
fn runner(scratch: &Scratch) -> (Runner, Stub, StubHost, tokio::runtime::Runtime) {
    let overlay = scratch.overlay();
    let var = |name: &str| {
        overlay
            .iter()
            .find(|(key, _)| key.as_os_str() == OsStr::new(name))
            .map(|(_, value)| value.clone())
    };
    let runtime = tokio::runtime::Runtime::new().expect("the edge's runtime");
    let edge = boomdrive::run::Edge::of(runtime.handle());
    let mut runner =
        Runner::start(None, var, scratch.runner_git(), edge).expect("the runner starts");
    let flume = Stub::new();
    runner.tools(Programs {
        flume: flume.program(),
        sluice: scratch.root.join("absent/sluice"),
        millpond: scratch.root.join("absent/millpond"),
    });
    runner.attachments(accounts(scratch));
    let host = StubHost::new(&scratch.root);
    runner.flume_socket(host.socket.clone());
    (runner, flume, host, runtime)
}

/// The runner's loop, running in a thread of the test's.
struct Running {
    stopper: Stopper,
    notices: Notices,
    lines: Receiver<String>,
    thread: JoinHandle<()>,
    /// The stubs the runner runs, held while it runs.
    _flume: Stub,
    host: StubHost,
    /// The edge's runtime, dropped after the runner's thread.
    _runtime: tokio::runtime::Runtime,
}

impl Running {
    /// Starts the runner on the scratch host, and its loop.
    fn start(scratch: &Scratch) -> Running {
        let (mut runner, flume, host, runtime) = runner(scratch);
        let stopper = runner.stopper();
        let notices = runner.notices();
        let (said, lines) = mpsc::channel();
        let thread = thread::spawn(move || {
            runner.keep(&|line| {
                let _ = said.send(line);
            })
        });
        Running {
            stopper,
            notices,
            lines,
            thread,
            _flume: flume,
            host,
            _runtime: runtime,
        }
    }

    /// The lines said from the last read until `line`, it the last;
    /// panics where it is not said in time.
    fn until(&self, line: &str) -> Vec<String> {
        let deadline = Instant::now() + PATIENCE;
        let mut said = Vec::new();
        while let Ok(next) = self
            .lines
            .recv_timeout(deadline.saturating_duration_since(Instant::now()))
        {
            let done = next == line;
            said.push(next);
            if done {
                return said;
            }
        }
        panic!("{line:?} not said in time; said: {said:#?}");
    }

    /// Waits until flume host's stub has been given `asks` asks, one at
    /// each keeping pass that names a cloud drive, and gives the lines
    /// said since the last read.
    fn passes(&self, asks: usize) -> Vec<String> {
        let deadline = Instant::now() + PATIENCE;
        while self.host.given().len() < asks {
            assert!(
                Instant::now() < deadline,
                "{asks} keeping passes in time; given: {:#?}",
                self.host.given()
            );
            thread::sleep(Duration::from_millis(10));
        }
        self.lines.try_iter().collect()
    }

    /// Stops the runner, and gives the lines said from the last read, its
    /// stop the last.
    fn stop(self) -> Vec<String> {
        self.stopper.stop();
        self.thread.join().expect("the loop ends");
        self.lines.try_iter().collect()
    }
}

/// The lines `runner`'s `run --once` says.
fn once(runner: &mut Runner) -> Vec<String> {
    let lines = Mutex::new(Vec::new());
    runner.once(&|line| lines.lock().expect("the lines").push(line));
    lines.into_inner().expect("the lines")
}

/// The configuration of the drive `home`, naming `cloud_id = "drv-a"` and
/// keeping `addresses`, fetched every `interval`, with `top` above it.
fn home_drv_a(top: &str, interval: &str, addresses: &[&str]) -> String {
    let entries: Vec<String> = addresses.iter().map(|a| format!("{a:?}")).collect();
    format!(
        "{top}fetch_interval = \"{interval}\"\n\
         [accounts.own.drives.home]\n\
         repositories = [{}]\n\
         cloud_id = \"drv-a\"\n",
        entries.join(", ")
    )
}

/// The lines a pass says when it clones `address`, at `commit`.
fn cloned(scratch: &Scratch, address: &str, commit: &str) -> [String; 2] {
    [
        format!("{address}: cloned from https://github.com/{address}.git"),
        format!(
            "{address}: view made at {}, at origin/main {}",
            view(scratch, address).display(),
            &commit[..7]
        ),
    ]
}

/// The line a pass says when origin's `main` of `address` moved to
/// `commit`.
fn moved(address: &str, commit: &str) -> String {
    format!("{address}: view moved to origin/main at {}", &commit[..7])
}

/// The view of `address` under the scratch repository root.
fn view(scratch: &Scratch, address: &str) -> PathBuf {
    scratch.home.join("Code").join(address)
}

/// The workspace of the drive `drive` at the scratch repository root.
fn workspace(scratch: &Scratch, drive: &str) -> PathBuf {
    scratch.home.join(format!("Code/{drive}.code-workspace"))
}

/// The `folders` of the workspace at `file`, each its path.
fn folders(file: &Path) -> Vec<String> {
    let workspace: serde_json::Value =
        serde_json::from_slice(&fs::read(file).expect("the workspace")).expect("JSON");
    workspace["folders"]
        .as_array()
        .expect("its folders")
        .iter()
        .map(|folder| folder["path"].as_str().expect("a path").to_string())
        .collect()
}

/// The line said of the cloud drive `id` kept as the drive `drive`.
fn kept_as(id: &str, drive: &str) -> String {
    format!(
        "boomdrive: the cloud drive {id} is kept as the drive {drive}, for the repositories \
         registered to it"
    )
}

/// Every file under `folder`, by its path, with its bytes.
fn listing(folder: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut files = BTreeMap::new();
    let mut folders = vec![folder.to_path_buf()];
    while let Some(at) = folders.pop() {
        let Ok(entries) = fs::read_dir(&at) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                folders.push(path);
            } else {
                files.insert(path.clone(), fs::read(&path).expect("a file"));
            }
        }
    }
    files
}

/// A repository picked while the runner runs: the running runner keeps
/// `example/crew` in the drive `home` for `drv-a`, `host.toml` then gains
/// `agentplot/flume` among `drv-a`'s registered repositories, and the
/// next keeping pass clones it, with no restart and no change to the
/// configuration's files.
#[test]
fn a_repository_picked_while_the_runner_runs() {
    let scratch = Scratch::new();
    let crew = scratch.origin("example/crew");
    let flume = scratch.origin("agentplot/flume");
    let configuration = home_drv_a("", "1s", &["example/crew"]);
    scratch.configure(&configuration);
    attach_registered(
        &accounts(&scratch),
        "acct-1",
        &[("drv-a", None)],
        &[("drv-a", &["example/crew"])],
    );

    let running = Running::start(&scratch);
    running.until(&cloned(&scratch, "example/crew", &crew.tip("main"))[1]);
    assert!(!scratch.container("agentplot/flume").exists());

    attach_registered(
        &accounts(&scratch),
        "acct-1",
        &[("drv-a", None)],
        &[("drv-a", &["agentplot/flume", "example/crew"])],
    );
    let made = cloned(&scratch, "agentplot/flume", &flume.tip("main"));
    let said = running.until(&made[1]);
    assert!(said.ends_with(&made), "{said:#?}");
    running.stop();

    assert!(scratch.clone_of("agentplot/flume").exists());
    assert!(view(&scratch, "agentplot/flume").join(".git").exists());
    assert_eq!(
        fs::read_to_string(scratch.config_file()).expect("the configuration"),
        configuration
    );
    assert!(!scratch.local_file().exists(), "no local layer is written");
}

/// A landing on a registered repository: the running runner keeps the
/// registered `agentplot/flume`, origin's `main` gains a commit, and told
/// of a landing on it, the runner fetches it before the next keeping pass.
#[test]
fn a_landing_on_a_registered_repository() {
    let scratch = Scratch::new();
    let flume = scratch.origin("agentplot/flume");
    scratch.configure(&home_drv_a("", "1h", &[]));
    attach_registered(
        &accounts(&scratch),
        "acct-1",
        &[("drv-a", None)],
        &[("drv-a", &["agentplot/flume"])],
    );

    let running = Running::start(&scratch);
    running.until(&cloned(&scratch, "agentplot/flume", &flume.tip("main"))[1]);
    let landed = flume.commit("main", "landed", "a landing\n");
    running
        .notices
        .landed(Address::parse("agentplot/flume").expect("an address"));
    let said = running.until(&moved("agentplot/flume", &landed));
    assert_eq!(said, [moved("agentplot/flume", &landed)]);
    assert_eq!(running.host.given().len(), 1, "no second keeping pass");
    running.stop();

    assert_eq!(
        scratch.git(
            &scratch.clone_of("agentplot/flume"),
            &["rev-parse", "refs/remotes/origin/main"]
        ),
        landed
    );
}

/// The workspaces: the drive `home` lists its own `example/crew`, then the
/// registered `agentplot/flume`, and the drive of the attachments' own
/// `fubar`, for `drv-b`, lists `example/openmob`.
#[test]
fn the_workspaces() {
    let scratch = Scratch::new();
    for address in ["example/crew", "agentplot/flume", "example/openmob"] {
        scratch.origin(address);
    }
    scratch.configure(&home_drv_a(
        "code_workspaces = true\n",
        "1h",
        &["example/crew"],
    ));
    attach_registered(
        &accounts(&scratch),
        "acct-1",
        &[("drv-a", None), ("drv-b", Some("Fubar"))],
        &[
            ("drv-a", &["agentplot/flume"]),
            ("drv-b", &["example/openmob"]),
        ],
    );

    let (mut runner, _flume, _host, _runtime) = runner(&scratch);
    let lines = once(&mut runner);

    assert_eq!(
        folders(&workspace(&scratch, "home")),
        ["example/crew", "agentplot/flume"],
        "{lines:#?}"
    );
    assert_eq!(
        folders(&workspace(&scratch, "fubar")),
        ["example/openmob"],
        "{lines:#?}"
    );
    assert!(scratch.clone_of("example/openmob").exists());
}

/// Said once by the runner: three keeping passes keep `drv-b` as the drive
/// `fubar`, and only the first says so.
#[test]
fn said_once_by_the_runner() {
    let scratch = Scratch::new();
    scratch.origin("example/openmob");
    scratch.configure(&home_drv_a("", "1s", &[]));
    attach_registered(
        &accounts(&scratch),
        "acct-1",
        &[("drv-b", Some("Fubar"))],
        &[("drv-b", &["example/openmob"])],
    );

    let running = Running::start(&scratch);
    let mut said = running.passes(3);
    said.extend(running.stop());

    let line = kept_as("drv-b", "fubar");
    assert_eq!(
        said.iter().filter(|said| **said == line).count(),
        1,
        "{said:#?}"
    );
}

/// Nothing of the configuration or of flume's written: a keeping pass
/// keeps `agentplot/flume`, registered to `drv-a`, and `example/openmob`,
/// registered to `drv-b`, which no configured drive names, and the
/// managed file, `config.local.toml`, flume's configuration folder and
/// flume's state folder are byte for byte as they were.
#[test]
fn nothing_of_the_configuration_or_of_flumes_written() {
    let scratch = Scratch::new();
    scratch.origin("agentplot/flume");
    scratch.origin("example/openmob");
    scratch.configure(&home_drv_a("", "1h", &[]));
    scratch.configure_local("[accounts.own.drives.home]\nrepositories = []\n");
    attach_registered(
        &accounts(&scratch),
        "acct-1",
        &[("drv-a", Some("Home")), ("drv-b", Some("Fubar"))],
        &[
            ("drv-a", &["agentplot/flume"]),
            ("drv-b", &["example/openmob"]),
        ],
    );
    let state = scratch.home.join(".local/state/flume");
    fs::create_dir_all(&state).expect("flume's state folder");
    fs::write(state.join("repositories.json"), r#"{"drives":{}}"#).expect("a file of flume's");
    let configuration = listing(&scratch.home.join(".config/boomdrive"));
    let flumes = listing(&scratch.home.join(".config/flume"));
    let states = listing(&state);

    let (mut runner, _flume, _host, _runtime) = runner(&scratch);
    let lines = once(&mut runner);

    assert!(scratch.clone_of("agentplot/flume").exists(), "{lines:#?}");
    assert!(scratch.clone_of("example/openmob").exists(), "{lines:#?}");
    assert_eq!(
        listing(&scratch.home.join(".config/boomdrive")),
        configuration
    );
    assert_eq!(listing(&scratch.home.join(".config/flume")), flumes);
    assert_eq!(listing(&state), states);
}
