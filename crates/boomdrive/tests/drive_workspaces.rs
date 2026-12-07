//! A drive's workspace goes with its drive
//! (flume-host-keeps-one-vs-code-workspace-for-each-drive-where-asked):
//! each kept repository's clone records the drive the configuration names
//! it under, and once a drive has left the configuration and no clone the
//! runner holds records it, the pass removes the drive's workspace at the
//! repository root, and no other.
//! These are the cases whose clones record their drives in git; which
//! workspace a pass takes of the clones it found is proven by units in
//! `src/pass.rs` (logic-is-tested-as-units-and-few-tests-run-the-binary).

mod common;

use boomdrive::pass::Outcome;
use common::{drives, keeping, Scratch};
use std::fs;
use std::path::PathBuf;

/// The drive the clone of `address` records, `boomdrive.drive` in its
/// bare repository's own configuration.
fn recorded_drive(scratch: &Scratch, address: &str) -> String {
    scratch.git(
        &scratch.clone_of(address),
        &["config", "--local", "--get", "boomdrive.drive"],
    )
}

/// The clone records the drive its repository is named under, and the
/// one it is named under next where that changes.
#[test]
fn the_clone_records_its_drive() {
    let scratch = Scratch::new();
    scratch.origin("agentplot/flume");

    let (outcome, _) = scratch.pass(&keeping(&["agentplot/flume"]));

    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(recorded_drive(&scratch, "agentplot/flume"), "home");

    let (outcome, lines) = scratch.pass(&drives(&[("work", &["agentplot/flume"])]));

    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(lines, [] as [String; 0], "a record is said nowhere");
    assert_eq!(recorded_drive(&scratch, "agentplot/flume"), "work");
}

/// A configuration keeping each of `kept`'s drives with its addresses,
/// that asks for the workspaces.
fn asking_for(kept: &[(&str, &[&str])]) -> String {
    format!("code_workspaces = true\n{}", drives(kept))
}

/// `drive`'s workspace at the default repository root.
fn workspace(scratch: &Scratch, drive: &str) -> PathBuf {
    scratch.home.join(format!("Code/{drive}.code-workspace"))
}

/// The line a pass says when it removes the workspace of the departed
/// drive `drive`.
fn taken(scratch: &Scratch, drive: &str) -> String {
    format!(
        "boomdrive: workspace removed at {}: its drive {drive} has left the configuration",
        workspace(scratch, drive).display()
    )
}

const REMOVED: &str = "agentplot/flume: removed: clone and view";

/// Keeps `agentplot/flume` in the drive `home` for one pass that asks for
/// the workspaces, and gives its view.
fn kept_in_home(scratch: &Scratch) -> PathBuf {
    scratch.origin("agentplot/flume");
    let (outcome, _) = scratch.pass(&asking_for(&[("home", &["agentplot/flume"])]));
    assert_eq!(outcome, Outcome::Kept);
    assert!(workspace(scratch, "home").is_file(), "no workspace written");
    scratch.home.join("Code/agentplot/flume")
}

/// The drive's last view: the pass that removes it removes the drive's
/// workspace too, and the next pass says nothing.
#[test]
fn the_drives_last_view() {
    let scratch = Scratch::new();
    let view = kept_in_home(&scratch);

    let (outcome, lines) = scratch.pass(&asking_for(&[]));

    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(lines, [REMOVED.to_string(), taken(&scratch, "home")]);
    assert!(!view.exists(), "the view is left");
    assert!(
        !scratch.container("agentplot/flume").exists(),
        "the clone is left"
    );
    assert!(
        !workspace(&scratch, "home").exists(),
        "the workspace is left"
    );

    let (outcome, lines) = scratch.pass(&asking_for(&[]));
    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(lines, [] as [String; 0]);
}

/// A view still holding work: the workspace waits for the pass that
/// removes the drive's last view.
#[test]
fn a_view_still_holding_work() {
    let scratch = Scratch::new();
    let view = kept_in_home(&scratch);
    let file = workspace(&scratch, "home");
    let before = fs::read(&file).expect("the workspace");
    fs::write(view.join("README"), "mine\n").expect("a change in the view");

    let (outcome, lines) = scratch.pass(&asking_for(&[]));

    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(
        lines,
        ["agentplot/flume: left: held by the view's changes in 1 file"]
    );
    assert_eq!(fs::read(&file).expect("the workspace"), before);

    scratch.git(&view, &["checkout", "--", "README"]);
    let (outcome, lines) = scratch.pass(&asking_for(&[]));

    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(lines, [REMOVED.to_string(), taken(&scratch, "home")]);
    assert!(!file.exists(), "the workspace is left");
}

/// A departed drive's workspace not asked for: where the configuration
/// no longer asks for workspaces, the departed drive's workspace is left
/// as it was, while its clone and view are removed.
#[test]
fn a_departed_drives_workspace_not_asked_for() {
    let scratch = Scratch::new();
    let view = kept_in_home(&scratch);
    let file = workspace(&scratch, "home");
    let before = fs::read(&file).expect("the workspace");

    let (outcome, lines) = scratch.pass(&drives(&[]));

    assert_eq!(outcome, Outcome::Kept);
    assert_eq!(lines, [REMOVED]);
    assert!(!view.exists(), "the view is left");
    assert!(
        !scratch.container("agentplot/flume").exists(),
        "the clone is left"
    );
    assert_eq!(fs::read(&file).expect("the workspace"), before);
}
