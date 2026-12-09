//! The runner's status, `<data>/status.json`: each kept repository's view
//! the runner leaves away from origin's default branch, as of its last
//! pass, set or removed each time it keeps the repository, and written
//! whole only where it differs
//! (the-runner-names-each-view-it-leaves-and-boomdrive-status-lists-them),
//! and each folder it leaves at a kept repository's container
//! (the-runner-reports-each-repository-it-leaves-and-why). Each test is a
//! pass in the test's process over the scratch host, but for the two that
//! run `boomdrive status` itself: while `boomdrive run` runs, and with no
//! home.

mod common;

use boomdrive::pass::Outcome;
use common::{keeping, Origin, Scratch};
use std::fs;
use std::io::{BufRead, BufReader};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
use std::time::{Duration, SystemTime};

/// The runner's status file.
fn file(scratch: &Scratch) -> PathBuf {
    scratch.data().join("status.json")
}

/// What the runner's status file holds.
fn status(scratch: &Scratch) -> String {
    fs::read_to_string(file(scratch)).expect("the runner's status")
}

/// `address`'s view under the default repository root.
fn view(scratch: &Scratch, address: &str) -> PathBuf {
    scratch.home.join("Code").join(address)
}

/// The status naming each of `left`, in order, as the runner writes it.
fn holding(left: &[String]) -> String {
    format!("{{\"left\":[{}]}}\n", left.join(","))
}

/// The entry of `address`'s view at `view`, left at `at`, `behind`
/// commits behind `origin/main`.
fn entry(address: &str, view: &Path, at: &str, behind: u64) -> String {
    format!(
        "{{\"address\":\"{address}\",\"view\":\"{}\",\"at\":\"{at}\",\"behind\":{behind},\
         \"default\":\"main\"}}",
        view.display()
    )
}

/// The one line a pass says of `address`'s view at `view`, left at
/// `commit`, one commit behind `origin/main`.
fn left_line(address: &str, view: &Path, commit: &str) -> String {
    format!(
        "{address}: view left at {}, at {}, 1 commit behind origin/main",
        view.display(),
        &commit[..7]
    )
}

/// The scratch host keeping `agentplot/flume` and `agentplot/sluice`,
/// each kept once, and flume's view then moved by the user from origin's
/// tip to the commit before it, `c1`: flume's origin and `c1`.
fn flume_moved(scratch: &Scratch) -> (Origin<'_>, String) {
    let flume = scratch.origin("agentplot/flume");
    let c1 = flume.tip("main");
    flume.commit("main", "README", "two\n");
    scratch.origin("agentplot/sluice");
    scratch.pass(&both());
    scratch.git(
        &view(scratch, "agentplot/flume"),
        &["switch", "--quiet", "--detach", "HEAD~1"],
    );
    (flume, c1)
}

/// A configuration keeping `agentplot/flume` and `agentplot/sluice`.
fn both() -> String {
    keeping(&["agentplot/flume", "agentplot/sluice"])
}

/// The data directory's mode, set for a test and set back to 0755 when
/// dropped, so the scratch host can be removed.
struct Mode(PathBuf);

impl Mode {
    fn set(folder: &Path, mode: u32) -> Mode {
        fs::set_permissions(folder, fs::Permissions::from_mode(mode)).expect("the folder's mode");
        Mode(folder.to_path_buf())
    }
}

impl Drop for Mode {
    fn drop(&mut self) {
        let _ = fs::set_permissions(&self.0, fs::Permissions::from_mode(0o755));
    }
}

/// One view left of two: flume's view, left at `c1` one commit behind, is
/// the status's one entry, and sluice's, where the runner put it, is none.
#[test]
fn one_view_left_of_two() {
    let scratch = Scratch::new();
    let (_, c1) = flume_moved(&scratch);

    let (outcome, _) = scratch.pass(&both());

    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(
        status(&scratch),
        holding(&[entry(
            "agentplot/flume",
            &view(&scratch, "agentplot/flume"),
            &c1,
            1
        )])
    );
}

/// How far behind it is now: a later pass that fetched one more commit of
/// origin's says nothing of the view, and the status names it at the same
/// commit two behind.
#[test]
fn how_far_behind_it_is_now() {
    let scratch = Scratch::new();
    let (origin, c1) = flume_moved(&scratch);
    let flume = view(&scratch, "agentplot/flume");
    let (_, lines) = scratch.pass(&both());
    assert_eq!(lines, [left_line("agentplot/flume", &flume, &c1)]);
    origin.commit("main", "README", "three\n");

    let (outcome, lines) = scratch.pass(&both());

    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(lines, Vec::<String>::new());
    assert_eq!(
        status(&scratch),
        holding(&[entry("agentplot/flume", &flume, &c1, 2)])
    );
}

