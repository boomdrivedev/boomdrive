//! A launch naming no host, claimed on the runner's own branch at one pass
//! of its timer, and given only once the timer's next pass finds that no
//! other runner's branch answers it. Two
//! implementations, `host-a` and `host-b`, run over one bare state
//! repository.

mod common;

use boomdrive_control::{Act, ActSort, Cause, Hello, Id, Want};
use boomdrive_crew::read::{host_read, RunnerFiles};
use boomdrive_crew::write;
use common::{
    act, file, hello, hello_of, ids, launch, plan, pull, pull_checked, pull_woken, want, State,
    REQUESTS,
};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use weir_capture::rec::Record;

const CREW: &str = "example/crew";

fn kept() -> Hello {
    hello(&[CREW, "agentplot/flume"], "4")
}

/// `home/main` holding `requests`, its plan holding unit `a`.
fn main_holding(state: &State, requests: &[String]) {
    state.main(&[
        ("requests.rec", &file(REQUESTS, requests)),
        ("plan.rec", &plan(&["a"], &[])),
    ]);
}

/// Kit launch 20 of unit `a` in `repo`, naming no host or stream.
fn kit(repo: &str) -> String {
    launch(20, None, "unit/a", repo, "a", &[])
}

/// `host`'s runner's branch as its runner writes it, answering `answers`.
fn answering(state: &State, host: &str, answers: &[(u64, Record)]) {
    let answers: BTreeMap<u64, Record> = answers.iter().cloned().collect();
    state.commit(
        &format!("home/runner/{host}"),
        &[
            (
                "runner.rec",
                &write::runner_text(host, "boomdrive 0.0.0", "2026-11-01T09:00:00Z"),
            ),
            ("answers.rec", &write::answers_text(&answers)),
            (
                "places.rec",
                &write::places_text(&BTreeMap::new(), &BTreeMap::new()),
            ),
        ],
    );
}

/// `host`'s claim of request `n`.
fn claim(n: u64, host: &str) -> (u64, Record) {
    (n, write::claim(n, host, "2026-11-01T09:30:00Z"))
}

/// Request `n` answered launched by a host's runner.
fn launched(n: u64) -> (u64, Record) {
    let mut record = Record::new();
    record.push("Request", n.to_string());
    record.push("Outcome", "launched");
    record.push("Place", "/places/change--a");
    record.push("At", "2026-11-01T09:40:00Z");
    (n, record)
}

/// `host`'s branch as crew reads it: its answers, by request.
fn answers(state: &State, host: &str) -> BTreeMap<u64, Record> {
    let branch = format!("home/runner/{host}");
    let mut files = RunnerFiles::new();
    for path in ["runner.rec", "answers.rec", "places.rec"] {
        files.insert(path, state.file(&branch, path));
    }
    host_read(host, &files).expect("crew reads it").answers
}

#[test]
fn claimed_alone() {
    let state = State::new();
    main_holding(&state, &[kit(CREW)]);
    answering(&state, "host-b", &[]);
    let (mut host_a, said) = state.crew("host-a");
    let pulled = pull_checked(&mut host_a, &kept());
    assert_eq!(ids(&pulled), ["home/20"]);
    let claimed = &answers(&state, "host-a")[&20];
    assert_eq!(claimed.get("Outcome"), Some("held"));
    assert_eq!(
        claimed.get("Words"),
        Some("claimed by host-a's runner; launching once no other runner has claimed it")
    );
    let message = common::git(
        &state.bare(),
        &["log", "-1", "--format=%s", "home/runner/host-a"],
        None,
    );
    assert_eq!(message.trim(), "claims 20");
    assert!(
        said.holds(&["home/runner/host-a: claims 20"]),
        "{:?}",
        said.lines()
    );
}

/// A claim names the drive's repositories: the claim's write makes
/// `home/runner/host-a`, holding request 20's claim and a
/// `repositories.rec` naming the drive `home`'s `example/crew` with its
/// folder.
#[test]
fn a_claim_names_the_drives_repositories() {
    let state = State::new();
    main_holding(&state, &[kit(CREW)]);
    answering(&state, "host-b", &[]);
    assert_eq!(state.tip("home/runner/host-a"), None);
    let (mut host_a, _) = state.crew("host-a");
    let pulled = pull_checked(&mut host_a, &hello(&[CREW], "4"));
    assert_eq!(ids(&pulled), ["home/20"]);
    let claimed = &answers(&state, "host-a")[&20];
    assert!(write::is_claim(claimed, "host-a"), "{claimed:?}");
    assert_eq!(
        state.file("home/runner/host-a", "repositories.rec"),
        Some(format!(
            "{}\nRepository: example/crew\nFolder: /data/repositories/example/crew\n",
            write::REPOSITORIES
        ))
    );
}

