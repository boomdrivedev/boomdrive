//! crew's own command after a report, `crew _reported <label>` (Boom
//! decision the-crew-control-plane-runs-crews-command-after-a-report):
//! when it runs, that it runs beside the partition's pass, its bound, and
//! what a failed run says. crew's program is a stand-in, a `sh` script in
//! the test's scratch folder, which notes each call and answers what the
//! test has put beside it; no test runs the host's own `crew`. A test
//! waits for the runs by `Crew::await_runs`, or for a fact the stand-in
//! writes, and asserts no bound on real time
//! (a-gate-test-asserts-no-real-time-bound). A run a test holds is let
//! go, or halted, before the test ends (a-leaked-child-fails-its-test).

mod common;

use boomdrive_control::{
    Acted, Answer, At, Carried, ControlPlane, Id, Launched, Lease, Outcome, Report,
};
use boomdrive_crew::reported::Program;
use boomdrive_crew::Crew;
use common::{act, file, hello, hello_of, launch, plan, pull, Said, State, REQUESTS};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::Duration;
use tempfile::TempDir;
use weir_bounded::Halt;

const CREW: &str = "example/crew";

/// The stand-in's script: each call's arguments in `call-<n>`, what it
/// read on standard input in `stdin-<n>`, and its pid in `pid-<n>`; where
/// `hold-<label>` is there, `holding-<label>` is written and the run waits
/// while `hold-<label>` stays; where `forever` is there, it starts a
/// process that never ends, its pid in `child-<n>`, and waits for it;
/// then `out` on standard output, `err` on standard error, and `exit` its
/// exit, 0 where none is put.
const SCRIPT: &str = r#"#!/bin/sh
d=$(dirname "$0")
n=1
while ! mkdir "$d/claim-$n" 2>/dev/null; do n=$((n + 1)); done
echo $$ > "$d/pid-$n"
cat > "$d/stdin-$n"
for arg in "$@"; do printf '%s\0' "$arg"; done > "$d/call-$n.part"
mv "$d/call-$n.part" "$d/call-$n"
if [ -e "$d/hold-$2" ]; then
  touch "$d/holding-$2"
  while [ -e "$d/hold-$2" ]; do sleep 0.02; done
fi
if [ -e "$d/forever" ]; then
  sleep 100000 &
  echo $! > "$d/child-$n"
  wait
fi
[ -e "$d/out" ] && cat "$d/out"
[ -e "$d/err" ] && cat "$d/err" >&2
exit "$(cat "$d/exit" 2>/dev/null || echo 0)"
"#;

/// A stand-in `crew` in a scratch folder of its own.
struct Stand {
    dir: TempDir,
}

impl Stand {
    fn new() -> Stand {
        let stand = Stand {
            dir: tempfile::Builder::new()
                .prefix("boomdrive-crew-stand-")
                .tempdir()
                .expect("a scratch folder"),
        };
        fs::write(stand.path(), SCRIPT).expect("the stand-in");
        fs::set_permissions(stand.path(), fs::Permissions::from_mode(0o755)).expect("its mode");
        stand
    }

    fn path(&self) -> PathBuf {
        self.dir.path().join("crew")
    }

    /// The stand-in as crew's program, each run to `limit`.
    fn program(&self, limit: Duration) -> Program {
        Program {
            path: self.path(),
            limit,
        }
    }

    fn at(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }

    /// Puts what the stand-in prints on standard error, and its exit.
    fn refuses(&self, err: &str, exit: i32) {
        fs::write(self.at("err"), err).unwrap();
        fs::write(self.at("exit"), exit.to_string()).unwrap();
    }

    /// The stand-in exits 0, saying nothing.
    fn runs(&self) {
        let _ = fs::remove_file(self.at("err"));
        let _ = fs::remove_file(self.at("exit"));
    }

    /// Holds each run of `label`'s until [`Stand::release`].
    fn hold(&self, label: &str) {
        fs::write(self.at(&format!("hold-{label}")), "").unwrap();
    }

    fn release(&self, label: &str) {
        let _ = fs::remove_file(self.at(&format!("hold-{label}")));
    }