/// No view left: every view where the runner last put it, at origin's
/// tip, leaves the status naming none.
#[test]
fn no_view_left() {
    let scratch = Scratch::new();
    scratch.origin("agentplot/flume");
    scratch.origin("agentplot/sluice");
    scratch.pass(&both());

    let (outcome, lines) = scratch.pass(&both());

    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(lines, Vec::<String>::new());
    assert_eq!(status(&scratch), holding(&[]));
}

/// A view moved again: flume's view, named left, then moved by the user
/// back where the runner last put it, has no entry after the next pass.
#[test]
fn a_view_moved_again() {
    let scratch = Scratch::new();
    flume_moved(&scratch);
    let flume = view(&scratch, "agentplot/flume");
    scratch.pass(&both());
    assert_ne!(status(&scratch), holding(&[]));
    let put = scratch.git(
        &scratch.clone_of("agentplot/flume"),
        &["rev-parse", "refs/boomdrive/view"],
    );
    scratch.git(&flume, &["switch", "--quiet", "--detach", &put]);

    let (outcome, lines) = scratch.pass(&both());

    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(lines, Vec::<String>::new());
    assert_eq!(status(&scratch), holding(&[]));
}

/// A fetch that fails: flume's entry stays as it was when the next pass
/// cannot fetch it.
#[test]
fn a_fetch_that_fails() {
    let scratch = Scratch::new();
    flume_moved(&scratch);
    scratch.pass(&both());
    let before = status(&scratch);
    let origin = scratch.forge.join("agentplot/flume.git");
    fs::rename(&origin, scratch.root.join("gone.git")).expect("the origin taken away");

    let (outcome, lines) = scratch.pass(&both());

    assert_eq!(outcome, Outcome::Failed);
    assert_eq!(lines.len(), 1, "{lines:#?}");
    assert!(
        lines[0].starts_with("agentplot/flume: not fetched: "),
        "{lines:#?}"
    );
    assert_eq!(status(&scratch), before);
}

/// A quiet pass leaves the status: a pass that finds every view as the
/// status names it leaves the file byte for byte as it was, unwritten.
#[test]
fn a_quiet_pass_leaves_the_status() {
    let scratch = Scratch::new();
    flume_moved(&scratch);
    scratch.pass(&both());
    let before = status(&scratch);
    let long_ago = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000_000);
    fs::File::options()
        .write(true)
        .open(file(&scratch))
        .expect("the runner's status")
        .set_modified(long_ago)
        .expect("its modified time");

    let (outcome, lines) = scratch.pass(&both());

    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(lines, Vec::<String>::new());
    assert_eq!(status(&scratch), before);
    assert_eq!(
        fs::metadata(file(&scratch))
            .expect("the runner's status")
            .modified()
            .expect("its modified time"),
        long_ago,
        "the status was written"
    );
}

/// A status the runner cannot read: a status holding `{` is named not
/// read, flume's left view is named, and the status is written whole
/// naming it.
#[test]
fn a_status_the_runner_cannot_read() {
    let scratch = Scratch::new();
    let (_, c1) = flume_moved(&scratch);
    let flume = view(&scratch, "agentplot/flume");
    fs::write(file(&scratch), "{").expect("a status the runner cannot read");

    let (outcome, lines) = scratch.pass(&both());

    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(lines.len(), 2, "{lines:#?}");
    let not_read = format!(
        "boomdrive: status not read at {}: ",
        file(&scratch).display()
    );
    assert!(lines[0].starts_with(&not_read), "{lines:#?}");
    assert_eq!(lines[1], left_line("agentplot/flume", &flume, &c1));
    assert_eq!(
        status(&scratch),
        holding(&[entry("agentplot/flume", &flume, &c1, 1)])
    );
}

/// A status that cannot be written: with no file to be made in the data
/// directory, the pass that comes to leave flume's view names the status
/// not written and fails.
#[test]
fn a_status_that_cannot_be_written() {
    let scratch = Scratch::new();
    let (_, c1) = flume_moved(&scratch);
    let flume = view(&scratch, "agentplot/flume");
    let before = status(&scratch);
    let mode = Mode::set(&scratch.data(), 0o555);

    let (outcome, lines) = scratch.pass(&both());

    drop(mode);
    assert_eq!(outcome, Outcome::Failed);
    assert_eq!(lines.len(), 2, "{lines:#?}");
    assert_eq!(lines[0], left_line("agentplot/flume", &flume, &c1));
    let not_written = format!(
        "boomdrive: status not written at {}: ",
        file(&scratch).display()
    );
    assert!(lines[1].starts_with(&not_written), "{lines:#?}");
    assert_eq!(status(&scratch), before);
}