/// A claim names the drive's target: the claim's write makes
/// `home/runner/host-a`, holding request 20's claim and a `drive.rec`
/// naming the drive `home` going to `local`.
#[test]
fn a_claim_names_the_drives_target() {
    let state = State::new();
    main_holding(&state, &[kit(CREW)]);
    answering(&state, "host-b", &[]);
    assert_eq!(state.tip("home/runner/host-a"), None);
    let (mut host_a, _) = state.crew("host-a");
    let pulled = pull_checked(&mut host_a, &hello(&[CREW], "4"));
    assert_eq!(ids(&pulled), ["home/20"]);
    let claimed = &answers(&state, "host-a")[&20];
    assert!(write::is_claim(claimed, "host-a"), "{claimed:?}");
    assert_eq!(
        state.file("home/runner/host-a", "drive.rec"),
        Some(format!("{}\nDrive: home\nTarget: local\n", write::DRIVE))
    );
}

/// A launch in a repository another drive keeps: a launch of `home`
/// naming no host whose `Repo` the drive `work` keeps is still claimed
/// and given where the hello's repositories, every drive's, name it, and
/// `home`'s `repositories.rec` names `home`'s `example/crew` alone.
#[test]
fn a_launch_in_a_repository_another_drive_keeps() {
    let state = State::new();
    main_holding(&state, &[kit("example/app")]);
    let (mut host_a, _) = state.crew("host-a");
    let pulled = pull_checked(
        &mut host_a,
        &hello_of(&[("home", &[CREW]), ("work", &["example/app"])], "4"),
    );
    assert_eq!(ids(&pulled), ["home/20"]);
    let Want::Offer(offer) = want(&pulled, "home/20") else {
        panic!("an offer");
    };
    assert_eq!(offer.launch.repository, "example/app");
    assert_eq!(
        state.file("home/runner/host-a", "repositories.rec"),
        Some(format!(
            "{}\nRepository: example/crew\nFolder: /data/repositories/example/crew\n",
            write::REPOSITORIES
        ))
    );
}

#[test]
fn a_host_whose_room_is_unbounded_claims() {
    let state = State::new();
    main_holding(&state, &[kit(CREW)]);
    let (mut host_a, _) = state.crew("host-a");
    let pulled = pull_checked(&mut host_a, &hello(&[CREW], "null"));
    assert_eq!(ids(&pulled), ["home/20"]);
}

#[test]
fn taken_elsewhere() {
    let state = State::new();
    main_holding(&state, &[kit(CREW)]);
    answering(&state, "host-b", &[launched(20)]);
    let (mut host_a, _) = state.crew("host-a");
    let pulled = pull(&mut host_a, &kept());
    assert!(pulled.wants.is_empty(), "{:?}", ids(&pulled));
    assert_eq!(state.tip("home/runner/host-a"), None);
}

/// The subjects of the commits of `host`'s runner's branch, newest first.
fn subjects(state: &State, host: &str) -> String {
    let branch = format!("home/runner/{host}");
    common::git(&state.bare(), &["log", "--format=%s", &branch], None)
}

/// Another's claim seen: `host-b` claims launch 20 after `host-a`'s claim,
/// so the next pass of `host-a`'s timer withdraws its own and gives
/// nothing.
#[test]
fn another_claim_seen() {
    let state = State::new();
    main_holding(&state, &[kit(CREW)]);
    let (mut host_a, _) = state.crew("host-a");
    assert!(pull(&mut host_a, &kept()).wants.is_empty());
    assert!(answers(&state, "host-a").contains_key(&20));
    answering(&state, "host-b", &[claim(20, "host-b")]);

    let pulled = pull(&mut host_a, &kept());

    assert!(pulled.wants.is_empty(), "{:?}", ids(&pulled));
    assert!(!answers(&state, "host-a").contains_key(&20));
    assert_eq!(subjects(&state, "host-a"), "withdraws 20\nclaims 20\n");
}

