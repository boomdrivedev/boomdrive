//! The git and recfix processes that one pass of a crew part starts, its
//! pull and its report, with 0, 1 and 2 other runners' branches in the
//! state repository: the timer's pass makes one fetch and reads each
//! branch's tip, and a pass that a change of Flume's status makes starts
//! none, but to push a changed report
//! (a-host-fetches-only-for-an-act-even-under-load;
//! sluice-host-alone-fetches-and-only-when-an-act-asks).

mod common;

use boomdrive_control::{
    Answer, At, Carried, Cause, ControlPlane, Hello, Id, Launched, Outcome, Report,
};
use boomdrive_crew::read::LEASE;
use boomdrive_crew::{write, Crew};
use common::calls::{count, Calls};
use common::{file, hello, ids, launch, plan, State, REQUESTS};
use std::collections::BTreeMap;
use std::process::Command;

const CREW: &str = "example/crew";

/// The other runners' hosts, of which each case takes the first few.
const OTHERS: [&str; 2] = ["host-b", "host-c"];

/// A state repository whose `home/main` holds launch 12 for host-a, with
/// the runner's branch of each of `others`.
fn state_with(others: &[&str]) -> State {
    let state = State::new();
    let requests = [launch(12, Some("host-a"), "unit/a", CREW, "a", &[])];
    state.main(&[
        ("requests.rec", &file(REQUESTS, &requests)),
        ("plan.rec", &plan(&["a"], &[])),
    ]);
    for host in others {
        state.commit(
            &format!("home/runner/{host}"),
            &[
                (
                    "runner.rec",
                    &write::runner_text(host, "boomdrive 0.0.0", "2026-11-01T09:00:00Z"),
                ),
                ("answers.rec", &write::answers_text(&BTreeMap::new())),
            ],
        );
    }
    state
}

/// A report answering launch 12 launched, its place's status `status`.
fn report(status: &str) -> Report {
    let at = At::parse("2026-11-01T10:00:00Z").expect("a time");
    let launched = Launched {
        lease: LEASE,
        repository: None,
        answer: Answer {
            outcome: Outcome::Launched,
            place_dir: Some("/places/change--a".to_string()),
            words: None,
            at,
        },
        status: Some(Carried {
            text: status.to_string(),
            at,
            listed: true,
        }),
        entry: None,
        entry_refused: None,
    };
    Report {
        launches: BTreeMap::from([(Id::new("home/12"), launched)]),
        ..Report::default()
    }
}

fn kept() -> Hello {
    hello(&[CREW], "4")
}

/// One pass of `crew` that `cause` made due, its pull and its report: the
/// ids of its wants.
fn pass(crew: &mut Crew, report: &Report, cause: Cause) -> Vec<String> {
    let pulled = crew.pull(&kept(), report, cause).expect("a pull");
    crew.report(report).expect("a report");
    ids(&pulled)
}

#[test]
fn the_helper_counts_each_call() {
    let calls = Calls::counted();
    for program in ["git", "recfix"] {
        let ran = Command::new(program).arg("--version").output();
        assert!(ran.expect("it runs").status.success(), "{program}");
    }
    assert_eq!(calls.read(), ["git --version", "recfix"]);
    assert_eq!(calls.read(), [] as [String; 0], "read once");
}

/// A pass of the timer that changes nothing makes one fetch, lists the
/// runners' branches from the copy and reads each branch's tip, and none
/// of their files.
#[test]
fn the_timers_pass_makes_one_fetch() {
    let calls = Calls::counted();
    for others in 0..=OTHERS.len() {
        let state = state_with(&OTHERS[..others]);
        let (mut crew, _) = state.crew("host-a");
        let first = pass(&mut crew, &report("code"), Cause::Other);
        calls.read();

        let second = pass(&mut crew, &report("code"), Cause::Other);

        let made = calls.read();
        assert_eq!(second, first);
        assert_eq!(count(&made, "git fetch"), 1, "{others}: {made:?}");
        assert_eq!(count(&made, "git ls-remote"), 0, "{others}: {made:?}");
        assert_eq!(made.len(), 4 + others, "{others}: {made:?}");
    }
}

/// A pass that a change made, its report the one before's, starts no
/// process, and gives what the pass before gave.
#[test]
fn a_woken_pass_that_changes_nothing_starts_no_process() {
    let calls = Calls::counted();
    for others in 0..=OTHERS.len() {
        let state = state_with(&OTHERS[..others]);
        let (mut crew, _) = state.crew("host-a");
        let first = pass(&mut crew, &report("code"), Cause::Other);
        assert_eq!(first, ["home/12"]);
        calls.read();

        let woken = pass(&mut crew, &report("code"), Cause::Change);

        assert_eq!(calls.read(), [] as [String; 0], "{others}");
        assert_eq!(woken, first);
    }
}