/// A repository dropped: flume's entry leaves the status at the next pass
/// once it is dropped, whether its view is clean and removed or holds a
/// change and is left.
#[test]
fn a_repository_dropped() {
    for changed in [false, true] {
        let scratch = Scratch::new();
        let (_, c1) = flume_moved(&scratch);
        let flume = view(&scratch, "agentplot/flume");
        if changed {
            fs::write(flume.join("README"), "mine\n").expect("a change in the view");
        }
        scratch.pass(&both());
        assert_eq!(
            status(&scratch),
            holding(&[entry("agentplot/flume", &flume, &c1, 1)])
        );

        let (outcome, lines) = scratch.pass(&keeping(&["agentplot/sluice"]));

        assert_eq!(outcome, Outcome::Kept, "{lines:#?}");
        assert_eq!(status(&scratch), holding(&[]), "changed: {changed}");
        assert_eq!(flume.exists(), changed, "{lines:#?}");
    }
}

/// Every file under `dir`, with its bytes, sorted by path.
fn files(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut found = Vec::new();
    for entry in fs::read_dir(dir).expect("a folder") {
        let path = entry.expect("an entry").path();
        let kind = fs::symlink_metadata(&path).expect("the entry").file_type();
        if kind.is_dir() {
            found.extend(files(&path));
        } else {
            let bytes = if kind.is_file() {
                fs::read(&path).expect("the file")
            } else {
                Vec::new()
            };
            found.push((path, bytes));
        }
    }
    found.sort();
    found
}

/// `boomdrive run` running, ended and awaited where a test ends before it
/// stops, so it never outlives the test (a-leaked-child-fails-its-test).
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// While the runner runs: with `boomdrive run` running on the data
/// directory, its first pass having named flume's view left, `boomdrive
/// status` prints flume's line and exits 0, and the data directory is as
/// it was before it ran.
#[test]
fn while_the_runner_runs() {
    let scratch = Scratch::new();
    let flume = scratch.origin("agentplot/flume");
    let c1 = flume.tip("main");
    flume.commit("main", "README", "two\n");
    // A pass an hour apart, so no second pass runs while the test reads.
    let config = format!("fetch_interval = \"1h\"\n{}", keeping(&["agentplot/flume"]));
    scratch.pass(&config);
    let view = view(&scratch, "agentplot/flume");
    scratch.git(&view, &["switch", "--quiet", "--detach", "HEAD~1"]);
    scratch.configure(&config);
    let line = left_line("agentplot/flume", &view, &c1);
    let mut running = Running(
        scratch
            .boomdrive()
            .arg("run")
            .stderr(Stdio::piped())
            .spawn()
            .expect("boomdrive runs"),
    );
    let said = BufReader::new(running.0.stderr.take().expect("its standard error"));
    let mut lines = said.lines().map(|line| line.expect("a line"));
    assert!(
        lines.by_ref().any(|said| said == line),
        "the runner never named flume's view left"
    );
    // The pass writes the status once it has kept flume.
    let entry = entry("agentplot/flume", &view, &c1, 1);
    while fs::read_to_string(file(&scratch)).ok() != Some(holding(std::slice::from_ref(&entry))) {
        std::thread::sleep(Duration::from_millis(20));
    }
    let before = files(&scratch.data());

    let output = scratch
        .boomdrive()
        .arg("status")
        .output()
        .expect("boomdrive status runs");

    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), format!("{line}\n"));
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    assert!(
        files(&scratch.data()) == before,
        "boomdrive status changed the data directory"
    );

    let pid = libc::pid_t::try_from(running.0.id()).expect("a process id");
    // SAFETY: kill(2) takes plain integers and touches no memory of ours.
    assert_eq!(unsafe { libc::kill(pid, libc::SIGTERM) }, 0);
    let status = running.0.wait().expect("the runner ends");
    assert_eq!(status.code(), Some(0));
    assert_eq!(lines.collect::<Vec<_>>(), ["boomdrive: stopped"]);
}

