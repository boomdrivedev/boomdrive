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
