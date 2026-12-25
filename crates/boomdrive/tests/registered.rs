//! The repositories the cloud registers to each drive the host's
//! attachments name, read from each `host.toml` as a layer over the
//! runner's configuration and kept as the configuration's own are
//! (a-connected-host-clones-each-repository-registered-to-its-drives), on
//! the scratch host with its origins: the runner runs in the test's
//! process, reads the host's attachments in the scratch home's accounts
//! folder, whose files `attach_registered` writes, and gives flume host's
//! stub, as `tests/local_layer.rs` runs it. A test counts the runner's
//! keeping passes by its keeper, never by flume host's stub, which is
//! given nothing while a `host.toml` does not read.

mod common;
mod fakes;

use boomdrive::clone::Found;
use boomdrive::config::{Address, Config};
use boomdrive::forge::Forge;
use boomdrive::locks::Locks;
use boomdrive::pass::{self, Between, HeldLists, Keeper, Keeping};
use boomdrive::run::{Notices, Programs, Runner, Stopper};
use common::Scratch;
use fakes::{attach_registered, attach_with, Stub, StubHost};
use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

/// How long a test waits for a line it expects: a guard against a hang,
/// never a bound a test asserts.
const PATIENCE: Duration = Duration::from_secs(30);

/// The scratch home's flume accounts folder, which the runner reads.
fn accounts(scratch: &Scratch) -> PathBuf {
    scratch.home.join(".config/flume/accounts")
}

/// The runner's own keeper, counting each keeping pass it ends.
struct Counted {
    keeping: Keeping,
    passes: Arc<AtomicUsize>,
}

impl Keeper for Counted {
    fn ready(&self) -> Result<(), String> {
        self.keeping.ready()
    }

    fn found(&self) -> std::io::Result<Vec<Found>> {
        self.keeping.found()
    }

    fn pass(
        &self,
        config: &Config,
        locks: &Locks,
        stop: &AtomicBool,
        between: Between<'_>,
        say: &mut dyn FnMut(String),
    ) -> pass::Outcome {
        let outcome = self.keeping.pass(config, locks, stop, between, say);
        self.passes.fetch_add(1, Ordering::SeqCst);
        outcome
    }

    fn keep_one(
        &self,
        config: &Config,
        locks: &Locks,
        address: &Address,
        say: &mut dyn FnMut(String),
    ) -> pass::Outcome {
        self.keeping.keep_one(config, locks, address, say)
    }
}

/// A runner started on the scratch host's default configuration file, its
/// clones kept as [`Runner::start`] keeps them, a stub `flume` its tools,
/// reading the scratch accounts folder and giving the stub flume host,
/// with the stubs it holds and the count of the keeping passes it ends.
fn runner(
    scratch: &Scratch,
) -> (
    Runner,
    Stub,
    StubHost,
    Arc<AtomicUsize>,
    tokio::runtime::Runtime,
) {
    let overlay = scratch.overlay();
    let var = |name: &str| {
        overlay
            .iter()
            .find(|(key, _)| key.as_os_str() == OsStr::new(name))
            .map(|(_, value)| value.clone())
    };
    let runtime = tokio::runtime::Runtime::new().expect("the edge's runtime");
    let edge = boomdrive::run::Edge::of(runtime.handle());
    let passes = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&passes);
    let mut runner = Runner::start_with(
        None,
        var,
        scratch.overlay(),
        edge,
        common::BUILD,
        move |making| {
            Box::new(Counted {
                keeping: Keeping {
                    git: making.git.clone(),
                    forge: Forge::for_runner(making.config, making.file, &making.calls.run),
                    data: making.data.to_path_buf(),
                    lists: HeldLists::default(),
                },
                passes: counted,
            })
        },
    )
    .expect("the runner starts");
    let flume = Stub::new();
    runner.tools(Programs {
        flume: flume.program(),
        sluice: scratch.root.join("absent/sluice"),
        millpond: scratch.root.join("absent/millpond"),
    });
    runner.attachments(accounts(scratch));
    let host = StubHost::new(&scratch.root);
    runner.flume_socket(host.socket.clone());
    (runner, flume, host, passes, runtime)
}

