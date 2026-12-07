//! The drives in the cloud that the runner's drives name, by their
//! `cloud_id` or by the cloud drive each takes from the registered layer,
//! read at each keeping pass, and their repositories given to flume host
//! (the-runner-gives-flume-host-each-drives-repositories-by-one-ask),
//! with nothing of the configuration or of flume's written: the runner
//! runs in the test's process over a scratch home, its keeper keeping
//! nothing, reads the host's attachments in a scratch accounts folder, and
//! asks a stub flume host on a scratch socket.

mod fakes;

use boomdrive::clone::Found;
use boomdrive::config::{Address, Config};
use boomdrive::git::Git;
use boomdrive::locks::Locks;
use boomdrive::pass::{self, Between, Keeper};
use boomdrive::run::{Edge, Runner, Stopper};
use fakes::{attach_named, attach_registered, StubHost};
use serde_json::json;
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;
use tempfile::TempDir;

/// How long a test waits, in real time, for the runner's thread to do
/// what its clock has made due: a guard against a hang, never a bound a
/// test asserts.
const PATIENCE: Duration = Duration::from_secs(60);

/// A second of the edge's clock.
const SECOND: Duration = Duration::from_secs(1);

/// A keeper that keeps nothing.
struct Quiet;

impl Keeper for Quiet {
    fn ready(&self) -> Result<(), String> {
        Ok(())
    }

    fn found(&self) -> std::io::Result<Vec<Found>> {
        Ok(Vec::new())
    }

    fn pass(
        &self,
        _: &Config,
        _: &Locks,
        _: &AtomicBool,
        _: Between<'_>,
        _: &mut dyn FnMut(String),
    ) -> pass::Outcome {
        pass::Outcome::Kept
    }

    fn keep_one(
        &self,
        _: &Config,
        _: &Locks,
        _: &Address,
        _: &mut dyn FnMut(String),
    ) -> pass::Outcome {
        pass::Outcome::Kept
    }
}

/// One keeping pass's drives, each by its name with the repositories it
/// keeps, as written.
type Drives = Vec<(String, Vec<String>)>;

/// A keeper that keeps nothing, recording each keeping pass's drives.
#[derive(Clone, Default)]
struct Recording(Arc<Mutex<Vec<Drives>>>);

impl Recording {
    /// Each keeping pass's drives, in turn.
    fn passes(&self) -> Vec<Drives> {
        self.0.lock().expect("the passes").clone()
    }
}

impl Keeper for Recording {
    fn ready(&self) -> Result<(), String> {
        Ok(())
    }

    fn found(&self) -> std::io::Result<Vec<Found>> {
        Ok(Vec::new())
    }

    fn pass(
        &self,
        config: &Config,
        _: &Locks,
        _: &AtomicBool,
        _: Between<'_>,
        _: &mut dyn FnMut(String),
    ) -> pass::Outcome {
        let drives = config
            .drives()
            .map(|drive| {
                (
                    drive.name.clone(),
                    drive.kept().map(ToString::to_string).collect(),
                )
            })
            .collect();
        self.0.lock().expect("the passes").push(drives);
        pass::Outcome::Kept
    }

    fn keep_one(
        &self,
        _: &Config,
        _: &Locks,
        _: &Address,
        _: &mut dyn FnMut(String),
    ) -> pass::Outcome {
        pass::Outcome::Kept
    }
}

/// A scratch home: the runner's configuration under it, its data
/// directory, and flume's accounts folder.
struct Home {
    dir: TempDir,
}

impl Home {
    /// A home whose managed layer is `text`.
    fn new(text: &str) -> Home {
        let home = Home {
            dir: tempfile::tempdir().expect("a home"),
        };
        let file = home.config_file();
        fs::create_dir_all(file.parent().expect("its folder")).expect("its folder");
        fs::write(&file, text).expect("the configuration");
        home
    }

    fn config_file(&self) -> PathBuf {
        self.dir.path().join(".config/boomdrive/config.toml")
    }

    fn data(&self) -> PathBuf {
        self.dir.path().join(".local/share/boomdrive")
    }

    /// flume's accounts folder of the home.
    fn accounts(&self) -> PathBuf {
        self.dir.path().join(".config/flume/accounts")
    }

    /// `account`'s `host.toml`, naming `drives`, each an id with its name.
    fn attach(&self, account: &str, drives: &[(&str, &str)]) {
        let drives: Vec<(&str, Option<&str>)> =
            drives.iter().map(|(id, name)| (*id, Some(*name))).collect();
        attach_named(&self.accounts(), account, &drives);
    }