/// Both claimed before either checked: `host-b` claims while `host-a` has
/// read the branches and not yet written its claim. Whichever's timer
/// comes first sees the other's claim and withdraws its own; the other
/// then finds its claim alone, and at no pass do both give launch 20.
#[test]
fn both_claiming_before_either_checks() {
    for first in ["host-a", "host-b"] {
        let state = State::new();
        main_holding(&state, &[kit(CREW)]);
        let (mut host_a, _) = state.crew("host-a");
        let (host_b, _) = state.crew("host-b");
        let host_b = Arc::new(Mutex::new(host_b));
        let (claiming, mut claimed) = (Arc::clone(&host_b), false);
        host_a.before_claim(move || {
            if !std::mem::replace(&mut claimed, true) {
                let pulled = pull(&mut claiming.lock().unwrap(), &kept());
                assert!(pulled.wants.is_empty(), "{:?}", ids(&pulled));
            }
        });
        assert!(pull(&mut host_a, &kept()).wants.is_empty());
        for host in ["host-a", "host-b"] {
            assert!(answers(&state, host).contains_key(&20), "{host} claimed");
        }

        let mut gave: Vec<&str> = Vec::new();
        let second = match first {
            "host-a" => "host-b",
            _ => "host-a",
        };
        for host in [first, second, first, second, first, second] {
            let pulled = match host {
                "host-a" => pull(&mut host_a, &kept()),
                _ => pull(&mut host_b.lock().unwrap(), &kept()),
            };
            if !pulled.wants.is_empty() {
                assert_eq!(ids(&pulled), ["home/20"]);
                gave.push(host);
            }
        }

        assert_eq!(gave, [second; 3], "{first} first");
        let withdrawn = subjects(&state, first);
        assert_eq!(withdrawn, "withdraws 20\nclaims 20\n", "{first}");
    }
}

/// Claimed again in name order: `host-a` and `host-b` each withdraw launch
/// 20, having seen the other's claim, which then goes too. `host-a` claims
/// it again at its timer's next pass, and `host-b` at the second. A pass
/// that a change makes between them counts for neither.
#[test]
fn claimed_again_in_name_order() {
    for (host, other, passes) in [("host-a", "host-b", 1), ("host-b", "host-a", 2)] {
        let state = State::new();
        main_holding(&state, &[kit(CREW)]);
        let (mut crew, _) = state.crew(host);
        assert!(pull(&mut crew, &kept()).wants.is_empty());
        answering(&state, other, &[claim(20, other)]);
        assert!(pull(&mut crew, &kept()).wants.is_empty());
        assert_eq!(subjects(&state, host), "withdraws 20\nclaims 20\n");
        answering(&state, other, &[]);

        for pass in 1..=passes {
            for _ in 0..3 {
                assert!(pull_woken(&mut crew, &kept()).wants.is_empty());
            }
            assert!(!answers(&state, host).contains_key(&20), "{host} {pass}");
            assert!(pull(&mut crew, &kept()).wants.is_empty());
        }

        assert!(answers(&state, host).contains_key(&20), "{host}");
        assert_eq!(ids(&pull(&mut crew, &kept())), ["home/20"]);
    }
}

/// A change heard before the claim is checked: the pass it makes gives
/// nothing for launch 20, nor its act, though `host-b` has claimed it
/// since, and the claim stands.
#[test]
fn a_change_heard_before_the_claim_is_checked() {
    let state = State::new();
    let priority = act(22, "priority", None, "unit/a", 20, &[("Priority", "5")]);
    main_holding(&state, &[kit(CREW), priority]);
    let (mut host_a, _) = state.crew("host-a");
    assert!(pull(&mut host_a, &kept()).wants.is_empty());
    let claimed = state.tip("home/runner/host-a");
    answering(&state, "host-b", &[claim(20, "host-b")]);

    let pulled = pull_woken(&mut host_a, &kept());

    assert!(pulled.wants.is_empty(), "{:?}", ids(&pulled));
    assert_eq!(state.tip("home/runner/host-a"), claimed);
    assert!(answers(&state, "host-a").contains_key(&20));
}