    /// Waits until a run of `label`'s holds.
    fn holding(&self, label: &str) {
        while !self.at(&format!("holding-{label}")).exists() {
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// Every call's arguments, in order.
    fn calls(&self) -> Vec<Vec<String>> {
        (1..)
            .map_while(|n| fs::read_to_string(self.at(&format!("call-{n}"))).ok())
            .map(|call| call.split_terminator('\0').map(str::to_string).collect())
            .collect()
    }

    /// A file the stand-in wrote for call `n`, trimmed.
    fn of(&self, name: &str, n: usize) -> Option<String> {
        fs::read_to_string(self.at(&format!("{name}-{n}")))
            .ok()
            .map(|text| text.trim().to_string())
    }
}

/// Lets every run go where a test ends before it does, so the crew it
/// owns ends.
struct Releasing<'a>(&'a Stand);

impl Drop for Releasing<'_> {
    fn drop(&mut self) {
        for label in ["home", "work"] {
            self.0.release(label);
        }
    }
}

/// `_reported <label>`, as crew's command is called.
fn reported(label: &str) -> Vec<String> {
    vec!["_reported".to_string(), label.to_string()]
}

fn at(text: &str) -> At {
    At::parse(text).unwrap()
}

/// `home/main` (and `work/main` where `labels` names it) holding launch
/// 12 of `unit/a` for host-a and its retry 13, and the plan holding `a`.
fn mains(state: &State, labels: &[&str]) {
    for label in labels {
        state.commit(
            &format!("{label}/main"),
            &[
                (
                    "requests.rec",
                    &file(
                        REQUESTS,
                        &[
                            launch(12, Some("host-a"), "unit/a", CREW, "a", &[]),
                            act(13, "retry", Some("host-a"), "unit/a", 12, &[]),
                        ],
                    ),
                ),
                ("plan.rec", &plan(&["a"], &[])),
            ],
        );
    }
}

/// A state repository holding `home/main` as [`mains`] writes it, and
/// host-a's crew running `program`, pulled once.
fn pulled(program: Program) -> (State, Crew, Said) {
    let state = State::new();
    mains(&state, &["home"]);
    let (crew, said) = state.crew("host-a");
    let mut crew = crew.running(program);
    pull(&mut crew, &hello(&[CREW], "4"));
    (state, crew, said)
}

/// `report` with launch 12 of `label` launched at `/places/change--a`, its
/// place's status `status`.
fn launched(mut report: Report, label: &str, status: &str) -> Report {
    report.launches.insert(
        Id::new(format!("{label}/12")),
        Launched {
            lease: Lease {
                number: 1,
                expires: None,
            },
            repository: None,
            answer: Answer {
                outcome: Outcome::Launched,
                place_dir: Some("/places/change--a".to_string()),
                words: None,
                at: at("2026-12-03T10:00:00Z"),
            },
            status: Some(Carried {
                text: status.to_string(),
                at: at("2026-12-03T10:01:00Z"),
                listed: true,
            }),
            entry: None,
            entry_refused: None,
        },
    );
    report
}

/// A report of `home`'s launch 12 with its place's status `status`.
fn home(status: &str) -> Report {
    launched(Report::default(), "home", status)
}

/// Each line said that holds every one of `words`.
fn lines_holding(said: &Said, words: &[&str]) -> Vec<String> {
    said.lines()
        .into_iter()
        .filter(|line| words.iter().all(|word| line.contains(word)))
        .collect()
}

/// Whether the process `pid` is still there.
fn there(pid: &str) -> bool {
    let pid: libc::pid_t = pid.parse().expect("a pid");
    // SAFETY: kill(2) with signal 0 takes plain integers and sends nothing.
    unsafe { libc::kill(pid, 0) == 0 }
}