    /// A runner started over the home, on `edge`, its keeper keeping
    /// nothing, reading the home's accounts folder.
    fn runner(&self, edge: Edge) -> Runner {
        self.runner_keeping(edge, Box::new(Quiet))
    }

    /// A runner started over the home, on `edge`, its keeper `keeper`,
    /// reading the home's accounts folder.
    fn runner_keeping(&self, edge: Edge, keeper: Box<dyn Keeper>) -> Runner {
        let root = self.dir.path().to_path_buf();
        let var = move |name: &str| (name == "HOME").then(|| OsString::from(&root));
        let mut runner = Runner::start_with(None, var, Git::default(), edge, |_, _, _, _| keeper)
            .expect("the runner starts");
        runner.attachments(self.accounts());
        runner
    }
}

impl Home {
    /// A stub flume host, and a runner started over the home as
    /// [`Home::runner`] starts it, asking that flume host on its socket.
    fn runner_and_host(&self, edge: Edge) -> (Runner, StubHost) {
        let host = StubHost::new(self.dir.path());
        let mut runner = self.runner(edge);
        runner.flume_socket(host.socket.clone());
        (runner, host)
    }

    /// Writes `text` as the runner's local layer.
    fn local(&self, text: &str) {
        fs::write(self.config_file().with_file_name("config.local.toml"), text)
            .expect("the local layer");
    }
}

/// The runner's loop, on a thread of the test's, on a paused clock.
struct Looping {
    stopper: Stopper,
    thread: JoinHandle<()>,
    lines: Receiver<String>,
    runtime: tokio::runtime::Runtime,
}

impl Looping {
    /// Starts `runner`'s loop, its edge on `runtime`'s paused clock.
    fn start(mut runner: Runner, runtime: tokio::runtime::Runtime) -> Looping {
        let stopper = runner.stopper();
        let (said, lines) = mpsc::channel();
        let thread = thread::spawn(move || {
            runner.keep(&|line| {
                let _ = said.send(line);
            })
        });
        Looping {
            stopper,
            thread,
            lines,
            runtime,
        }
    }

    /// Moves the edge's clock on by `by`, ending each wait it makes due.
    fn advance(&self, by: Duration) {
        self.runtime.block_on(tokio::time::advance(by));
    }

    /// Stops the loop, and gives every line it said.
    fn stop(self) -> Vec<String> {
        self.stopper.stop();
        self.thread.join().expect("the loop ends");
        self.lines.try_iter().collect()
    }
}

/// Whether `holds` comes to hold within [`PATIENCE`], in real time.
fn patiently(holds: impl Fn() -> bool) -> bool {
    let deadline = std::time::Instant::now() + PATIENCE;
    while !holds() {
        if std::time::Instant::now() >= deadline {
            return false;
        }
        thread::sleep(Duration::from_millis(10));
    }
    true
}

/// Runs `passes` keeping passes of `looping`, one at once and one each
/// second after, waiting after each until `host` has been given as many
/// asks.
fn keeping_passes(looping: &Looping, host: &StubHost, passes: usize) {
    for pass in 1..=passes {
        if pass > 1 {
            looping.advance(SECOND);
        }
        assert!(
            patiently(|| host.given().len() >= pass),
            "the pass {pass} gives flume host the drives; asked: {:#?}",
            host.asks()
        );
    }
}