/// No home: with `HOME` unset, `boomdrive status` exits 2 naming `HOME`,
/// and prints nothing on standard output.
#[test]
fn no_home() {
    let scratch = Scratch::new();

    let output = scratch
        .boomdrive()
        .arg("status")
        .env_remove("HOME")
        .output()
        .expect("boomdrive status runs");

    assert_eq!(output.status.code(), Some(2));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    let said = String::from_utf8_lossy(&output.stderr);
    assert!(said.contains("HOME"), "{said}");
    assert_eq!(said.lines().count(), 1, "{said}");
}

/// The status naming `agentplot/flume` as not cloned for `why`, and no
/// view, as the runner writes it.
fn not_cloned(why: &str) -> String {
    format!(
        "{{\"left\":[],\"not_cloned\":[{{\"address\":\"agentplot/flume\",\"why\":{}}}]}}\n",
        serde_json::to_string(why).expect("JSON")
    )
}

/// The words a pass's line gives for `address`'s clone not made, from the
/// pass's `lines`.
fn why_not_cloned(lines: &[String], address: &str) -> String {
    let prefix = format!("{address}: not cloned: ");
    lines
        .iter()
        .find_map(|line| line.strip_prefix(&prefix))
        .unwrap_or_else(|| panic!("no line of {address} not cloned: {lines:#?}"))
        .to_string()
}

/// A clone the forge refuses: a pass keeping `agentplot/flume`, which the
/// forge does not hold, and `agentplot/sluice` writes the status naming
/// flume as not cloned with git's words, and keeps sluice in that pass.
#[test]
fn a_clone_the_forge_refuses() {
    let scratch = Scratch::new();
    scratch.origin("agentplot/sluice");

    let (outcome, lines) = scratch.pass(&both());

    assert_eq!(outcome, Outcome::Failed);
    let why = why_not_cloned(&lines, "agentplot/flume");
    assert!(!why.is_empty(), "{lines:#?}");
    assert_eq!(status(&scratch), not_cloned(&why));
    assert!(scratch.clone_of("agentplot/sluice").exists(), "{lines:#?}");
    assert!(view(&scratch, "agentplot/sluice").exists());
}

/// Made at a later pass: once the forge holds `agentplot/flume`, the next
/// pass makes its clone, and the status holds no `not_cloned`.
#[test]
fn made_at_a_later_pass() {
    let scratch = Scratch::new();
    let config = keeping(&["agentplot/flume"]);
    let (_, lines) = scratch.pass(&config);
    assert_eq!(
        status(&scratch),
        not_cloned(&why_not_cloned(&lines, "agentplot/flume"))
    );
    scratch.origin("agentplot/flume");

    let (outcome, lines) = scratch.pass(&config);

    assert_eq!(outcome, Outcome::Kept, "{lines:#?}");
    assert_eq!(status(&scratch), holding(&[]));
}

/// No longer kept: once `agentplot/flume` leaves the configuration, the
/// next pass leaves no `not_cloned` in the status.
#[test]
fn no_longer_kept() {
    let scratch = Scratch::new();
    scratch.origin("agentplot/sluice");
    let (_, lines) = scratch.pass(&both());
    assert_eq!(
        status(&scratch),
        not_cloned(&why_not_cloned(&lines, "agentplot/flume"))
    );

    let (outcome, lines) = scratch.pass(&keeping(&["agentplot/sluice"]));

    assert_eq!(outcome, Outcome::Kept, "{lines:#?}");
    assert_eq!(status(&scratch), holding(&[]));
}

/// The status naming `address`'s folder `folder` left, its clone
/// recording `clone_of`, and no view, as the runner writes it.
fn folder_left(address: &str, folder: &Path, clone_of: Option<&str>) -> String {
    let clone_of = clone_of
        .map(|other| format!(",\"clone_of\":\"{other}\""))
        .unwrap_or_default();
    format!(
        "{{\"left\":[],\"folders_left\":[{{\"address\":\"{address}\",\"folder\":{}{clone_of}}}]}}\n",
        serde_json::to_string(&folder.display().to_string()).expect("JSON")
    )
}

/// Makes a folder the runner did not make at `address`'s container: a
/// file of someone's in it.
fn someones_folder(scratch: &Scratch, address: &str) -> PathBuf {
    let container = scratch.container(address);
    fs::create_dir_all(&container).expect("a folder of someone's");
    fs::write(container.join("notes"), "mine\n").expect("a file of someone's");
    container
}