/// A checked claim is given at a woken pass, with the act on its launch.
#[test]
fn a_checked_claim_is_given_at_a_woken_pass() {
    let state = State::new();
    let priority = act(22, "priority", None, "unit/a", 20, &[("Priority", "5")]);
    main_holding(&state, &[kit(CREW), priority]);
    let (mut host_a, _) = state.crew("host-a");
    let given = ["home/20", "home/22"];
    assert_eq!(ids(&pull_checked(&mut host_a, &kept())), given);
    assert_eq!(ids(&pull_woken(&mut host_a, &kept())), given);
}

/// Room comes back between two of the timer's passes: the woken pass that
/// finds it claims nothing, and the timer's next pass claims.
#[test]
fn room_comes_back_between_two_of_the_timers_passes() {
    let state = State::new();
    main_holding(&state, &[kit(CREW)]);
    let (mut host_a, _) = state.crew("host-a");
    assert!(pull(&mut host_a, &hello(&[CREW], "0")).wants.is_empty());

    assert!(pull_woken(&mut host_a, &kept()).wants.is_empty());
    assert_eq!(state.tip("home/runner/host-a"), None);

    assert_eq!(ids(&pull_checked(&mut host_a, &kept())), ["home/20"]);
}

/// A claim whose write failed is not given before a fetch checks it: its
/// push may have landed, its answer lost.
#[test]
fn a_claim_whose_write_failed_waits_for_a_fetch() {
    let state = State::new();
    main_holding(&state, &[kit(CREW)]);
    let (mut host_a, said) = state.crew("host-a");
    let (bare, away) = (state.bare(), state.root.join("away.git"));
    let (from, to) = (bare.clone(), away.clone());
    let mut gone = false;
    host_a.before_claim(move || {
        if !std::mem::replace(&mut gone, true) {
            std::fs::rename(&from, &to).expect("the state repository out of reach");
        }
    });
    assert!(pull(&mut host_a, &kept()).wants.is_empty());
    assert!(said.holds(&["could not be written"]), "{:?}", said.lines());
    std::fs::rename(&away, &bare).expect("the state repository in reach");

    assert!(pull_woken(&mut host_a, &kept()).wants.is_empty());
    assert_eq!(state.tip("home/runner/host-a"), None);
    assert_eq!(ids(&pull_checked(&mut host_a, &kept())), ["home/20"]);
}

#[test]
fn no_room_on_the_host() {
    let state = State::new();
    main_holding(&state, &[kit(CREW)]);
    let (mut host_a, _) = state.crew("host-a");
    for room in ["0", "-1"] {
        let pulled = pull(&mut host_a, &hello(&[CREW], room));
        assert!(pulled.wants.is_empty(), "{room}: {:?}", ids(&pulled));
    }
    assert_eq!(state.tip("home/runner/host-a"), None);
}

#[test]
fn a_kit_named_by_its_name_alone() {
    let state = State::new();
    main_holding(&state, &[kit("crew")]);
    let (mut host_a, _) = state.crew("host-a");
    let pulled = pull_checked(&mut host_a, &kept());
    let Want::Offer(offer) = want(&pulled, "home/20") else {
        panic!("not an offer")
    };
    assert_eq!(offer.launch.repository, CREW);
}

#[test]
fn a_name_two_kept_addresses_share() {
    let state = State::new();
    main_holding(&state, &[kit("crew")]);
    let (mut host_a, said) = state.crew("host-a");
    let pulled = pull(&mut host_a, &hello(&[CREW, "agentplot/crew"], "4"));
    assert!(pulled.wants.is_empty(), "{:?}", ids(&pulled));
    assert_eq!(state.tip("home/runner/host-a"), None);
    assert!(
        said.holds(&["home/20", "example/crew and agentplot/crew"]),
        "{:?}",
        said.lines()
    );
}

#[test]
fn a_repository_not_kept() {
    let state = State::new();
    main_holding(&state, &[kit("agentplot/sluice")]);
    let (mut host_a, said) = state.crew("host-a");
    let pulled = pull(&mut host_a, &kept());
    assert!(pulled.wants.is_empty(), "{:?}", ids(&pulled));
    assert_eq!(state.tip("home/runner/host-a"), None);
    assert!(said.lines().is_empty(), "{:?}", said.lines());
}