/// The asks of `host` that are no repositories ask.
fn other_asks(host: &StubHost) -> Vec<String> {
    host.asks()
        .into_iter()
        .filter(|ask| !ask.starts_with(r#"{"ask":"repositories""#))
        .collect()
}

/// The drive `home`, keeping `agentplot/flume` and naming `drv-a` as its
/// `cloud_id`, fetched each second, naming no control plane.
const HOME_DRV_A: &str = "\
fetch_interval = \"1s\"
[accounts.own.drives.home]
repositories = [\"agentplot/flume\"]
cloud_id = \"drv-a\"
";

/// A runtime whose clock is paused, and its edge.
fn paused() -> (tokio::runtime::Runtime, Edge) {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .start_paused(true)
        .build()
        .expect("a runtime");
    let edge = Edge::of(runtime.handle());
    (runtime, edge)
}

/// The lines `runner`'s `run --once` says.
fn once(runner: &mut Runner) -> Vec<String> {
    let lines = Mutex::new(Vec::new());
    runner.once(&|line| lines.lock().expect("the lines").push(line));
    lines.into_inner().expect("the lines")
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

/// The configuration of the drives `boomdrive` and `afterthought`, each
/// keeping one repository and naming no `cloud_id`.
const TWO_DRIVES: &str = "\
fetch_interval = \"1h\"
[accounts.own.drives.boomdrive]
repositories = [\"boomdrivedev/flume\"]
[accounts.own.drives.afterthought]
repositories = [\"afterthought/swancloud\"]
";

/// The drive `afterthought`, keeping `afterthought/swancloud` and
/// `afterthought/website` and naming no `cloud_id`, fetched each second.
const AFTERTHOUGHT: &str = "\
fetch_interval = \"1s\"
[accounts.own.drives.afterthought]
repositories = [\"afterthought/swancloud\", \"afterthought/website\"]
";

/// `acct-1/host.toml` of `home`, naming `drv-b` as `Afterthought` and
/// registering both of `afterthought`'s repositories to it.
fn attach_afterthought(home: &Home) {
    attach_registered(
        &home.accounts(),
        "acct-1",
        &[("drv-b", Some("Afterthought"))],
        &[("drv-b", &["afterthought/swancloud", "afterthought/website"])],
    );
}

/// What the stub flume host is given of `afterthought` taking `drv-b`.
fn afterthought_given() -> serde_json::Value {
    json!({"drv-b": ["afterthought/swancloud", "afterthought/website"]})
}

/// A stub flume host, a recording keeper, and a runner started over `home`
/// on `edge`, keeping by that keeper and asking that flume host.
fn recorded(home: &Home, edge: Edge) -> (Runner, StubHost, Recording) {
    let recording = Recording::default();
    let host = StubHost::new(home.dir.path());
    let mut runner = home.runner_keeping(edge, Box::new(recording.clone()));
    runner.flume_socket(host.socket.clone());
    (runner, host, recording)
}

/// Runs keeping passes of `looping` until `recording` holds `passes` of
/// them, the clock moved on by a second before each but the first.
fn recorded_passes(looping: &Looping, recording: &Recording, passes: usize) {
    let had = recording.passes().len();
    for pass in had + 1..=passes {
        if pass > 1 {
            looping.advance(SECOND);
        }
        assert!(
            patiently(|| recording.passes().len() >= pass),
            "the keeping pass {pass}"
        );
    }
}

/// A drive the runner linked by its name keeps its registration: the data
/// directory holds an earlier runner's `drive-links.json`, `host.toml`
/// names `drv-b` as `Afterthought` and registers both of `afterthought`'s
/// repositories to it, and a keeping pass gives `drv-b` both, leaving the
/// links file byte for byte as it was.
#[test]
fn a_drive_the_runner_linked_by_its_name_keeps_its_registration() {
    let home = Home::new(AFTERTHOUGHT);
    attach_afterthought(&home);
    fs::create_dir_all(home.data()).expect("the data directory");
    let links = home.data().join("drive-links.json");
    let earlier = b"{\n  \"links\": {\n    \"afterthought\": \"drv-b\"\n  }\n}\n";
    fs::write(&links, earlier).expect("an earlier runner's links");
    let (_runtime, edge) = paused();
    let (mut runner, host) = home.runner_and_host(edge);
    let lines = once(&mut runner);

    assert_eq!(host.given(), [afterthought_given()], "{lines:#?}");
    assert_eq!(fs::read(&links).expect("the links file"), earlier);
}

/// A `host.toml` broken while running: `afterthought` takes `drv-b`, and a
/// keeping pass gives it; while `acct-1/host.toml` is not TOML, two
/// keeping passes ask the stub flume host nothing; the pass after it is
/// mended gives `drv-b` again.
#[test]
fn a_host_toml_broken_while_running() {
    let home = Home::new(AFTERTHOUGHT);
    attach_afterthought(&home);
    let (runtime, edge) = paused();
    let (runner, host, recording) = recorded(&home, edge);
    let looping = Looping::start(runner, runtime);
    recorded_passes(&looping, &recording, 1);
    assert_eq!(host.given(), [afterthought_given()]);

    let file = home.accounts().join("acct-1").join("host.toml");
    fs::write(&file, "not = [toml").expect("the file broken");
    recorded_passes(&looping, &recording, 3);
    assert_eq!(host.asks().len(), 1, "no ask while the file does not read");

    fs::remove_file(&file).expect("the broken file removed");
    attach_afterthought(&home);
    recorded_passes(&looping, &recording, 4);
    let lines = looping.stop();
    assert_eq!(
        host.given(),
        [afterthought_given(), afterthought_given()],
        "{lines:#?}"
    );
    assert_eq!(other_asks(&host), [] as [String; 0]);
}

/// A tie holds the give back: `home` ties between `drv-a` and `drv-b`,
/// `work` says `cloud_id = "drv-c"`, and two keeping passes ask the stub
/// flume host nothing, the tie's line said once.
#[test]
fn a_tie_holds_the_give_back() {
    let home = Home::new(
        "fetch_interval = \"1s\"\n\
         [accounts.own.drives.home]\n\
         repositories = [\"agentplot/flume\", \"example/crew\"]\n\
         [accounts.own.drives.work]\n\
         repositories = [\"example/openmob\"]\n\
         cloud_id = \"drv-c\"\n",
    );
    attach_registered(
        &home.accounts(),
        "acct-1",
        &[("drv-a", None), ("drv-b", None)],
        &[
            ("drv-a", &["agentplot/flume"]),
            ("drv-b", &["example/crew"]),
        ],
    );
    let (runtime, edge) = paused();
    let (runner, host, recording) = recorded(&home, edge);
    let looping = Looping::start(runner, runtime);
    recorded_passes(&looping, &recording, 2);
    let lines = looping.stop();

    assert_eq!(host.asks(), [] as [String; 0], "{lines:#?}");
    let tie = "boomdrive: the cloud drives drv-a, drv-b register as many of the drive home's \
               repositories, so it takes none and flume host is given nothing: name one as its \
               cloud_id";
    assert_eq!(
        lines.iter().filter(|line| *line == tie).count(),
        1,
        "{lines:#?}"
    );
}

/// A runner that carries no part: no drive names a cloud drive, and the
/// runner's keeping pass asks flume host nothing.
#[test]
fn a_runner_that_carries_no_part() {
    let home = Home::new(TWO_DRIVES);
    let (_runtime, edge) = paused();
    let (mut runner, host) = home.runner_and_host(edge);
    let lines = once(&mut runner);
    assert_eq!(host.asks(), [] as [String; 0], "{lines:#?}");
}

/// A runner that carries no part gives a linked drive's repositories: the
/// loop's keeping passes each give `drv-a`'s repositories, and ask no
/// subscription and no status.
#[test]
fn a_runner_that_carries_no_part_gives_a_linked_drives_repositories() {
    let home = Home::new(HOME_DRV_A);
    let (runtime, edge) = paused();
    let (runner, host) = home.runner_and_host(edge);
    let looping = Looping::start(runner, runtime);
    keeping_passes(&looping, &host, 2);
    looping.stop();
    assert_eq!(host.given(), vec![json!({"drv-a": ["agentplot/flume"]}); 2]);
    assert_eq!(other_asks(&host), [] as [String; 0]);
}

/// Given at each keeping pass: three keeping passes with no change to the
/// configuration each give `drv-a`'s repositories.
#[test]
fn given_at_each_keeping_pass() {
    let home = Home::new(HOME_DRV_A);
    let (runtime, edge) = paused();
    let (runner, host) = home.runner_and_host(edge);
    let looping = Looping::start(runner, runtime);
    keeping_passes(&looping, &host, 3);
    let lines = looping.stop();
    assert_eq!(
        host.given(),
        vec![json!({"drv-a": ["agentplot/flume"]}); 3],
        "{lines:#?}"
    );
}

/// A repository the configuration no longer gives: the local layer that
/// named `agentplot/sluice` removed, the next pass gives `drv-a` with
/// `agentplot/flume` alone.
#[test]
fn a_repository_the_configuration_no_longer_gives() {
    let home = Home::new(HOME_DRV_A);
    home.local("[accounts.own.drives.home]\nrepositories = [\"agentplot/sluice\"]\n");
    let (runtime, edge) = paused();
    let (runner, host) = home.runner_and_host(edge);
    let looping = Looping::start(runner, runtime);
    keeping_passes(&looping, &host, 1);
    fs::remove_file(home.config_file().with_file_name("config.local.toml"))
        .expect("the local layer removed");
    looping.advance(SECOND);
    assert!(patiently(|| host.given().len() >= 2), "the second pass");
    looping.stop();
    assert_eq!(
        host.given(),
        [
            json!({"drv-a": ["agentplot/flume", "agentplot/sluice"]}),
            json!({"drv-a": ["agentplot/flume"]}),
        ]
    );
}

/// `boomdrive run --once` gives them once: one ask of `drv-a`'s
/// repositories, and no other ask of flume host.
#[test]
fn boomdrive_run_once_gives_them_once() {
    let home = Home::new(HOME_DRV_A);
    let (_runtime, edge) = paused();
    let (mut runner, host) = home.runner_and_host(edge);
    once(&mut runner);
    assert_eq!(host.given(), [json!({"drv-a": ["agentplot/flume"]})]);
    assert_eq!(other_asks(&host), [] as [String; 0]);
}

/// Nothing of flume's is written: a keeping pass gives flume host
/// `drv-a`'s repositories, and flume's configuration folder and state
/// folder are byte for byte as they were.
#[test]
fn nothing_of_flumes_is_written() {
    let home = Home::new(HOME_DRV_A);
    home.attach("acct-1", &[("drv-a", "Home")]);
    let state = home.dir.path().join(".local/state/flume");
    fs::create_dir_all(&state).expect("flume's state folder");
    fs::write(state.join("repositories.json"), r#"{"drives":{}}"#).expect("a file of flume's");
    let configuration = listing(&home.dir.path().join(".config/flume"));
    let states = listing(&state);
    let (_runtime, edge) = paused();
    let (mut runner, host) = home.runner_and_host(edge);
    once(&mut runner);

    assert_eq!(host.given(), [json!({"drv-a": ["agentplot/flume"]})]);
    assert_eq!(
        listing(&home.dir.path().join(".config/flume")),
        configuration
    );
    assert_eq!(listing(&state), states);
}

/// A registered repository is not given: the drive `home` says
/// `cloud_id = "drv-a"` and keeps `example/crew`, and `host.toml`
/// registers `example/crew` and `agentplot/flume` to `drv-a`; the stub
/// flume host is given `drv-a` with `example/crew` alone, and the runner
/// keeps both.
#[test]
fn a_registered_repository_is_not_given() {
    let home = Home::new(
        "[accounts.own.drives.home]\n\
         repositories = [\"example/crew\"]\n\
         cloud_id = \"drv-a\"\n",
    );
    attach_registered(
        &home.accounts(),
        "acct-1",
        &[("drv-a", Some("Home"))],
        &[("drv-a", &["agentplot/flume", "example/crew"])],
    );
    let recording = Recording::default();
    let (_runtime, edge) = paused();
    let host = StubHost::new(home.dir.path());
    let mut runner = home.runner_keeping(edge, Box::new(recording.clone()));
    runner.flume_socket(host.socket.clone());
    once(&mut runner);

    assert_eq!(host.given(), [json!({"drv-a": ["example/crew"]})]);
    assert_eq!(
        recording.passes(),
        [vec![(
            "home".to_string(),
            vec!["example/crew".to_string(), "agentplot/flume".to_string()]
        )]]
    );
}

/// A drive of the attachments' own is not given: the configuration's drive
/// names no `cloud_id` and takes none, and `host.toml` names `drv-b` as
/// `Fubar` and registers `example/openmob` to it; the runner keeps
/// `example/openmob` in the drive `fubar`, and asks flume host nothing.
#[test]
fn a_drive_of_the_attachments_own_is_not_given() {
    let home = Home::new(
        "[accounts.own.drives.home]\n\
         repositories = [\"example/crew\"]\n",
    );
    attach_registered(
        &home.accounts(),
        "acct-1",
        &[("drv-b", Some("Fubar"))],
        &[("drv-b", &["example/openmob"])],
    );
    let recording = Recording::default();
    let (_runtime, edge) = paused();
    let host = StubHost::new(home.dir.path());
    let mut runner = home.runner_keeping(edge, Box::new(recording.clone()));
    runner.flume_socket(host.socket.clone());
    let lines = once(&mut runner);

    assert_eq!(host.asks(), [] as [String; 0], "{lines:#?}");
    assert_eq!(
        recording.passes(),
        [vec![
            ("home".to_string(), vec!["example/crew".to_string()]),
            ("fubar".to_string(), vec!["example/openmob".to_string()]),
        ]]
    );
}