/// A folder left: a pass keeping `agentplot/flume`, whose container holds
/// a folder the runner did not make, writes the status naming the folder
/// left, with no `clone_of`
/// (the-runner-reports-each-repository-it-leaves-and-why).
#[test]
fn a_folder_left() {
    let scratch = Scratch::new();
    scratch.origin("agentplot/flume");
    let folder = someones_folder(&scratch, "agentplot/flume");

    let (outcome, lines) = scratch.pass(&keeping(&["agentplot/flume"]));

    assert_eq!(outcome, Outcome::Kept, "{lines:#?}");
    assert_eq!(
        status(&scratch),
        folder_left("agentplot/flume", &folder, None)
    );
}

/// A clone of a repository that moved, left: a pass keeping
/// `example/app`, whose container holds a bare repository recording
/// `boomdrive.address` as `elsewhere/app`, writes the status naming the
/// folder left as a clone of `elsewhere/app`.
#[test]
fn a_clone_of_a_repository_that_moved_left() {
    let scratch = Scratch::new();
    scratch.origin("example/app");
    let folder = scratch.container("example/app");
    fs::create_dir_all(&folder).expect("the container");
    scratch.git(&folder, &["init", "--quiet", "--bare", "app.git"]);
    scratch.git(
        &folder.join("app.git"),
        &["config", "--local", "boomdrive.address", "elsewhere/app"],
    );

    let (outcome, lines) = scratch.pass(&keeping(&["example/app"]));

    assert_eq!(outcome, Outcome::Kept, "{lines:#?}");
    assert_eq!(
        status(&scratch),
        folder_left("example/app", &folder, Some("elsewhere/app"))
    );
}

/// The folder taken away: once the folder left at `agentplot/flume`'s
/// container is removed, the next pass makes its clone, and the status
/// holds no `folders_left`.
#[test]
fn the_folder_taken_away() {
    let scratch = Scratch::new();
    scratch.origin("agentplot/flume");
    let folder = someones_folder(&scratch, "agentplot/flume");
    let config = keeping(&["agentplot/flume"]);
    scratch.pass(&config);
    assert_eq!(
        status(&scratch),
        folder_left("agentplot/flume", &folder, None)
    );
    fs::remove_dir_all(&folder).expect("the folder taken away");

    let (outcome, lines) = scratch.pass(&config);

    assert_eq!(outcome, Outcome::Kept, "{lines:#?}");
    assert!(scratch.clone_of("agentplot/flume").exists(), "{lines:#?}");
    assert_eq!(status(&scratch), holding(&[]));
}

/// A folder no longer kept: once `agentplot/flume`, whose folder is left,
/// leaves the configuration, the next pass leaves no `folders_left` in
/// the status.
#[test]
fn a_folder_no_longer_kept() {
    let scratch = Scratch::new();
    scratch.origin("agentplot/flume");
    scratch.origin("agentplot/sluice");
    let folder = someones_folder(&scratch, "agentplot/flume");
    scratch.pass(&both());
    assert_eq!(
        status(&scratch),
        folder_left("agentplot/flume", &folder, None)
    );

    let (outcome, lines) = scratch.pass(&keeping(&["agentplot/sluice"]));

    assert_eq!(outcome, Outcome::Kept, "{lines:#?}");
    assert_eq!(status(&scratch), holding(&[]));
}

/// `boomdrive status`, run on the scratch host whose runner's status holds
/// `held`, with `args`.
fn status_of(scratch: &Scratch, held: &str, args: &[&str]) -> std::process::Output {
    fs::create_dir_all(scratch.data()).expect("the data directory");
    fs::write(file(scratch), held).expect("the runner's status");
    scratch
        .boomdrive()
        .arg("status")
        .args(args)
        .output()
        .expect("boomdrive status runs")
}

/// As JSON: the status naming `agentplot/flume` as not cloned with the
/// words `w`, `boomdrive status --json` prints it and exits 0.
#[test]
fn as_json() {
    let scratch = Scratch::new();
    let held = not_cloned("w");

    let output = status_of(&scratch, &held, &["--json"]);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "{\"left\":[],\"not_cloned\":[{\"address\":\"agentplot/flume\",\"why\":\"w\"}]}\n"
    );
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
}

/// A repository not cloned, printed: `boomdrive status` prints exactly
/// `example/crew: not cloned: w` and exits 0.
#[test]
fn a_repository_not_cloned_printed() {
    let scratch = Scratch::new();

    let output = status_of(
        &scratch,
        "{\"left\":[],\"not_cloned\":[{\"address\":\"example/crew\",\"why\":\"w\"}]}\n",
        &[],
    );

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "example/crew: not cloned: w\n"
    );
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
}