/// A pass that a change made, one place's status changed, starts the ten
/// processes of one write and its push, and fetches nothing.
#[test]
fn a_woken_pass_that_changes_a_status_starts_ten() {
    let calls = Calls::counted();
    for others in 0..=OTHERS.len() {
        let state = state_with(&OTHERS[..others]);
        let (mut crew, _) = state.crew("host-a");
        pass(&mut crew, &report("code"), Cause::Other);
        calls.read();

        pass(&mut crew, &report("verify"), Cause::Change);

        let made = calls.read();
        assert_eq!(count(&made, "git push"), 1, "{others}: {made:?}");
        assert_eq!(count(&made, "git fetch"), 0, "{others}: {made:?}");
        assert_eq!(made.len(), 10, "{others}: {made:?}");
        let places = state.file("home/runner/host-a", "places.rec");
        let places = places.expect("places.rec");
        assert!(places.contains("Status: verify"), "{places}");
    }
}

/// While the state repository can't be reached, each woken pass tries its
/// one push, and the pull of the next starts no process to read the
/// runner's own branch, which the failed push left as the copy holds it.
#[test]
fn a_woken_pull_after_a_failed_push_starts_no_process() {
    let calls = Calls::counted();
    let state = state_with(&OTHERS[..1]);
    let (mut crew, _) = state.crew("host-a");
    let first = pass(&mut crew, &report("code"), Cause::Other);
    let (bare, away) = (state.bare(), state.root.join("away.git"));
    std::fs::rename(&bare, &away).expect("the state repository out of reach");
    for _ in 0..2 {
        calls.read();
        let pulled = crew.pull(&kept(), &report("verify"), Cause::Change);
        assert_eq!(calls.read(), [] as [String; 0], "the pull");
        assert_eq!(ids(&pulled.expect("a pull")), first);
        crew.report(&report("verify")).expect_err("a report unsent");
        let made = calls.read();
        assert_eq!(count(&made, "git push"), 1, "{made:?}");
    }
    std::fs::rename(&away, &bare).expect("the state repository in reach");

    pass(&mut crew, &report("verify"), Cause::Change);

    let made = calls.read();
    assert_eq!(count(&made, "git push"), 1, "{made:?}");
    assert_eq!(made.len(), 10, "{made:?}");
    let places = state.file("home/runner/host-a", "places.rec");
    let places = places.expect("places.rec");
    assert!(places.contains("Status: verify"), "{places}");
}

/// Where the timer's pass can't read the runner's own branch from the
/// copy, a woken pull holds it unread in the same words, which are said
/// once, and starts no process.
#[test]
fn a_woken_pull_whose_own_branch_cant_be_read_starts_no_process() {
    let calls = Calls::counted();
    let state = state_with(&[]);
    let (mut crew, _) = state.crew("host-a");
    pass(&mut crew, &report("code"), Cause::Other);
    let cache = state
        .root
        .join("data-host-a/control/crew/example/home-state/home.git");
    let found = Command::new("git")
        .arg("--git-dir")
        .arg(&cache)
        .args(["rev-parse", "refs/weir/home/runner/host-a^{tree}"])
        .output()
        .expect("git runs");
    let tree = String::from_utf8(found.stdout).expect("a tree");
    let (folder, name) = tree.trim().split_at(2);
    std::fs::remove_file(cache.join("objects").join(folder).join(name)).expect("the tree gone");
    let (mut again, said) = state.crew("host-a");
    let unread = || -> Vec<String> {
        let lines = std::mem::take(&mut *said.0.lock().unwrap());
        let own = |line: &String| line.contains("home/runner/host-a at ");
        lines.into_iter().filter(own).collect()
    };
    again
        .pull(&kept(), &report("code"), Cause::Other)
        .expect("a pull");
    let words = unread();
    assert_eq!(words.len(), 1, "{words:?}");
    calls.read();

    again
        .pull(&kept(), &report("code"), Cause::Change)
        .expect("a pull");

    assert_eq!(calls.read(), [] as [String; 0]);
    // A pull that did not hold the words would let the next say them again.
    again
        .pull(&kept(), &report("code"), Cause::Other)
        .expect("a pull");
    assert_eq!(unread(), [] as [String; 0], "said once");
}
