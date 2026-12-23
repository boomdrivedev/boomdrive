//! crew's records read at one tip of each partition's drive branch, and
//! each request for this host given as a want under the lease number 1.

mod common;

use boomdrive_control::{
    Act, ActSort, Answer, At, Cause, ControlPlane, Id, Launch, Launched, Lease, Offer, Outcome,
    Preview, Report, Want,
};
use boomdrive_crew::read::{Store, LEASE};
use boomdrive_crew::write::{self, Texts};
use common::calls::{count, Calls};
use common::{
    act, commit_to, file, git, hello, ids, launch, plan, preview, pull, pull_checked, pull_woken,
    want, State, REQUESTS,
};
use std::collections::BTreeMap;
use std::net::TcpListener;
use std::path::Path;
use std::time::{Duration, Instant};
use weir_branch::{Branch, Halt};

const CREW: &str = "example/crew";

fn kept() -> boomdrive_control::Hello {
    hello(&[CREW, "agentplot/flume"], "4")
}

#[test]
fn only_this_hosts_requests() {
    let state = State::new();
    state.main(&[
        (
            "requests.rec",
            &file(
                REQUESTS,
                &[
                    launch(1, Some("host-b"), "unit/a", CREW, "a", &[]),
                    launch(2, Some("host-a"), "unit/b", CREW, "b", &[]),
                    launch(3, Some("host-b"), "unit/c", CREW, "c", &[]),
                    launch(4, Some("host-a"), "unit/d", CREW, "d", &[]),
                ],
            ),
        ),
        ("plan.rec", &plan(&["a", "b", "c", "d"], &[])),
    ]);
    let (mut crew, _) = state.crew("host-a");
    let pulled = pull(&mut crew, &kept());
    assert_eq!(ids(&pulled), ["home/2", "home/4"]);
    for w in &pulled.wants {
        let Want::Offer(offer) = w else {
            panic!("not an offer: {w:?}")
        };
        assert_eq!(
            offer.lease,
            Lease {
                number: 1,
                expires: None
            }
        );
    }
}

#[test]
fn requests_in_request_order_whatever_the_files() {
    let state = State::new();
    state.main(&[
        (
            "requests.rec",
            &file(
                REQUESTS,
                &[
                    launch(2, Some("host-a"), "unit/b", CREW, "b", &[]),
                    launch(1, Some("host-a"), "unit/a", CREW, "a", &[]),
                ],
            ),
        ),
        ("plan.rec", &plan(&["a", "b"], &[])),
    ]);
    let (mut crew, _) = state.crew("host-a");
    assert_eq!(ids(&pull(&mut crew, &kept())), ["home/1", "home/2"]);
}

#[test]
fn a_launchs_every_field() {
    let state = State::new();
    state.main(&[
        (
            "requests.rec",
            &file(
                REQUESTS,
                &[
                    launch(10, Some("host-a"), "unit/x", CREW, "x", &[]),
                    launch(11, Some("host-a"), "unit/y", CREW, "y", &[]),
                    launch(
                        12,
                        Some("host-a"),
                        "unit/z",
                        CREW,
                        "z",
                        &[
                            ("Stream", "home-main"),
                            ("Priority", "3"),
                            ("Intent", "home-bolt-b"),
                            ("Recipient", "home/planner"),
                            ("Hold", "submission"),
                            ("After", "10"),
                            ("After", "11"),
                            ("Brief", "Build z.\nAs its design says.\nAnd nothing more."),
                        ],
                    ),
                ],
            ),
        ),
        ("plan.rec", &plan(&["x", "y", "z"], &[])),
    ]);
    let (mut crew, _) = state.crew("host-a");
    let pulled = pull(&mut crew, &kept());
    assert_eq!(
        want(&pulled, "home/12"),
        &Want::Offer(Offer {
            id: Id::new("home/12"),
            lease: Lease {
                number: 1,
                expires: None
            },
            launch: Launch {
                repository: CREW.to_string(),
                kind: "change".to_string(),
                name: "z".to_string(),
                base: Some("bolt/b".to_string()),
                brief: Some("Build z.\nAs its design says.\nAnd nothing more.".to_string()),
                stream: Some("home-main".to_string()),
                priority: Some(3),
                intent: Some("home-bolt-b".to_string()),
                recipients: vec!["home/planner".to_string()],
                holds: vec![],
                hold_submission: true,
                after: vec![Id::new("home/10"), Id::new("home/11")],
                agent_settings: vec![],
            },
        })
    );
}

