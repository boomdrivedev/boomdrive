//! The drives in the cloud that the runner's drives name, by their
//! `cloud_id` or by a link the runner makes, read at each keeping pass:
//! the runner runs in the test's process over a scratch home, its keeper
//! keeping nothing, and reads the host's attachments in a scratch accounts
//! folder (the change
//! the-runner-links-drives-and-gives-flume-their-repositories, design
//! Decision 2; the work-into-flume spec's "A drive linked by its name" and
//! "Nothing of the configuration or of flume's is written").

mod fakes;

use boomdrive::clone::Found;
use boomdrive::config::{Address, Config};
use boomdrive::git::Git;
use boomdrive::locks::Locks;
use boomdrive::pass::{self, Between, Keeper};
use boomdrive::run::{Edge, Runner};
use fakes::attach_named;
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::Mutex;
use tempfile::TempDir;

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
        let root = self.dir.path().to_path_buf();
        let var = move |name: &str| (name == "HOME").then(|| OsString::from(&root));
        let mut runner = Runner::start_with(None, var, Git::default(), edge, |_, _, _, _| {
            Box::new(Quiet)
        })
        .expect("the runner starts");
        runner.attachments(self.accounts());
        runner
    }
}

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

/// The line said when the drive `drive` is linked to `id`, named `name`.
fn linked(drive: &str, id: &str, name: &str) -> String {
    format!(
        "boomdrive: the drive {drive} is linked to the cloud drive {id}, which host.toml names \
         {name}"
    )
}

/// The work-into-flume spec's "A drive linked by its name": `run --once`'s
/// keeping pass links both drives, with no launch, keeps both links in
/// `<data>/drive-links.json`, and says one line of each.
#[test]
fn a_drive_linked_at_the_keeping_pass() {
    let home = Home::new(TWO_DRIVES);
    home.attach(
        "acct-1",
        &[("drv-a", "BoomDrive"), ("drv-b", "Afterthought")],
    );
    let (_runtime, edge) = paused();
    let mut runner = home.runner(edge);
    let lines = once(&mut runner);

    let kept: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(home.data().join("drive-links.json")).expect("the links file"),
    )
    .expect("JSON");
    assert_eq!(
        kept,
        serde_json::json!({"links": {"afterthought": "drv-b", "boomdrive": "drv-a"}})
    );
    for line in [
        linked("boomdrive", "drv-a", "BoomDrive"),
        linked("afterthought", "drv-b", "Afterthought"),
    ] {
        assert_eq!(
            lines.iter().filter(|said| **said == line).count(),
            1,
            "{lines:#?}"
        );
    }
}

/// The work-into-flume spec's "Nothing of the configuration or of flume's
/// is written": the configuration's files and flume's accounts folder are
/// byte for byte as they were.
#[test]
fn nothing_of_the_configuration_or_of_flumes_is_written_for_a_link() {
    let home = Home::new(TWO_DRIVES);
    fs::write(
        home.config_file().with_file_name("config.local.toml"),
        "[accounts.own.drives.boomdrive]\nrepositories = [\"boomdrivedev/sluice\"]\n",
    )
    .expect("the local layer");
    home.attach(
        "acct-1",
        &[("drv-a", "BoomDrive"), ("drv-b", "Afterthought")],
    );
    let configuration = listing(&home.dir.path().join(".config/boomdrive"));
    let flumes = listing(&home.dir.path().join(".config/flume"));
    let (_runtime, edge) = paused();
    let mut runner = home.runner(edge);
    once(&mut runner);

    assert!(home.data().join("drive-links.json").exists());
    assert_eq!(
        listing(&home.dir.path().join(".config/boomdrive")),
        configuration
    );
    assert_eq!(listing(&home.dir.path().join(".config/flume")), flumes);
}