/// Waits until the process `pid` is gone.
fn gone(pid: &str) {
    while there(pid) {
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// "A place's status is reported": the commit names `places 12`, and
/// `crew _reported home` runs once, its standard input closed.
#[test]
fn a_places_status_is_reported() {
    let stand = Stand::new();
    let (state, mut crew, _) = pulled(stand.program(Duration::from_secs(60)));
    crew.report(&home(r#"{"status":"code"}"#))
        .expect("a report");
    crew.await_runs();
    let subject = common::git(
        &state.bare(),
        &["log", "-1", "--format=%s", "home/runner/host-a"],
        None,
    );
    assert!(subject.contains("places 12"), "{subject}");
    assert_eq!(stand.calls(), [reported("home")]);
    assert_eq!(stand.of("stdin", 1).as_deref(), Some(""));
}

/// "A report that changes no place": after a run that succeeded, a report
/// that answers retry 13 alone commits `answers 13`, and runs nothing.
#[test]
fn a_report_that_changes_no_place() {
    let stand = Stand::new();
    let (state, mut crew, _) = pulled(stand.program(Duration::from_secs(60)));
    let first = home(r#"{"status":"code"}"#);
    crew.report(&first).expect("a report");
    crew.await_runs();
    let mut answered = first.clone();
    answered.acts.insert(
        Id::new("home/13"),
        Acted {
            launch: Id::new("home/12"),
            lease: 1,
            outcome: Outcome::Done,
            words: None,
            at: at("2026-12-03T10:05:00Z"),
        },
    );
    crew.report(&answered).expect("a report");
    crew.await_runs();
    let subject = common::git(
        &state.bare(),
        &["log", "-1", "--format=%s", "home/runner/host-a"],
        None,
    );
    assert_eq!(subject.trim(), "answers 13");
    assert_eq!(stand.calls(), [reported("home")]);
}

/// "A report whose branch cannot be written": the state repository is
/// gone before the write, so the report is unsent and nothing runs.
#[test]
fn a_report_whose_branch_cannot_be_written() {
    let stand = Stand::new();
    let (state, mut crew, _) = pulled(stand.program(Duration::from_secs(60)));
    fs::remove_dir_all(state.bare()).expect("the state repository removed");
    assert!(crew.report(&home(r#"{"status":"code"}"#)).is_err());
    crew.await_runs();
    assert!(stand.calls().is_empty(), "{:?}", stand.calls());
}

/// "The first report of a start changes no place": host-a's branch holds
/// launch 12's place as the report gives it, and a new crew of host-a,
/// pulled, reports the same, committing nothing: crew's command runs.
#[test]
fn the_first_report_of_a_start_changes_no_place() {
    let stand = Stand::new();
    let (state, mut crew, _) = pulled(stand.program(Duration::from_secs(60)));
    let report = home(r#"{"status":"code"}"#);
    crew.report(&report).expect("a report");
    crew.await_runs();
    drop(crew);
    let tip = state.tip("home/runner/host-a");

    let (again, _) = state.crew("host-a");
    let mut again = again.running(stand.program(Duration::from_secs(60)));
    pull(&mut again, &hello(&[CREW], "4"));
    again.report(&report).expect("a report");
    again.await_runs();
    assert_eq!(state.tip("home/runner/host-a"), tip, "nothing committed");
    assert_eq!(stand.calls(), [reported("home"), reported("home")]);
}

/// "A report after a failed run changes no place" and "crew refuses twice
/// in the same words": crew's command runs at both reports, and one line
/// says the cause.
#[test]
fn crew_refuses_twice_in_the_same_words() {
    let stand = Stand::new();
    stand.refuses(
        "planning\ncrew _reported did not finish: kit's landings card is not raised\n",
        1,
    );
    let (_state, mut crew, said) = pulled(stand.program(Duration::from_secs(60)));
    let report = home(r#"{"status":"code"}"#);
    crew.report(&report).expect("a report");
    crew.await_runs();
    crew.report(&report).expect("a report");
    crew.await_runs();
    assert_eq!(stand.calls(), [reported("home"), reported("home")]);
    assert_eq!(
        lines_holding(&said, &["crew _reported home"]),
        [
            "crew: crew _reported home exited 1: crew _reported did not finish: kit's landings \
             card is not raised; it runs again after the next report"
        ]
    );
}

/// "crew refuses in other words": a line says each cause.
#[test]
fn crew_refuses_in_other_words() {
    let stand = Stand::new();
    stand.refuses("home/main could not be read\n", 1);
    let (_state, mut crew, said) = pulled(stand.program(Duration::from_secs(60)));
    let report = home(r#"{"status":"code"}"#);
    crew.report(&report).expect("a report");
    crew.await_runs();
    stand.refuses("kit's landings card is not raised\n", 2);
    crew.report(&report).expect("a report");
    crew.await_runs();
    assert_eq!(
        lines_holding(&said, &["crew _reported home"]),
        [
            "crew: crew _reported home exited 1: home/main could not be read; it runs again \
             after the next report",
            "crew: crew _reported home exited 2: kit's landings card is not raised; it runs \
             again after the next report",
        ]
    );
}

/// "crew runs after failing": one line says so, and a third report that
/// changes no place runs nothing.
#[test]
fn crew_runs_after_failing() {
    let stand = Stand::new();
    stand.refuses("home/main could not be read\n", 1);
    let (_state, mut crew, said) = pulled(stand.program(Duration::from_secs(60)));
    let report = home(r#"{"status":"code"}"#);
    crew.report(&report).expect("a report");
    crew.await_runs();
    stand.runs();
    crew.report(&report).expect("a report");
    crew.await_runs();
    crew.report(&report).expect("a report");
    crew.await_runs();
    assert_eq!(stand.calls(), [reported("home"), reported("home")]);
    assert_eq!(
        lines_holding(&said, &["crew _reported home ran"]),
        ["crew: crew _reported home ran, after failing"]
    );
}

/// "crew is not found": one line says it could not run, naming why, at
/// two reports.
#[test]
fn crew_is_not_found() {
    let stand = Stand::new();
    let missing = Program {
        path: stand.at("no-crew-here"),
        limit: Duration::from_secs(60),
    };
    let (_state, mut crew, said) = pulled(missing);
    let report = home(r#"{"status":"code"}"#);
    crew.report(&report).expect("a report");
    crew.await_runs();
    crew.report(&report).expect("a report");
    crew.await_runs();
    let lines = lines_holding(&said, &["crew _reported home could not run: "]);
    assert_eq!(lines.len(), 1, "{:?}", said.lines());
    assert!(
        lines[0].ends_with("; it runs again after the next report"),
        "{lines:?}"
    );
}

/// "A report while a run goes": two reports made while home's run holds
/// are each written and answered at once, and one run follows.
#[test]
fn a_report_while_a_run_goes() {
    let stand = Stand::new();
    let (state, mut crew, _) = pulled(stand.program(Duration::from_secs(600)));
    let _releasing = Releasing(&stand);
    stand.hold("home");
    crew.report(&home(r#"{"status":"code"}"#))
        .expect("a report");
    stand.holding("home");
    let before = state.tip("home/runner/host-a");
    crew.report(&home(r#"{"status":"verify"}"#))
        .expect("a report while the run holds");
    crew.report(&home(r#"{"status":"landed"}"#))
        .expect("a report while the run holds");
    assert_ne!(state.tip("home/runner/host-a"), before, "written meanwhile");
    assert_eq!(
        stand.calls(),
        [reported("home")],
        "the first run still holds"
    );
    stand.release("home");
    crew.await_runs();
    assert_eq!(stand.calls(), [reported("home"), reported("home")]);
}

/// "A run asked for when the crew is dropped": a report asks for a run
/// while home's run holds, and the crew is dropped before the run is let
/// go. The asked run still runs, and the drop ends once it has.
#[test]
fn a_run_asked_for_when_the_crew_is_dropped() {
    let stand = Stand::new();
    let (_state, mut crew, _) = pulled(stand.program(Duration::from_secs(600)));
    let _releasing = Releasing(&stand);
    stand.hold("home");
    crew.report(&home(r#"{"status":"code"}"#))
        .expect("a report");
    stand.holding("home");
    crew.report(&home(r#"{"status":"verify"}"#))
        .expect("a report while the run holds");
    let dropping = std::thread::spawn(move || drop(crew));
    stand.release("home");
    dropping.join().expect("the drop");
    assert_eq!(stand.calls(), [reported("home"), reported("home")]);
}

/// "Another partition's run goes meanwhile": `crew _reported work` runs
/// while `crew _reported home` holds.
#[test]
fn another_partitions_run_goes_meanwhile() {
    let stand = Stand::new();
    let state = State::new();
    mains(&state, &["home", "work"]);
    let (crew, _) = state.crew_serving(
        "host-a",
        &[
            ("home", "example/home-state"),
            ("work", "example/home-state"),
        ],
    );
    let mut crew = crew.running(stand.program(Duration::from_secs(600)));
    let _releasing = Releasing(&stand);
    pull(
        &mut crew,
        &hello_of(&[("home", &[CREW]), ("work", &[CREW])], "4"),
    );
    stand.hold("home");
    let report = launched(home(r#"{"status":"code"}"#), "work", r#"{"status":"code"}"#);
    crew.report(&report).expect("a report");
    stand.holding("home");
    while !stand.calls().contains(&reported("work")) {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(stand.at("hold-home").exists());
    stand.release("home");
    crew.await_runs();
    let mut calls = stand.calls();
    calls.sort();
    assert_eq!(calls, [reported("home"), reported("work")]);
}

/// "A run that never ends": under a limit of 300 ms, the run is stopped,
/// one line says so, and the process it started is gone.
#[test]
fn a_run_that_never_ends() {
    let stand = Stand::new();
    fs::write(stand.at("forever"), "").unwrap();
    let (_state, mut crew, said) = pulled(stand.program(Duration::from_millis(300)));
    crew.report(&home(r#"{"status":"code"}"#))
        .expect("a report");
    crew.await_runs();
    assert_eq!(
        lines_holding(&said, &["crew _reported home"]),
        [
            "crew: crew _reported home was still going after 300ms and was stopped; it runs \
             again after the next report"
        ]
    );
    gone(&stand.of("pid", 1).expect("the run's pid"));
    gone(&stand.of("child", 1).expect("its child's pid"));
}

/// "The runner stops while a run goes": the halt ends the run, one line
/// says so, and the run's process is gone.
#[test]
fn the_runner_stops_while_a_run_goes() {
    let stand = Stand::new();
    let halt = Halt::default();
    let state = State::new();
    mains(&state, &["home"]);
    let (crew, said) = state.crew_halted_by("host-a", &halt);
    let mut crew = crew.running(stand.program(Duration::from_secs(600)));
    let _releasing = Releasing(&stand);
    pull(&mut crew, &hello(&[CREW], "4"));
    stand.hold("home");
    crew.report(&home(r#"{"status":"code"}"#))
        .expect("a report");
    stand.holding("home");
    halt.halt();
    crew.await_runs();
    assert_eq!(
        lines_holding(&said, &["crew _reported home"]),
        [
            "crew: crew _reported home was stopped as the runner stopped; it runs again after \
             the next report"
        ]
    );
    gone(&stand.of("pid", 1).expect("the run's pid"));
}

/// "crew's command runs in a group of its own with its record": the run,
/// held after home's report, is the leader of a process group of its
/// own, its record in the runner's `children/` names the word `crew`, and
/// once it has ended the record is gone
/// (the-runners-processes-go-through-weir-residents-child-call).
#[test]
fn crews_command_runs_in_a_group_of_its_own_with_its_record() {
    let stand = Stand::new();
    let (state, mut crew, _) = pulled(stand.program(Duration::from_secs(600)));
    let _releasing = Releasing(&stand);
    stand.hold("home");
    crew.report(&home(r#"{"status":"code"}"#))
        .expect("a report");
    stand.holding("home");
    let pid = stand.of("pid", 1).expect("the run's pid");
    let leader: libc::pid_t = pid.parse().expect("a pid");
    // SAFETY: getpgid(2) takes a plain integer and reads nothing of ours.
    let group = unsafe { libc::getpgid(leader) };
    // SAFETY: getpgrp(2) has no preconditions.
    let own = unsafe { libc::getpgrp() };
    assert_eq!(group, leader, "the run leads no group of its own");
    assert_ne!(group, own, "the run is in the test's own group");
    let record = state.runner.folder().join(&pid);
    let read = weir_resident::children::record::read(&record).expect("the run's record");
    assert_eq!(read.what, "crew");
    assert_eq!(read.owner.pid, std::process::id());
    stand.release("home");
    crew.await_runs();
    assert!(!record.exists(), "the run's record is left");
}

/// "The limit is five minutes": crew's program, as the runner opens
/// crew's implementation, is `crew` on its `PATH`, each run to five
/// minutes.
#[test]
fn the_limit_is_five_minutes() {
    assert_eq!(
        Program::on_path(),
        Program {
            path: Path::new("crew").to_path_buf(),
            limit: Duration::from_secs(5 * 60),
        }
    );
}