#[test]
fn a_retry_of_the_submission() {
    let state = State::new();
    state.main(&[
        (
            "requests.rec",
            &file(
                REQUESTS,
                &[
                    launch(12, Some("host-a"), "unit/a", CREW, "a", &[]),
                    act(
                        13,
                        "retry",
                        Some("host-a"),
                        "unit/a",
                        12,
                        &[("Stage", "code"), ("Words", "Four.")],
                    ),
                    act(
                        14,
                        "retry",
                        Some("host-a"),
                        "unit/a",
                        12,
                        &[("Submission", "yes")],
                    ),
                    act(15, "drop", Some("host-a"), "unit/a", 12, &[]),
                    act(
                        16,
                        "priority",
                        Some("host-a"),
                        "unit/a",
                        12,
                        &[("Priority", "7")],
                    ),
                ],
            ),
        ),
        ("plan.rec", &plan(&["a"], &[])),
    ]);
    let (mut crew, _) = state.crew("host-a");
    // The runner launched 12, so the drop naming it leaves it given.
    let mut report = Report::default();
    report.launches.insert(
        Id::new("home/12"),
        Launched {
            lease: LEASE,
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
    let pulled = crew.pull(&kept(), &report, Cause::Other).expect("a pull");
    let on_12 = |n: u64, what: ActSort| {
        Want::Act(Act {
            id: Id::new(format!("home/{n}")),
            launch: Id::new("home/12"),
            lease: 1,
            what,
        })
    };
    assert_eq!(
        pulled.wants[1..],
        [
            on_12(
                13,
                ActSort::Retry {
                    stage: Some("code".to_string()),
                    words: Some("Four.".to_string()),
                    submission: false,
                }
            ),
            on_12(
                14,
                ActSort::Retry {
                    stage: None,
                    words: None,
                    submission: true,
                }
            ),
            on_12(15, ActSort::Drop),
            on_12(16, ActSort::Priority(7)),
        ]
    );
}

/// A land: an act landing the launch its `Of` names, under lease 1
/// (a-land-is-flumes-retry-of-the-places-submission).
#[test]
fn a_land_is_an_act_on_the_launch_it_names() {
    let state = State::new();
    state.main(&[
        (
            "requests.rec",
            &file(
                REQUESTS,
                &[
                    launch(12, Some("host-a"), "unit/a", CREW, "a", &[]),
                    act(17, "land", Some("host-a"), "unit/a", 12, &[]),
                ],
            ),
        ),
        ("plan.rec", &plan(&["a"], &[])),
    ]);
    let (mut crew, _) = state.crew("host-a");
    let pulled = pull(&mut crew, &kept());
    assert_eq!(
        pulled.wants[1..],
        [Want::Act(Act {
            id: Id::new("home/17"),
            launch: Id::new("home/12"),
            lease: 1,
            what: ActSort::Land,
        })]
    );
}

/// A delivery of launch 12's place.
const K1: &str = "change--a/0a1b2c3d/stage/code/1/delivered";
/// Another delivery of launch 12's place.
const K2: &str = "change--a/0a1b2c3d/submission/1/landed";

/// A confirm: an act on the launch its `Of` names, holding its recipient
/// and each of its deliveries, under lease 1.
#[test]
fn a_confirm_is_an_act_on_the_launch_it_names() {
    let state = State::new();
    state.main(&[
        (
            "requests.rec",
            &file(
                REQUESTS,
                &[
                    launch(12, Some("host-a"), "unit/a", CREW, "a", &[]),
                    act(
                        17,
                        "confirm",
                        Some("host-a"),
                        "unit/a",
                        12,
                        &[
                            ("Recipient", "scratch/planner"),
                            ("Delivery", K1),
                            ("Delivery", K2),
                        ],
                    ),
                ],
            ),
        ),
        ("plan.rec", &plan(&["a"], &[])),
    ]);
    let (mut crew, _) = state.crew("host-a");
    let pulled = pull(&mut crew, &kept());
    assert_eq!(
        *want(&pulled, "home/17"),
        Want::Act(Act {
            id: Id::new("home/17"),
            launch: Id::new("home/12"),
            lease: 1,
            what: ActSort::Confirm {
                recipient: "scratch/planner".to_string(),
                deliveries: vec![K1.to_string(), K2.to_string()],
            },
        })
    );
}

/// A confirm naming no recipient, two, or no delivery is one the runner
/// refuses, its words saying which.
#[test]
fn a_confirm_naming_no_recipient_two_or_no_delivery_is_refused() {
    let state = State::new();
    let confirm =
        |n: u64, more: &[(&str, &str)]| act(n, "confirm", Some("host-a"), "unit/a", 12, more);
    state.main(&[
        (
            "requests.rec",
            &file(
                REQUESTS,
                &[
                    launch(12, Some("host-a"), "unit/a", CREW, "a", &[]),
                    confirm(18, &[("Delivery", K1)]),
                    confirm(19, &[("Recipient", "scratch/planner")]),
                    confirm(
                        20,
                        &[
                            ("Recipient", "scratch/planner"),
                            ("Recipient", "scratch/reviewer"),
                            ("Delivery", K1),
                        ],
                    ),
                ],
            ),
        ),
        ("plan.rec", &plan(&["a"], &[])),
    ]);
    let (mut crew, _) = state.crew("host-a");
    let pulled = pull(&mut crew, &kept());
    for (id, why) in [
        ("home/18", "it names no Recipient"),
        ("home/19", "it names no Delivery"),
        ("home/20", "it names Recipient twice"),
    ] {
        let Want::Act(refused) = want(&pulled, id) else {
            panic!("{id} is not one the runner refuses")
        };
        let number = id.trim_start_matches("home/");
        assert_eq!(refused.launch.as_str(), format!("request {number} ({why})"));
    }
}

/// Neutral words saying who makes a hold's move and how.
const WORDS: &str = "the user sends it on the landings card, row 3";

/// A hold: an act on the launch its `Of` names, holding its words and its
/// bound in seconds, under lease 1.
#[test]
fn a_hold_is_an_act_on_the_launch_it_names() {
    let state = State::new();
    state.main(&[
        (
            "requests.rec",
            &file(
                REQUESTS,
                &[
                    launch(12, Some("host-a"), "unit/a", CREW, "a", &[]),
                    act(
                        17,
                        "hold",
                        Some("host-a"),
                        "unit/a",
                        12,
                        &[("Words", WORDS), ("Bound", "28800")],
                    ),
                ],
            ),
        ),
        ("plan.rec", &plan(&["a"], &[])),
    ]);
    let (mut crew, _) = state.crew("host-a");
    let pulled = pull(&mut crew, &kept());
    assert_eq!(
        *want(&pulled, "home/17"),
        Want::Act(Act {
            id: Id::new("home/17"),
            launch: Id::new("home/12"),
            lease: 1,
            what: ActSort::Hold {
                words: WORDS.to_string(),
                bound_interval: 28800,
            },
        })
    );
}

/// A hold naming no words, no bound, or a bound of no whole seconds is
/// one the runner refuses, its words saying which.
#[test]
fn a_hold_naming_no_words_no_bound_or_a_bound_of_no_whole_seconds_is_refused() {
    let state = State::new();
    let hold = |n: u64, more: &[(&str, &str)]| act(n, "hold", Some("host-a"), "unit/a", 12, more);
    state.main(&[
        (
            "requests.rec",
            &file(
                REQUESTS,
                &[
                    launch(12, Some("host-a"), "unit/a", CREW, "a", &[]),
                    hold(18, &[("Bound", "60")]),
                    hold(19, &[("Words", WORDS)]),
                    hold(20, &[("Words", WORDS), ("Bound", "8h")]),
                ],
            ),
        ),
        ("plan.rec", &plan(&["a"], &[])),
    ]);
    let (mut crew, _) = state.crew("host-a");
    let pulled = pull(&mut crew, &kept());
    for (id, why) in [
        ("home/18", "it names no Words"),
        ("home/19", "it names no Bound"),
        (
            "home/20",
            "its Bound 8h, which is no whole number of seconds",
        ),
    ] {
        let Want::Act(refused) = want(&pulled, id) else {
            panic!("{id} is not one the runner refuses")
        };
        let number = id.trim_start_matches("home/");
        assert_eq!(refused.launch.as_str(), format!("request {number} ({why})"));
    }
}

#[test]
fn an_act_crew_does_not_write() {
    let state = State::new();
    let pause = common::rec(&[
        ("Request", "15"),
        ("Act", "pause"),
        ("Host", "host-a"),
        ("Work", "unit/a"),
        ("Of", "12"),
        ("Date", "2026-11-01T09:00:00Z"),
        ("By", "crew@host-a"),
    ]);
    let kit_pause = common::rec(&[
        ("Request", "16"),
        ("Act", "pause"),
        ("Work", "unit/a"),
        ("Of", "12"),
        ("Date", "2026-11-01T09:00:00Z"),
        ("By", "crew@host-a"),
    ]);
    state.main(&[
        (
            "requests.rec",
            &file(
                REQUESTS,
                &[
                    launch(12, Some("host-a"), "unit/a", CREW, "a", &[]),
                    pause,
                    kit_pause,
                ],
            ),
        ),
        ("plan.rec", &plan(&["a"], &[])),
    ]);
    let (mut crew, said) = state.crew("host-a");
    let pulled = pull(&mut crew, &kept());
    assert_eq!(ids(&pulled), ["home/12", "home/15"]);
    // The runner refuses an act on a launch that is no launch of its
    // own, its words naming that launch: here, what can't be read.
    let Want::Act(paused) = want(&pulled, "home/15") else {
        panic!("not an act")
    };
    assert_eq!(
        paused.launch.as_str(),
        "request 15 (its Act pause, which crew's implementation does not read)"
    );
    assert!(
        said.holds(&["home/16", "names no Host", "Act"]),
        "{:?}",
        said.lines()
    );
}

#[test]
fn a_hold_or_a_number_crew_does_not_write() {
    let state = State::new();
    state.main(&[
        (
            "requests.rec",
            &file(
                REQUESTS,
                &[
                    launch(1, Some("host-a"), "unit/a", CREW, "a", &[("Hold", "code")]),
                    launch(
                        2,
                        Some("host-a"),
                        "unit/b",
                        CREW,
                        "b",
                        &[("Priority", "high")],
                    ),
                    launch(3, Some("host-a"), "unit/c", CREW, "c", &[("After", "x")]),
                ],
            ),
        ),
        ("plan.rec", &plan(&["a", "b", "c"], &[])),
    ]);
    let (mut crew, _) = state.crew("host-a");
    let pulled = pull(&mut crew, &kept());
    let launch_of = |id: &str| match want(&pulled, id) {
        Want::Act(act) => act.launch.to_string(),
        other => panic!("not refused: {other:?}"),
    };
    assert_eq!(
        launch_of("home/1"),
        "request 1 (its Hold code, which crew's implementation does not read)"
    );
    assert_eq!(
        launch_of("home/2"),
        "request 2 (its Priority high, which is no whole number)"
    );
    assert_eq!(
        launch_of("home/3"),
        "request 3 (its After x, which is no whole number)"
    );
}

#[test]
fn a_record_with_no_request_number_is_left_out_and_named() {
    let state = State::new();
    let unnumbered = common::rec(&[
        ("Act", "launch"),
        ("Host", "host-a"),
        ("Work", "unit/a"),
        ("Date", "2026-11-01T09:00:00Z"),
        ("By", "crew@host-a"),
    ]);
    state.main(&[
        (
            "requests.rec",
            &file(
                REQUESTS,
                &[
                    unnumbered,
                    launch(2, Some("host-a"), "unit/a", CREW, "a", &[]),
                ],
            ),
        ),
        ("plan.rec", &plan(&["a"], &[])),
    ]);
    let (mut crew, said) = state.crew("host-a");
    assert_eq!(ids(&pull(&mut crew, &kept())), ["home/2"]);
    assert!(
        said.holds(&["home/main", "no whole Request number"]),
        "{:?}",
        said.lines()
    );
}

#[test]
fn a_file_missing_at_the_tip() {
    let state = State::new();
    state.main(&[
        (
            "requests.rec",
            &file(
                REQUESTS,
                &[launch(1, Some("host-a"), "fix/main/crew/x", CREW, "x", &[])],
            ),
        ),
        (
            "asks.rec",
            &file(
                common::ASKS,
                &[common::rec(&[
                    ("Id", "1"),
                    ("Role", "planner"),
                    ("From", "crew"),
                    ("What", "tell"),
                    ("At", "2026-11-01T09:00:00Z"),
                ])],
            ),
        ),
    ]);
    let (mut crew, _) = state.crew("host-a");
    // No roles.rec: no role's run; no plan.rec: a fix of main is no work
    // the plan holds, so it is given.
    assert_eq!(ids(&pull(&mut crew, &kept())), ["home/1"]);
}

/// One partition missing, over parts: `work`'s state repository holds no
/// `work/main`, and `home`'s part gives `home`'s requests while `work`'s
/// is unread, naming `work/main`, each saying through its own say.
#[test]
fn one_partition_missing() {
    let state = State::new();
    let home = state.make("example/home-state");
    state.make("example/work-state");
    commit_to(
        &home,
        "home/main",
        &[
            (
                "requests.rec",
                &file(
                    REQUESTS,
                    &[launch(1, Some("host-a"), "unit/a", CREW, "a", &[])],
                ),
            ),
            ("plan.rec", &plan(&["a"], &[])),
        ],
    );
    let (mut parts, saids) = state.parts(
        "host-a",
        &[
            ("home", "example/home-state"),
            ("work", "example/work-state"),
        ],
    );
    let none = Report::default();
    let pulled = parts[0]
        .plane
        .pull(&kept(), &none, Cause::Other)
        .expect("home's pull");
    assert_eq!(ids(&pulled), ["home/1"]);
    let unread = parts[1]
        .plane
        .pull(&kept(), &none, Cause::Other)
        .expect_err("work's pull unread");
    assert!(unread.0.contains("work/main"), "{unread}");
    let work = saids.of("work");
    assert!(
        work.holds(&["work/main", "example/work-state", "could not be read"]),
        "{:?}",
        work.lines()
    );
    let home = saids.of("home").lines();
    assert!(home.iter().all(|line| !line.contains("work")), "{home:?}");
}

/// No partition read, over parts: every part is unread, each naming its
/// own.
#[test]
fn no_partition_read() {
    let state = State::new();
    let (mut parts, _) = state.parts(
        "host-a",
        &[("home", "example/state"), ("work", "example/nowhere")],
    );
    for part in &mut parts {
        let unread = part
            .plane
            .pull(&kept(), &Report::default(), Cause::Other)
            .expect_err("an unread pull");
        let own = format!("{}/main", part.label);
        assert!(unread.0.contains(&own), "{unread}");
        let other = if part.label == "home" {
            "work/"
        } else {
            "home/"
        };
        assert!(!unread.0.contains(other), "{unread}");
    }
}

/// git's words on a state repository it cannot reach run over several
/// lines; crew's implementation says them, and gives them to the runner
/// to say, on one line, each of git's lines kept.
#[test]
fn a_state_repository_that_cannot_be_reached_is_named_on_one_line() {
    let state = State::new();
    let (mut crew, said) = state.crew_serving("host-a", &[("work", "example/nowhere")]);
    let unread = crew
        .pull(&kept(), &Report::default(), Cause::Other)
        .expect_err("an unread pull");
    assert!(!unread.0.contains('\n'), "{unread}");
    assert!(
        unread
            .0
            .contains("does not appear to be a git repository; "),
        "{unread}"
    );
    for line in said.lines() {
        assert!(!line.contains('\n'), "{line}");
    }
}

/// A state repository that takes every connection and never answers: a
/// listener on the loopback address of the test's own, which holds each
/// connection open on a thread of its own without a byte. Its address,
/// `http://127.0.0.1:<port>`.
fn silent() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a silent listener");
    let port = listener.local_addr().expect("its address").port();
    std::thread::spawn(move || {
        let mut held = Vec::new();
        for stream in listener.incoming().flatten() {
            held.push(stream);
        }
    });
    format!("http://127.0.0.1:{port}")
}

/// The longest a try of weir-branch's may take: weir-bounded's limit and
/// grace, and a margin for the machine
/// (weir-bounded-holds-the-familys-limit-for-a-call-to-a-remote).
const WEIRS_TRY: Duration = Duration::from_secs(30 + 2 + 8);

/// The words of weir-branch's fetch of `url`, stopped at weir-bounded's
/// limit, thirty seconds, which no caller of weir-branch shortens.
fn fetch_stopped(url: &str) -> String {
    stopped("git fetch", url)
}

/// The words of `call` of `url`, stopped at the same limit.
fn stopped(call: &str, url: &str) -> String {
    format!("{call} with {url} was still going after 30s, the most a try may take, and was stopped")
}

/// The files of a first write of host-a's branch.
fn first_texts() -> Texts {
    Texts {
        runner: write::runner_text("host-a", "boomdrive 0.0.0", "2026-11-01T09:00:00Z"),
        answers: write::answers_text(&BTreeMap::new()),
        places: write::places_text(&BTreeMap::new(), &BTreeMap::new()),
        repositories: write::repositories_text(&[]),
        drive: write::drive_text("home", &BTreeMap::new()),
        previews: None,
        unleased: None,
    }
}

/// A store of a state repository that takes every connection and never
/// answers, through a cache weir-branch makes, and its URL.
fn silent_store(state: &State) -> (Store, String) {
    let url = format!("{}/state.git", silent());
    let cache = state.root.join("cache.git");
    (state.store(cache, url.clone(), &Halt::default()), url)
}

/// A state repository that never answers the read: weir-branch's fetch of
/// `home`'s branches is stopped at weir-bounded's limit, and fails
/// naming `git fetch`, the state repository's URL and the limit
/// (no-try-of-a-git-call-to-a-remote-runs-past-thirty-seconds). It runs
/// the whole thirty seconds, beside the write's test.
#[test]
fn a_state_repository_that_never_answers_the_read() {
    let state = State::new();
    let (store, url) = silent_store(&state);

    let started = Instant::now();
    let failed = store.fetch("home").expect_err("a fetch stopped");
    let took = started.elapsed();

    assert!(took < WEIRS_TRY, "the read took {took:?}");
    assert!(failed.ends_with(&fetch_stopped(&url)), "{failed}");
}

/// A state repository that never answers a write: weir-branch's push of
/// the runner's branch is stopped at weir-bounded's limit, and the write
/// fails naming `git push`, the state repository's URL and the limit
/// (no-try-of-a-git-call-to-a-remote-runs-past-thirty-seconds).
#[test]
fn a_state_repository_that_never_answers_a_write() {
    let state = State::new();
    let (store, url) = silent_store(&state);

    let started = Instant::now();
    let failed = write::write(&store, "home", "host-a", None, &mut None, |_| {
        Ok(first_texts())
    })
    .expect_err("a write to a state repository that never answers");
    let took = started.elapsed();

    assert!(took < WEIRS_TRY, "the write took {took:?}");
    assert!(failed.ends_with(&stopped("git push", &url)), "{failed}");
}

/// Runs `call`, setting `halt` from a thread of the test's `after` into
/// it: what it gave, and how long it took.
fn halted_after<T>(halt: &Halt, after: Duration, call: impl FnOnce() -> T) -> (T, Duration) {
    let setter = halt.clone();
    let setting = std::thread::spawn(move || {
        std::thread::sleep(after);
        setter.halt();
    });
    let started = Instant::now();
    let given = call();
    let took = started.elapsed();
    setting.join().expect("the halt set");
    (given, took)
}

/// How long a halted try may take: weir-bounded's grace, and a margin for
/// the machine.
const HALTED_WITHIN: Duration = Duration::from_secs(5);

/// A store's branches carry its halt: a store's halt is never set when
/// made, and every branch it gives carries it
/// (no-try-of-a-git-call-to-a-remote-runs-past-thirty-seconds).
#[test]
fn a_stores_branches_carry_its_halt() {
    let state = State::new();
    let store = state.store(
        "cache.git".into(),
        "https://example.invalid/s.git".into(),
        &Halt::default(),
    );
    assert!(!store.halt.halted());
    assert_eq!(
        store.branch("home/main"),
        Branch::remote("home/main", &store.cache, &store.url).with_halt(store.halt.clone())
    );
}

/// A read in flight when the runner stops, and its words: weir-branch's
/// fetch of `home`'s branches, its store's halt set 300 ms in, fails well
/// before its limit with the halted words, naming no limit
/// (weir-bounded-holds-the-familys-limit-for-a-call-to-a-remote).
#[test]
fn a_read_halted_in_flight() {
    let state = State::new();
    let (store, url) = silent_store(&state);

    let (read, took) = halted_after(&store.halt, Duration::from_millis(300), || {
        store.fetch("home")
    });

    let failed = read.expect_err("a fetch halted");
    assert!(took < HALTED_WITHIN, "the read took {took:?}");
    assert!(
        failed.ends_with(&format!(
            "git fetch with {url} was stopped as its caller asked"
        )),
        "{failed}"
    );
    assert!(!failed.contains("30s"), "{failed}");
}

/// A write in flight when the runner stops, and its words: a write whose
/// push of the runner's branch is halted 300 ms in fails well before its
/// limit with the halted words
/// (weir-bounded-holds-the-familys-limit-for-a-call-to-a-remote).
#[test]
fn a_write_halted_in_flight() {
    let state = State::new();
    let (store, url) = silent_store(&state);

    let (written, took) = halted_after(&store.halt, Duration::from_millis(300), || {
        write::write(&store, "home", "host-a", None, &mut None, |_| {
            Ok(first_texts())
        })
    });

    let failed = written.expect_err("a write halted");
    assert!(took < HALTED_WITHIN, "the write took {took:?}");
    assert!(
        failed.ends_with(&format!(
            "git push with {url} was stopped as its caller asked"
        )),
        "{failed}"
    );
}

/// A pull after the runner's stop, and its words: a part given the
/// runner's halt already set, over a state repository whose `home/main`
/// holds a launch for this host, is unread with the halted words, and
/// writes no branch of the runner's
/// (no-try-of-a-git-call-to-a-remote-runs-past-thirty-seconds).
#[test]
fn a_pull_after_the_runners_stop_is_unread() {
    let state = State::new();
    state.main(&[
        (
            "requests.rec",
            &file(
                REQUESTS,
                &[launch(1, Some("host-a"), "unit/a", CREW, "a", &[])],
            ),
        ),
        ("plan.rec", &plan(&["a"], &[])),
    ]);
    let halt = Halt::default();
    halt.halt();
    let (mut parts, _) = state.parts_halted_by("host-a", &[("home", "example/home-state")], &halt);

    let unread = parts[0]
        .plane
        .pull(&kept(), &Report::default(), Cause::Other)
        .expect_err("a pull after the runner's stop");

    assert!(
        unread.0.contains("was stopped as its caller asked"),
        "{unread}"
    );
    assert_eq!(state.tip("home/runner/host-a"), None);
}

#[test]
fn a_partition_read_again_once_it_can_be() {
    let state = State::new();
    let (mut crew, said) = state.crew("host-a");
    assert!(crew
        .pull(&kept(), &Report::default(), Cause::Other)
        .is_err());
    state.main(&[
        (
            "requests.rec",
            &file(
                REQUESTS,
                &[launch(1, Some("host-a"), "unit/a", CREW, "a", &[])],
            ),
        ),
        ("plan.rec", &plan(&["a"], &[])),
    ]);
    assert_eq!(ids(&pull(&mut crew, &kept())), ["home/1"]);
    assert_eq!(said.lines().len(), 1, "{:?}", said.lines());
}

/// `home/main` holding a launch for `host-a` of unit `a` for each of
/// `numbers`.
fn launches_for_host_a(state: &State, numbers: &[u64]) {
    let requests: Vec<String> = numbers
        .iter()
        .map(|n| launch(*n, Some("host-a"), "unit/a", CREW, "a", &[]))
        .collect();
    state.main(&[
        ("requests.rec", &file(REQUESTS, &requests)),
        ("plan.rec", &plan(&["a"], &[])),
    ]);
}

/// A runner's branch deleted: `host-b` answers launch 20, so host-a's pass
/// gives nothing for it, and once `host-b`'s branch is deleted from the
/// state repository the timer's next pass reads no answer of its, and
/// claims 20.
#[test]
fn a_runners_branch_deleted_is_read_no_more() {
    let state = State::new();
    state.main(&[
        (
            "requests.rec",
            &file(REQUESTS, &[launch(20, None, "unit/a", CREW, "a", &[])]),
        ),
        ("plan.rec", &plan(&["a"], &[])),
    ]);
    let claim = write::claim(20, "host-b", "2026-11-01T09:30:00Z");
    state.commit(
        "home/runner/host-b",
        &[
            (
                "runner.rec",
                &write::runner_text("host-b", "boomdrive 0.0.0", "2026-11-01T09:00:00Z"),
            ),
            (
                "answers.rec",
                &write::answers_text(&BTreeMap::from([(20, claim)])),
            ),
        ],
    );
    let (mut crew, said) = state.crew("host-a");
    assert!(pull(&mut crew, &kept()).wants.is_empty());
    assert_eq!(state.tip("home/runner/host-a"), None, "20 is host-b's");

    let deleted = ["update-ref", "-d", "refs/heads/home/runner/host-b"];
    git(&state.bare(), &deleted, None);

    assert_eq!(ids(&pull_checked(&mut crew, &kept())), ["home/20"]);
    assert!(said.holds(&["claims 20"]), "{:?}", said.lines());
}

/// A request written since the last fetch: launch 13, written after the
/// timer's pass, is given by no pass that a change makes, and by the
/// timer's next.
#[test]
fn a_request_written_since_the_last_fetch() {
    let state = State::new();
    launches_for_host_a(&state, &[12]);
    let (mut crew, _) = state.crew("host-a");
    assert_eq!(ids(&pull(&mut crew, &kept())), ["home/12"]);

    launches_for_host_a(&state, &[12, 13]);

    assert_eq!(ids(&pull_woken(&mut crew, &kept())), ["home/12"]);
    assert_eq!(ids(&pull(&mut crew, &kept())), ["home/12", "home/13"]);
}

/// Changes heard while the state repository cannot be reached: the timer's
/// pass fails to fetch, the two passes that changes make after it are
/// unread with its words and start no process, and the timer's next pass
/// fetches and gives this host's requests. So it is with a state
/// repository that holds no `home/main`.
#[test]
fn changes_heard_while_the_state_repository_cannot_be_reached() {
    let calls = Calls::counted();
    let state = State::new();
    launches_for_host_a(&state, &[12]);
    let (mut crew, said) = state.crew("host-a");
    assert_eq!(ids(&pull(&mut crew, &kept())), ["home/12"]);
    let none = Report::default();
    let (bare, away) = (state.bare(), state.root.join("away.git"));
    let unread = |crew: &mut boomdrive_crew::Crew| {
        let failed = crew
            .pull(&kept(), &none, Cause::Other)
            .expect_err("the timer's pass unread");
        let lines = said.lines().len();
        calls.read();
        for _ in 0..2 {
            let woken = crew
                .pull(&kept(), &none, Cause::Change)
                .expect_err("a woken pass unread");
            assert_eq!(woken, failed);
        }
        assert_eq!(calls.read(), [] as [String; 0]);
        assert_eq!(said.lines().len(), lines, "said once: {:?}", said.lines());
    };

    std::fs::rename(&bare, &away).expect("the state repository out of reach");
    unread(&mut crew);
    std::fs::rename(&away, &bare).expect("the state repository in reach");
    calls.read();
    assert_eq!(ids(&pull(&mut crew, &kept())), ["home/12"]);
    assert_eq!(count(&calls.read(), "git fetch"), 1);

    let tip = state.tip("home/main").expect("home/main's tip");
    git(&bare, &["update-ref", "-d", "refs/heads/home/main"], None);
    unread(&mut crew);
    git(&bare, &["update-ref", "refs/heads/home/main", &tip], None);
    assert_eq!(ids(&pull(&mut crew, &kept())), ["home/12"]);
}

#[test]
fn a_repo_by_its_name_alone_on_a_request_naming_this_host() {
    let state = State::new();
    state.main(&[
        (
            "requests.rec",
            &file(
                REQUESTS,
                &[
                    launch(1, Some("host-a"), "unit/a", "crew", "a", &[]),
                    launch(2, Some("host-a"), "unit/b", "agentplot/sluice", "b", &[]),
                ],
            ),
        ),
        ("plan.rec", &plan(&["a", "b"], &[])),
    ]);
    let (mut crew, _) = state.crew("host-a");
    let pulled = pull(&mut crew, &kept());
    let repository = |id: &str| match want(&pulled, id) {
        Want::Offer(offer) => offer.launch.repository.clone(),
        other => panic!("not an offer: {other:?}"),
    };
    assert_eq!(repository("home/1"), CREW);
    // A request naming this host for a repository it does not keep is the
    // runner's to refuse.
    assert_eq!(repository("home/2"), "agentplot/sluice");
}

#[test]
fn a_kits_launch_naming_no_stream() {
    let state = State::new();
    state.main(&[
        (
            "requests.rec",
            &file(REQUESTS, &[launch(20, None, "unit/a", CREW, "a", &[])]),
        ),
        ("plan.rec", &plan(&["a"], &[])),
    ]);
    let (mut crew, _) = state.crew("host-a");
    let pulled = pull_checked(&mut crew, &kept());
    let Want::Offer(offer) = want(&pulled, "home/20") else {
        panic!("not an offer")
    };
    assert_eq!(offer.launch.stream, None);
    assert_eq!(offer.launch.repository, CREW);
}

/// `example/state` on the scratch forge, its `home/main` and `work/main`
/// each holding a launch request for `host-a`, numbered 1, of a unit the
/// partition's plan holds.
fn two_drives(state: &State) -> std::path::PathBuf {
    let bare = state.make("example/state");
    for label in ["home", "work"] {
        commit_to(
            &bare,
            &format!("{label}/main"),
            &[
                (
                    "requests.rec",
                    &file(
                        REQUESTS,
                        &[launch(1, Some("host-a"), "unit/a", CREW, label, &[])],
                    ),
                ),
                ("plan.rec", &plan(&["a"], &[])),
            ],
        );
    }
    bare
}

/// Every ref the bare cache at `cache` holds.
fn refs_of(cache: &Path) -> String {
    git(cache, &["for-each-ref", "--format=%(refname)"], None)
}

/// Two partitions of one state repository: each partition reads through a
/// bare cache of its own, and neither writes in the other's.
#[test]
fn two_partitions_of_one_state_repository() {
    let state = State::new();
    two_drives(&state);
    let (mut crew, _) = state.crew_serving(
        "host-a",
        &[("home", "example/state"), ("work", "example/state")],
    );
    assert_eq!(ids(&pull(&mut crew, &kept())), ["home/1", "work/1"]);
    let caches = state.root.join("data-host-a/control/crew/example");
    let (home, work) = (caches.join("state/home.git"), caches.join("state/work.git"));
    assert!(home.is_dir() && work.is_dir());
    assert!(!caches.join("state.git").exists());
    let (home_refs, work_refs) = (refs_of(&home), refs_of(&work));
    assert!(home_refs.contains("home/main"), "{home_refs}");
    assert!(!home_refs.contains("work/"), "{home_refs}");
    assert!(work_refs.contains("work/main"), "{work_refs}");
    assert!(!work_refs.contains("home/"), "{work_refs}");
}

/// The shared cache of a release before: opened with the cache a release
/// before shared among `example/state`'s partitions there, crew's
/// implementation removes it, one line names it, and each partition's
/// pull fetches into its own cache.
#[test]
fn the_shared_cache_of_a_release_before() {
    let state = State::new();
    two_drives(&state);
    let caches = state.root.join("data-host-a/control/crew/example");
    let shared = caches.join("state.git");
    std::fs::create_dir_all(&shared).unwrap();
    git(&shared, &["init", "--quiet", "--bare"], None);
    let (mut crew, said) = state.crew_serving(
        "host-a",
        &[("home", "example/state"), ("work", "example/state")],
    );
    assert!(!shared.exists());
    let lines = said.lines();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(
        lines[0].starts_with(&format!("crew: removed {}, ", shared.display())),
        "{lines:?}"
    );
    assert_eq!(ids(&pull(&mut crew, &kept())), ["home/1", "work/1"]);
    assert!(caches.join("state/home.git").is_dir());
    assert!(caches.join("state/work.git").is_dir());
    assert!(!shared.exists());
}

/// crew's partitions as parts: a table naming `home` and `work` opens two
/// parts, `home` then `work`, each pulling its own partition alone.
#[test]
fn crews_partitions_as_parts() {
    let state = State::new();
    two_drives(&state);
    let (mut parts, _) = state.parts(
        "host-a",
        &[("home", "example/state"), ("work", "example/state")],
    );
    let labels: Vec<&str> = parts.iter().map(|part| part.label.as_str()).collect();
    assert_eq!(labels, ["home", "work"]);
    let none = Report::default();
    for part in &mut parts {
        let pulled = part
            .plane
            .pull(&kept(), &none, Cause::Other)
            .expect("a pull");
        assert_eq!(ids(&pulled), [format!("{}/1", part.label)]);
    }
}

/// crew's ids by partition: each part owns its own launch numbered 1, and
/// not the other's.
#[test]
fn crews_ids_by_partition() {
    let state = State::new();
    two_drives(&state);
    let (parts, _) = state.parts(
        "host-a",
        &[("home", "example/state"), ("work", "example/state")],
    );
    let (home, work) = (&parts[0].plane, &parts[1].plane);
    let (home_1, work_1) = (Id::new("home/1"), Id::new("work/1"));
    assert!(home.owns(&home_1) && !home.owns(&work_1));
    assert!(work.owns(&work_1) && !work.owns(&home_1));
}

/// One partition missing at a report, over parts: `work`'s state
/// repository holds no `work/main`, and `home`'s unit `u` is tidied and
/// gone from its plan. `home`'s part writes `home/runner/host-a`, its
/// let-go naming `u`'s launch, and `work`'s part's report is unsent,
/// naming `work/runner/host-a`.
#[test]
fn one_partition_missing_at_a_report() {
    let state = State::new();
    let home = state.make("example/home-state");
    state.make("example/work-state");
    commit_to(
        &home,
        "home/main",
        &[
            (
                "requests.rec",
                &file(
                    REQUESTS,
                    &[
                        launch(12, Some("host-a"), "unit/u", CREW, "u", &[]),
                        act(
                            13,
                            "priority",
                            Some("host-a"),
                            "unit/u",
                            12,
                            &[("Priority", "4")],
                        ),
                    ],
                ),
            ),
            ("plan.rec", &plan(&[], &["b"])),
        ],
    );
    let (mut parts, _) = state.parts(
        "host-a",
        &[
            ("home", "example/home-state"),
            ("work", "example/work-state"),
        ],
    );
    let report = tidied("home");
    parts[0]
        .plane
        .pull(&kept(), &report, Cause::Other)
        .expect("home's pull");
    let reported = parts[0].plane.report(&report).expect("home's report");
    let let_go: Vec<String> = reported.let_go.iter().map(Id::to_string).collect();
    assert_eq!(let_go, ["home/12", "home/13"]);
    assert!(common::tip_of(&home, "home/runner/host-a").is_some());
    let none = Report::default();
    parts[1]
        .plane
        .pull(&kept(), &none, Cause::Other)
        .expect_err("work's pull unread");
    let unsent = parts[1]
        .plane
        .report(&none)
        .expect_err("work's report unsent");
    assert!(unsent.0.contains("work/runner/host-a"), "{unsent}");
}

/// The runner's report of partition `label`'s launch 12, at a place Flume
/// lists no more, and its priority 13 done.
fn tidied(label: &str) -> Report {
    let at = |text: &str| boomdrive_control::At::parse(text).unwrap();
    let launch = Id::new(format!("{label}/12"));
    let mut report = Report::default();
    report.launches.insert(
        launch.clone(),
        boomdrive_control::Launched {
            lease: Lease {
                number: 1,
                expires: None,
            },
            repository: None,
            answer: boomdrive_control::Answer {
                outcome: boomdrive_control::Outcome::Launched,
                place_dir: Some("/places/change--u".to_string()),
                words: None,
                at: at("2026-11-01T10:00:00Z"),
            },
            status: Some(boomdrive_control::Carried {
                text: r#"{"status":{"places":[{"place":"/places/change--u","phase":"live"}],"host":{}}}"#
                    .to_string(),
                at: at("2026-11-01T10:01:00Z"),
                listed: false,
            }),
            entry: None,
            entry_refused: None,
        },
    );
    report.acts.insert(
        Id::new(format!("{label}/13")),
        boomdrive_control::Acted {
            launch,
            lease: 1,
            outcome: boomdrive_control::Outcome::Done,
            words: None,
            at: at("2026-11-01T10:02:00Z"),
        },
    );
    report
}

/// `home/main` holding `requests` and a plan of the unit `u`.
fn with_requests(state: &State, requests: &[String]) {
    with_requests_and_plan(state, requests, &plan(&["u"], &[]));
}

/// `home/main` holding `requests` and `plan_rec` as its plan.
fn with_requests_and_plan(state: &State, requests: &[String], plan_rec: &str) {
    state.main(&[
        ("requests.rec", &file(REQUESTS, requests)),
        ("plan.rec", plan_rec),
    ]);
}

/// The runner's report holding preview `home/30` of `R1` brought up,
/// answered `done`, its status listed where `listed`.
fn brought_up(listed: bool) -> Report {
    let at = |text: &str| At::parse(text).unwrap();
    let mut report = Report::default();
    report.previews.insert(
        Id::new("home/30"),
        boomdrive_control::Previewed {
            lease: LEASE,
            repository: CREW.to_string(),
            revision: "R1".to_string(),
            done: false,
            outcome: Outcome::Done,
            text: Some(r#"{"name":"preview/r1","state":"starting"}"#.to_string()),
            words: None,
            status: listed.then(|| boomdrive_control::Carried {
                text: r#"{"name":"preview/r1","state":"up"}"#.to_string(),
                at: at("2026-11-01T10:06:00Z"),
                listed: true,
            }),
            at: at("2026-11-01T10:05:00Z"),
        },
    );
    report
}

/// A preview: given as the runner's want to bring up the repository's
/// branch at its revision, under the lease.
#[test]
fn a_preview() {
    let state = State::new();
    with_requests(
        &state,
        &[preview(
            30,
            Some("host-a"),
            "unit/u",
            "crew",
            "main",
            "R1",
            false,
        )],
    );
    let (mut crew, _) = state.crew("host-a");
    let pulled = pull(&mut crew, &kept());
    assert_eq!(
        want(&pulled, "home/30"),
        &Want::Preview(Preview {
            id: Id::new("home/30"),
            lease: LEASE,
            repository: CREW.to_string(),
            branch: "main".to_string(),
            revision: "R1".to_string(),
            done: false,
        })
    );
}

/// A preview marked done: given while the runner holds the bring-up it
/// puts away.
#[test]
fn a_preview_marked_done() {
    let state = State::new();
    with_requests(
        &state,
        &[
            preview(30, Some("host-a"), "unit/u", "crew", "main", "R1", false),
            preview(31, Some("host-a"), "unit/u", "crew", "main", "R1", true),
        ],
    );
    let (mut crew, _) = state.crew("host-a");
    let pulled = crew
        .pull(&kept(), &brought_up(false), Cause::Other)
        .expect("a pull");
    assert_eq!(ids(&pulled), ["home/30", "home/31"]);
    let Want::Preview(done) = want(&pulled, "home/31") else {
        panic!("not a preview")
    };
    assert!(done.done);
    assert_eq!(
        (
            done.repository.as_str(),
            done.branch.as_str(),
            done.revision.as_str()
        ),
        (CREW, "main", "R1")
    );
}

/// A preview and its done the runner does not hold: crew put the preview
/// away before the runner answered it, so neither is given.
#[test]
fn a_preview_and_its_done_the_runner_does_not_hold() {
    let state = State::new();
    with_requests(
        &state,
        &[
            preview(30, Some("host-a"), "unit/u", "crew", "main", "R1", false),
            preview(31, Some("host-a"), "unit/u", "crew", "main", "R1", true),
        ],
    );
    let (mut crew, _) = state.crew("host-a");
    let pulled = pull(&mut crew, &kept());
    assert!(pulled.wants.is_empty(), "{:?}", ids(&pulled));
}

/// A done of a landed bolt's preview: the done is given though the bolt
/// has left the plan, while the runner holds the bring-up it puts away.
#[test]
fn a_done_of_a_landed_bolts_preview() {
    let state = State::new();
    with_requests_and_plan(
        &state,
        &[
            preview(30, Some("host-a"), "bolt/y", "crew", "main", "R1", false),
            preview(31, Some("host-a"), "bolt/y", "crew", "main", "R1", true),
        ],
        &plan(&[], &[]),
    );
    let (mut crew, _) = state.crew("host-a");
    let pulled = crew
        .pull(&kept(), &brought_up(true), Cause::Other)
        .expect("a pull");
    assert_eq!(ids(&pulled), ["home/30", "home/31"]);
    let Want::Preview(done) = want(&pulled, "home/31") else {
        panic!("not a preview")
    };
    assert!(done.done);
}

/// A done written before a later bring-up: the done is no longer crew's
/// newest of its repository and revision, so it is not given, and would
/// not put the later bring-up away.
#[test]
fn a_done_of_a_preview_written_before_a_later_bring_up() {
    let state = State::new();
    with_requests(
        &state,
        &[
            preview(30, Some("host-a"), "unit/u", "crew", "main", "R1", false),
            preview(31, Some("host-a"), "unit/u", "crew", "main", "R1", true),
            preview(32, Some("host-a"), "unit/u", "crew", "main", "R1", false),
        ],
    );
    let (mut crew, _) = state.crew("host-a");
    let pulled = crew
        .pull(&kept(), &brought_up(false), Cause::Other)
        .expect("a pull");
    assert_eq!(ids(&pulled), ["home/30", "home/32"]);
}

/// A preview of a bolt gone from the plan, which the runner does not
/// hold, is not given.
#[test]
fn a_preview_of_a_bolt_gone_that_the_runner_does_not_hold() {
    let state = State::new();
    with_requests_and_plan(
        &state,
        &[preview(
            30,
            Some("host-a"),
            "bolt/y",
            "crew",
            "main",
            "R1",
            false,
        )],
        &plan(&[], &[]),
    );
    let (mut crew, _) = state.crew("host-a");
    let pulled = pull(&mut crew, &kept());
    assert!(pulled.wants.is_empty(), "{:?}", ids(&pulled));
}

/// A preview with no revision: given as one the runner refuses, its words
/// naming `Revision`; and one whose `Done` is no yes or no likewise.
#[test]
fn a_preview_with_no_revision() {
    let state = State::new();
    let no_revision = common::rec(&[
        ("Request", "32"),
        ("Act", "preview"),
        ("Host", "host-a"),
        ("Work", "unit/u"),
        ("Repo", "crew"),
        ("Branch", "main"),
        ("Date", "2026-11-01T09:00:00Z"),
        ("By", "crew@host-a"),
    ]);
    let done_maybe = preview(34, Some("host-a"), "unit/u", "crew", "main", "R1", false)
        .replace("Date:", "Done: maybe\nDate:");
    with_requests(&state, &[no_revision, done_maybe]);
    let (mut crew, _) = state.crew("host-a");
    let pulled = pull(&mut crew, &kept());
    let Want::Act(refused) = want(&pulled, "home/32") else {
        panic!("not one the runner refuses")
    };
    assert_eq!(refused.launch.as_str(), "request 32 (it names no Revision)");
    let Want::Act(refused) = want(&pulled, "home/34") else {
        panic!("not one the runner refuses")
    };
    assert_eq!(
        refused.launch.as_str(),
        "request 34 (its Done maybe, which is no yes or no)"
    );
}

/// A preview naming no host is given nothing and answered nothing, and
/// one line says so.
#[test]
fn a_preview_naming_no_host() {
    let state = State::new();
    with_requests(
        &state,
        &[preview(33, None, "unit/u", CREW, "main", "R1", false)],
    );
    let (mut crew, said) = state.crew("host-a");
    let pulled = pull(&mut crew, &kept());
    assert!(pulled.wants.is_empty(), "{:?}", ids(&pulled));
    crew.report(&Report::default()).expect("a report");
    let answers = state
        .file("home/runner/host-a", "answers.rec")
        .unwrap_or_default();
    assert!(!answers.contains("Request: 33"), "{answers}");
    assert!(
        said.lines().contains(
            &"crew: home/33: a preview names no Host, so no runner brings it up: \
              it is given nothing"
                .to_string()
        ),
        "{:?}",
        said.lines()
    );
}