/// The runner's loop, running in a thread of the test's.
struct Running {
    stopper: Stopper,
    notices: Notices,
    lines: Receiver<String>,
    thread: JoinHandle<()>,
    /// The keeping passes the runner has ended.
    passes: Arc<AtomicUsize>,
    /// The stubs the runner runs, held while it runs.
    _flume: Stub,
    _host: StubHost,
    /// The edge's runtime, dropped after the runner's thread.
    _runtime: tokio::runtime::Runtime,
}

impl Running {
    /// Starts the runner on the scratch host, and its loop.
    fn start(scratch: &Scratch) -> Running {
        let (mut runner, flume, host, passes, runtime) = runner(scratch);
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
            passes,
            _flume: flume,
            _host: host,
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

    /// The lines said from the last read until one that `is` holds, it
    /// the last; panics where none is said in time.
    fn until_one(&self, is: impl Fn(&str) -> bool) -> Vec<String> {
        let deadline = Instant::now() + PATIENCE;
        let mut said = Vec::new();
        while let Ok(next) = self
            .lines
            .recv_timeout(deadline.saturating_duration_since(Instant::now()))
        {
            let done = is(&next);
            said.push(next);
            if done {
                return said;
            }
        }
        panic!("the line not said in time; said: {said:#?}");
    }

    /// Waits until `more` keeping passes after those ended so far have
    /// ended, and gives the lines said since the last read.
    fn more_passes(&self, more: usize) -> Vec<String> {
        self.passes(self.passes.load(Ordering::SeqCst) + more)
    }

    /// Waits until the runner has ended `passes` keeping passes, and gives
    /// the lines said since the last read.
    fn passes(&self, passes: usize) -> Vec<String> {
        let deadline = Instant::now() + PATIENCE;
        while self.passes.load(Ordering::SeqCst) < passes {
            assert!(
                Instant::now() < deadline,
                "{passes} keeping passes in time; ended: {}",
                self.passes.load(Ordering::SeqCst)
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
    assert_eq!(
        running.passes.load(Ordering::SeqCst),
        1,
        "no second keeping pass"
    );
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

    let (mut runner, _flume, _host, _passes, _runtime) = runner(&scratch);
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

    let (mut runner, _flume, _host, _passes, _runtime) = runner(&scratch);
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

/// The file of the account `account` in the scratch accounts folder.
fn host_toml(scratch: &Scratch, account: &str) -> PathBuf {
    accounts(scratch).join(account).join("host.toml")
}

/// Writes `text` at `file` by one rename, so the running runner never
/// reads it half written.
fn rewrite(file: &Path, text: &str) {
    let next = file.with_extension("next");
    fs::write(&next, text).expect("the file written");
    fs::rename(&next, file).expect("the file in place");
}

/// `account`'s `host.toml` in the scratch accounts folder, as
/// `attach_registered` writes it, put in place by one rename over
/// whatever stands there, a file of a person's among it.
fn mend(
    scratch: &Scratch,
    account: &str,
    drives: &[(&str, Option<&str>)],
    registered: &[(&str, &[&str])],
) {
    let staging = scratch.root.join("staging");
    attach_registered(&staging, account, drives, registered);
    fs::rename(
        staging.join(account).join("host.toml"),
        host_toml(scratch, account),
    )
    .expect("host.toml in place");
}

/// Whether `line` says the registered repositories in `file` are not
/// read.
fn not_read(line: &str, file: &Path) -> bool {
    line.starts_with(&format!(
        "boomdrive: {}: the registered repositories are not read, so nothing is let go: ",
        file.display()
    ))
}

/// The line said once every file reads after one did not.
const READ_AGAIN: &str = "boomdrive: the registered repositories are read again";

/// The line a pass says when it removes `address`'s clone and view.
fn removed(address: &str) -> String {
    format!("{address}: removed: clone and view")
}

/// The line a pass says when it writes `file` with `folders`.
fn workspace_written(file: &Path, folders: &str) -> String {
    format!(
        "boomdrive: workspace written at {}: {folders}",
        file.display()
    )
}

/// A running runner keeping the registered `agentplot/flume`, its clone
/// and its view made, for `drv-a`, which the drive `home` names, fetched
/// each second, with `top` above the configuration; and its origin.
fn keeping_flume<'a>(scratch: &'a Scratch, top: &str) -> (Running, common::Origin<'a>) {
    let flume = scratch.origin("agentplot/flume");
    scratch.configure(&home_drv_a(top, "1s", &[]));
    attach_registered(
        &accounts(scratch),
        "acct-1",
        &[("drv-a", None)],
        &[("drv-a", &["agentplot/flume"])],
    );
    let running = Running::start(scratch);
    running.until(&cloned(scratch, "agentplot/flume", &flume.tip("main"))[1]);
    (running, flume)
}

/// Removed on the page: `host.toml` gives `drv-a` an empty list, and the
/// next keeping pass removes the clone and the clean view of
/// `agentplot/flume`, and names them.
#[test]
fn removed_on_the_page() {
    let scratch = Scratch::new();
    let (running, _origin) = keeping_flume(&scratch, "");

    attach_registered(
        &accounts(&scratch),
        "acct-1",
        &[("drv-a", None)],
        &[("drv-a", &[])],
    );
    running.until(&removed("agentplot/flume"));
    running.stop();

    assert!(!scratch.container("agentplot/flume").exists());
    assert!(!view(&scratch, "agentplot/flume").exists());
}

/// Removed while it holds work: the view holds an uncommitted change when
/// its registration ends, so the next keeping pass leaves its clone and
/// its view, names what holds them, and fetches it no more.
#[test]
fn removed_while_it_holds_work() {
    let scratch = Scratch::new();
    let (running, origin) = keeping_flume(&scratch, "");
    let held = view(&scratch, "agentplot/flume");
    fs::write(held.join("README"), "mine\n").expect("a change in the view");

    attach_registered(
        &accounts(&scratch),
        "acct-1",
        &[("drv-a", None)],
        &[("drv-a", &[])],
    );
    running.until("agentplot/flume: left: held by the view's changes in 1 file");
    let bare = scratch.clone_of("agentplot/flume");
    let before = scratch.git(&bare, &["rev-parse", "refs/remotes/origin/main"]);
    let later = origin.commit("main", "later", "after it was let go\n");
    running.more_passes(2);
    running.stop();

    assert_eq!(
        scratch.git(&bare, &["rev-parse", "refs/remotes/origin/main"]),
        before,
        "a clone let go is fetched no more"
    );
    assert_ne!(before, later);
    assert_eq!(
        fs::read_to_string(held.join("README")).expect("the change"),
        "mine\n"
    );
}

/// A drive of its own that leaves: `drv-b` leaves the account's
/// `host.toml`, and the next keeping pass removes the clone and the clean
/// view of `example/openmob`, and the workspace of the drive `fubar`.
#[test]
fn a_drive_of_its_own_that_leaves() {
    let scratch = Scratch::new();
    scratch.origin("example/openmob");
    scratch.configure(&home_drv_a("code_workspaces = true\n", "1s", &[]));
    attach_registered(
        &accounts(&scratch),
        "acct-1",
        &[("drv-a", None), ("drv-b", Some("Fubar"))],
        &[("drv-b", &["example/openmob"])],
    );
    let fubar = workspace(&scratch, "fubar");

    let running = Running::start(&scratch);
    running.until(&workspace_written(&fubar, "example/openmob"));
    attach_registered(&accounts(&scratch), "acct-1", &[("drv-a", None)], &[]);
    let taken = format!(
        "boomdrive: workspace removed at {}: its drive fubar has left the configuration",
        fubar.display()
    );
    let said = running.until(&taken);
    running.stop();

    assert!(said.contains(&removed("example/openmob")), "{said:#?}");
    assert!(!scratch.container("example/openmob").exists());
    assert!(!view(&scratch, "example/openmob").exists());
    assert!(!fubar.exists());
}

/// A `host.toml` broken while running: the next passes remove neither
/// `agentplot/flume`'s clone nor its view and leave every workspace as it
/// is; once the file reads again with no registration of it, the pass
/// after lets it go.
#[test]
fn a_host_toml_broken_while_running() {
    let scratch = Scratch::new();
    let (running, _origin) = keeping_flume(&scratch, "code_workspaces = true\n");
    let home = workspace(&scratch, "home");
    running.until(&workspace_written(&home, "agentplot/flume"));

    let file = host_toml(&scratch, "acct-1");
    rewrite(&file, "not = [toml");
    running.until_one(|line| not_read(line, &file));
    let said = running.more_passes(2);

    assert!(scratch.clone_of("agentplot/flume").exists(), "{said:#?}");
    assert!(view(&scratch, "agentplot/flume").exists());
    assert_eq!(folders(&home), ["agentplot/flume"]);
    assert!(
        !said
            .iter()
            .any(|line| line.starts_with("boomdrive: workspace")),
        "{said:#?}"
    );

    mend(&scratch, "acct-1", &[("drv-a", None)], &[("drv-a", &[])]);
    running.until(READ_AGAIN);
    let said = running.until(&workspace_written(&home, "no folders"));
    running.stop();

    assert!(said.contains(&removed("agentplot/flume")), "{said:#?}");
    assert!(!scratch.container("agentplot/flume").exists());
    assert_eq!(folders(&home), [] as [String; 0]);
}

/// A value that is not a list: `host.toml` gives `drv-a` the string
/// `"agentplot/flume"`, and a keeping pass lets go of no repository.
#[test]
fn a_value_that_is_not_a_list() {
    let scratch = Scratch::new();
    let (running, _origin) = keeping_flume(&scratch, "");

    let table: toml::Table =
        toml::from_str("registered_repositories = { drv-a = \"agentplot/flume\" }").expect("TOML");
    let staging = scratch.root.join("staging");
    attach_with(&staging, "acct-1", &[("drv-a", None)], table);
    let file = host_toml(&scratch, "acct-1");
    fs::rename(staging.join("acct-1/host.toml"), &file).expect("host.toml in place");
    running.until_one(|line| not_read(line, &file));
    let said = running.more_passes(2);
    running.stop();

    assert!(
        !said.iter().any(|line| line.contains("removed")),
        "{said:#?}"
    );
    assert!(scratch.clone_of("agentplot/flume").exists());
    assert!(view(&scratch, "agentplot/flume").exists());
}

/// A fault said once by the runner: `acct-1/host.toml` is `not = [toml`
/// for three keeping passes, then mended, and the runner says one line
/// naming it as not read, then one line saying the registered
/// repositories are read again.
#[test]
fn a_fault_said_once_by_the_runner() {
    let scratch = Scratch::new();
    scratch.configure(&home_drv_a("", "1s", &[]));
    let file = host_toml(&scratch, "acct-1");
    fs::create_dir_all(file.parent().expect("its folder")).expect("the account's folder");
    fs::write(&file, "not = [toml").expect("a broken host.toml");

    let running = Running::start(&scratch);
    let mut said = running.passes(3);
    mend(&scratch, "acct-1", &[("drv-a", None)], &[("drv-a", &[])]);
    said.extend(running.until(READ_AGAIN));
    said.extend(running.more_passes(2));
    said.extend(running.stop());

    let of_the_layer: Vec<&String> = said
        .iter()
        .filter(|line| line.contains("registered repositories"))
        .collect();
    assert_eq!(of_the_layer.len(), 2, "{said:#?}");
    assert!(not_read(of_the_layer[0], &file), "{said:#?}");
    assert_eq!(of_the_layer[1], READ_AGAIN);
}

/// Cloned at the next pass, by the binary: `boomdrive run --once` on the
/// scratch host, the drive `home` naming `drv-a` and keeping no
/// repository, and the scratch environment's flume accounts folder
/// holding a `host.toml` that registers `agentplot/flume` to `drv-a`,
/// makes its bare clone in the data directory and its view under the
/// repository root (logic-is-tested-as-units-and-few-tests-run-the-binary).
#[test]
fn cloned_at_the_next_pass() {
    let scratch = Scratch::new();
    let flume = scratch.origin("agentplot/flume");
    scratch.configure(&home_drv_a("", "1h", &[]));
    attach_registered(
        &accounts(&scratch),
        "acct-1",
        &[("drv-a", None)],
        &[("drv-a", &["agentplot/flume"])],
    );

    let output = scratch
        .boomdrive()
        .args(["run", "--once"])
        .output()
        .expect("boomdrive runs");

    let said = String::from_utf8_lossy(&output.stderr).into_owned();
    assert_eq!(output.status.code(), Some(0), "{said}");
    let bare = scratch.clone_of("agentplot/flume");
    assert_eq!(
        scratch.git(&bare, &["rev-parse", "--is-bare-repository"]),
        "true",
        "{said}"
    );
    assert_eq!(
        scratch.git(&bare, &["rev-parse", "refs/remotes/origin/main"]),
        flume.tip("main")
    );
    let view = view(&scratch, "agentplot/flume");
    assert_eq!(
        scratch.git(&view, &["rev-parse", "HEAD"]),
        flume.tip("main"),
        "{said}"
    );
}