/// The hello of a host keeping `example/other` and draining `example/kit`,
/// with no room.
fn draining_kit() -> Hello {
    let mut hello = hello(&["example/other"], "0");
    hello.draining = vec!["example/kit".to_string()];
    hello
}

/// The runner's report answering launch 20 launched.
fn reporting_20() -> boomdrive_control::Report {
    use boomdrive_control::{Answer, At, Id, Launched, Outcome, Report};
    let mut report = Report::default();
    report.launches.insert(
        Id::new("home/20"),
        Launched {
            lease: boomdrive_crew::read::LEASE,
            repository: None,
            answer: Answer {
                outcome: Outcome::Launched,
                place_dir: Some("/places/change--a".to_string()),
                words: None,
                at: At::parse("2026-11-01T10:00:00Z").unwrap(),
            },
            status: None,
            entry: None,
            entry_refused: None,
        },
    );
    report
}

/// A repository draining: a launch no runner answers, in a repository the
/// hello names only as drained, is given nothing, and nothing of it
/// written.
#[test]
fn an_unanswered_launch_in_a_repository_draining() {
    let state = State::new();
    main_holding(&state, &[kit("example/kit")]);
    let (mut host_a, said) = state.crew("host-a");
    // The host has room, so a launch in a repository it kept would be
    // claimed.
    let mut hello = draining_kit();
    hello.capacity = common::hello(&[], "4").capacity;
    let pulled = pull(&mut host_a, &hello);
    assert!(pulled.wants.is_empty(), "{:?}", ids(&pulled));
    assert_eq!(state.tip("home/runner/host-a"), None);
    assert!(said.lines().is_empty(), "{:?}", said.lines());
}

/// A launch answered in a repository draining: a launch this host's
/// branch, or the runner's report, answers is given at the address of the
/// repository the hello drains, with an act on it, nothing written and
/// nothing said.
#[test]
fn a_launch_answered_in_a_repository_draining() {
    use boomdrive_control::{ControlPlane, Report};
    for by_report in [false, true] {
        let state = State::new();
        main_holding(
            &state,
            &[kit("kit"), act(22, "retry", None, "unit/a", 20, &[])],
        );
        let report = match by_report {
            true => reporting_20(),
            false => {
                answering(&state, "host-a", &[launched(20)]);
                Report::default()
            }
        };
        let tip = state.tip("home/runner/host-a");
        let (mut host_a, said) = state.crew("host-a");
        let pulled = host_a.pull(&draining_kit(), &report, Cause::Other).unwrap();
        assert_eq!(ids(&pulled), ["home/20", "home/22"], "{by_report}");
        let Want::Offer(offer) = want(&pulled, "home/20") else {
            panic!("not an offer")
        };
        assert_eq!(offer.launch.repository, "example/kit");
        assert_eq!(state.tip("home/runner/host-a"), tip, "nothing written");
        assert!(said.lines().is_empty(), "{:?}", said.lines());
    }
}

/// A launch answered before its repository was renamed: a launch the
/// runner answered whose `Repo` the hello neither keeps nor drains is
/// given nothing, and no old name is matched to a new one.
#[test]
fn a_launch_answered_before_its_repository_was_renamed() {
    use boomdrive_control::{ControlPlane, Report};
    for by_report in [false, true] {
        let state = State::new();
        main_holding(&state, &[kit("example/old-kit")]);
        let report = match by_report {
            true => reporting_20(),
            false => {
                answering(&state, "host-a", &[launched(20)]);
                Report::default()
            }
        };
        let tip = state.tip("home/runner/host-a");
        let (mut host_a, said) = state.crew("host-a");
        let pulled = host_a
            .pull(&hello(&["example/new-kit"], "4"), &report, Cause::Other)
            .unwrap();
        assert!(pulled.wants.is_empty(), "{by_report}: {:?}", ids(&pulled));
        assert_eq!(state.tip("home/runner/host-a"), tip, "nothing written");
        assert!(said.lines().is_empty(), "{:?}", said.lines());
    }
}

/// A launch naming this host in a repository draining: its `Repo` is
/// resolved among the repositories the hello keeps, then among those it
/// drains.
#[test]
fn a_launch_naming_this_host_in_a_repository_draining() {
    let state = State::new();
    state.main(&[
        (
            "requests.rec",
            &file(
                REQUESTS,
                &[launch(12, Some("host-a"), "unit/a", "kit", "a", &[])],
            ),
        ),
        ("plan.rec", &plan(&["a"], &[])),
    ]);
    let (mut host_a, _) = state.crew("host-a");
    let pulled = pull(&mut host_a, &draining_kit());
    let Want::Offer(offer) = want(&pulled, "home/12") else {
        panic!("not an offer")
    };
    assert_eq!(offer.launch.repository, "example/kit");
}

#[test]
fn a_claim_waiting_for_its_streams_room() {
    use boomdrive_control::{ControlPlane, Report};
    let state = State::new();
    main_holding(&state, &[kit(CREW)]);
    let (mut host_a, _) = state.crew("host-a");
    assert_eq!(ids(&pull_checked(&mut host_a, &kept())), ["home/20"]);
    // The runner leaves the offer unanswered, its stream having no room.
    host_a.report(&Report::default()).expect("a report");
    assert!(write::is_claim(&answers(&state, "host-a")[&20], "host-a"));
    let commits = state.commits("home/runner/host-a");
    assert_eq!(ids(&pull(&mut host_a, &kept())), ["home/20"]);
    assert_eq!(state.commits("home/runner/host-a"), commits);
    // A change heard between two of the timer's passes gives it again too.
    assert_eq!(ids(&pull_woken(&mut host_a, &kept())), ["home/20"]);
    assert_eq!(state.commits("home/runner/host-a"), commits);
}

#[test]
fn a_claim_replaced_by_the_runners_answer() {
    use boomdrive_control::{Answer, At, ControlPlane, Id, Launched, Outcome, Report};
    let state = State::new();
    main_holding(&state, &[kit(CREW)]);
    let (mut host_a, _) = state.crew("host-a");
    pull_checked(&mut host_a, &kept());
    let mut report = Report::default();
    report.launches.insert(
        Id::new("home/20"),
        Launched {
            lease: boomdrive_crew::read::LEASE,
            repository: None,
            answer: Answer {
                outcome: Outcome::Launched,
                place_dir: Some("/places/change--a".to_string()),
                words: None,
                at: At::parse("2026-11-01T10:00:00Z").unwrap(),
            },
            status: None,
            entry: None,
            entry_refused: None,
        },
    );
    host_a.report(&report).expect("a report");
    assert_eq!(
        answers(&state, "host-a")[&20].get("Outcome"),
        Some("launched")
    );
    answering(&state, "host-b", &[claim(20, "host-b")]);
    // A launch the runner's report answers is given, whoever else claims.
    assert_eq!(
        ids(&host_a.pull(&kept(), &report, Cause::Other).unwrap()),
        ["home/20"]
    );
}

#[test]
fn a_claim_found_again_after_a_stop() {
    let state = State::new();
    main_holding(&state, &[kit(CREW)]);
    answering(&state, "host-a", &[claim(20, "host-a")]);
    let (mut host_a, _) = state.crew("host-a");
    assert_eq!(ids(&pull(&mut host_a, &kept())), ["home/20"]);

    answering(&state, "host-b", &[claim(20, "host-b")]);
    let (mut fresh, _) = state.crew("host-a");
    let pulled = pull(&mut fresh, &kept());
    assert!(pulled.wants.is_empty(), "{:?}", ids(&pulled));
    assert!(!answers(&state, "host-a").contains_key(&20));
}

#[test]
fn an_act_naming_no_host_goes_to_the_runner_holding_its_launch() {
    let state = State::new();
    let launch_21 = launch(21, None, "unit/a", CREW, "b", &[]);
    main_holding(
        &state,
        &[
            kit(CREW),
            launch_21,
            act(22, "retry", None, "unit/a", 20, &[]),
            act(23, "priority", None, "unit/a", 21, &[("Priority", "5")]),
        ],
    );
    answering(&state, "host-b", &[launched(20)]);
    let (mut host_a, _) = state.crew("host-a");
    let pulled = pull_checked(&mut host_a, &kept());
    // host-b holds launch 20, so its retry 22 is host-b's; host-a claims 21 and
    // takes its priority 23.
    assert_eq!(ids(&pulled), ["home/21", "home/23"]);
}

/// A land naming no host, of a launch this runner holds: host-b holds
/// launch 20, so its land 25 is host-b's; host-a claims 21 and takes its
/// land 24.
#[test]
fn a_land_naming_no_host_goes_to_the_runner_holding_its_launch() {
    let state = State::new();
    let launch_21 = launch(21, None, "unit/a", CREW, "b", &[]);
    main_holding(
        &state,
        &[
            kit(CREW),
            launch_21,
            act(24, "land", None, "unit/a", 21, &[]),
            act(25, "land", None, "unit/a", 20, &[]),
        ],
    );
    answering(&state, "host-b", &[launched(20)]);
    let (mut host_a, _) = state.crew("host-a");
    let pulled = pull_checked(&mut host_a, &kept());
    assert_eq!(ids(&pulled), ["home/21", "home/24"]);
    assert_eq!(
        pulled.wants[1],
        Want::Act(Act {
            id: Id::new("home/24"),
            launch: Id::new("home/21"),
            lease: 1,
            what: ActSort::Land,
        })
    );
}

/// A confirm naming no host, of a launch this runner holds: host-b holds
/// launch 20, so its confirm 27 is host-b's; host-a claims 21 and takes
/// its confirm 26.
#[test]
fn a_confirm_naming_no_host_goes_to_the_runner_holding_its_launch() {
    const K1: &str = "change--a/0a1b2c3d/stage/code/1/delivered";
    let state = State::new();
    let launch_21 = launch(21, None, "unit/a", CREW, "b", &[]);
    let confirm = |n: u64, of: u64| {
        act(
            n,
            "confirm",
            None,
            "unit/a",
            of,
            &[("Recipient", "scratch/planner"), ("Delivery", K1)],
        )
    };
    main_holding(
        &state,
        &[kit(CREW), launch_21, confirm(26, 21), confirm(27, 20)],
    );
    answering(&state, "host-b", &[launched(20)]);
    let (mut host_a, _) = state.crew("host-a");
    let pulled = pull_checked(&mut host_a, &kept());
    assert_eq!(ids(&pulled), ["home/21", "home/26"]);
    assert_eq!(
        pulled.wants[1],
        Want::Act(Act {
            id: Id::new("home/26"),
            launch: Id::new("home/21"),
            lease: 1,
            what: ActSort::Confirm {
                recipient: "scratch/planner".to_string(),
                deliveries: vec![K1.to_string()],
            },
        })
    );
}

/// A hold naming no host, of a launch this runner holds: host-b holds
/// launch 20, so its hold 27 is host-b's; host-a claims 21 and takes its
/// hold 26.
#[test]
fn a_hold_naming_no_host_goes_to_the_runner_holding_its_launch() {
    let state = State::new();
    let launch_21 = launch(21, None, "unit/a", CREW, "b", &[]);
    let hold = |n: u64, of: u64| {
        act(
            n,
            "hold",
            None,
            "unit/a",
            of,
            &[("Words", "the user sends it"), ("Bound", "28800")],
        )
    };
    main_holding(&state, &[kit(CREW), launch_21, hold(26, 21), hold(27, 20)]);
    answering(&state, "host-b", &[launched(20)]);
    let (mut host_a, _) = state.crew("host-a");
    let pulled = pull_checked(&mut host_a, &kept());
    assert_eq!(ids(&pulled), ["home/21", "home/26"]);
    assert_eq!(
        pulled.wants[1],
        Want::Act(Act {
            id: Id::new("home/26"),
            launch: Id::new("home/21"),
            lease: 1,
            what: ActSort::Hold {
                words: "the user sends it".to_string(),
                bound_interval: 28800,
            },
        })
    );
}

#[test]
fn another_runners_branch_that_cant_be_read_holds_back_a_claim() {
    let state = State::new();
    main_holding(&state, &[kit(CREW)]);
    state.commit(
        "home/runner/host-b",
        &[(
            "runner.rec",
            &write::runner_text("other", "x", "2026-11-01T09:00:00Z"),
        )],
    );
    let (mut host_a, said) = state.crew("host-a");
    let pulled = pull(&mut host_a, &kept());
    assert!(pulled.wants.is_empty(), "{:?}", ids(&pulled));
    assert_eq!(state.tip("home/runner/host-a"), None);
    assert!(
        said.holds(&[
            "host-b's runner can't be read",
            "runner.rec names host other"
        ]),
        "{:?}",
        said.lines()
    );
}
