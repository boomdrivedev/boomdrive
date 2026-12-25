//! A bolt is a launch, and it is landed on a land: a launch of a kind
//! that lands with no stages, as a bolt's base place is, is taken as any
//! launch, counted against its stream's room within its pass and launched
//! as one `flume launch`, and its units after it on its branch; its send
//! is its control plane's land, carried out as any land, by Flume's own
//! retry naming the submission, whose answer is Flume's
//! (a-land-is-flumes-retry-of-the-places-submission). The runner reads no
//! kind and asks no tool for a branch. A sourced kind, as a plugin gives
//! it, goes to Flume whole, its source and version with it, and a launch
//! on the branch Flume names for its place waits for it as a unit waits
//! for its bolt. It runs over the fake Flume and the stub `flume` and
//! `sluice`, with the neutral kinds `bolt` and `change`.

mod fakes;

use boomdrive::flume::Cli;
use boomdrive::hands;
use boomdrive_control::fake::Fake;
use boomdrive_control::{ActSort, Cause, Id, Offer, Outcome, Want};
use fakes::{act, offer, printed, Bench, Stub, PART};
use serde_json::{json, Value};
use std::fs;

/// The repository the bolt is in.
const CREW: &str = "example/crew";

/// The bolt's launch.
const BOLT: &str = "home/bolt/3";

/// Its unit's launch.
const UNIT: &str = "home/14";

/// The place the bolt stands at, `P`.
const P: &str = "/places/bolt--x";

/// A launch `id` of kind `kind` named `name` in [`CREW`] on `base`, in
/// the stream `home`.
fn launch(id: &str, kind: &str, name: &str, base: &str) -> Offer {
    let mut offer = offer(id, name);
    offer.launch.repository = CREW.to_string();
    offer.launch.kind = kind.to_string();
    offer.launch.base = Some(base.to_string());
    offer.launch.stream = Some("home".to_string());
    offer
}

/// The bolt `home/bolt/3`, of kind `bolt` named `x` on `main`.
fn bolt() -> Want {
    Want::Offer(launch(BOLT, "bolt", "x", "main"))
}

/// Its unit `home/14`, of kind `change` named `a` on `bolt/x`.
fn unit() -> Want {
    Want::Offer(launch(UNIT, "change", "a", "bolt/x"))
}

/// The bolt's send: a land of its launch
/// (a-land-is-flumes-retry-of-the-places-submission).
fn send() -> Want {
    act(&format!("{BOLT}/send"), BOLT, ActSort::Land)
}

/// A host part with no bound of its own and the stream `home`, whose
/// room is `room` and whose queue is empty.
fn host(room: i64) -> Value {
    json!({
        "running": 0, "bound": null, "room": null, "queue": [],
        "streams": [
            { "name": "home", "priority": 0, "running": 0, "bound": room, "room": room, "queue": [] }
        ],
        "pools": [], "addresses": [], "bases": [], "terminal_kept": false
    })
}

/// A bench keeping [`CREW`] with its clone's container made.
fn keeping_crew() -> Bench {
    let bench = Bench::new();
    let container = bench.container(CREW);
    fs::create_dir_all(&container).expect("the clone's container");
    bench.clones.ready(CREW, &container);
    bench
}

/// A stub `flume` whose listing holds `places` on [`host`] with a room
/// of `room`.
fn stub(places: Value, room: i64) -> Stub {
    let stub = Stub::new();
    let listing = json!({ "status": { "places": places, "host": host(room) } });
    stub.answers_text("status", &printed(&listing), 0);
    stub
}

/// `words` as a call's arguments.
fn argv(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| word.to_string()).collect()
}

/// The answer the report file holds for launch `id`, where it holds one.
fn outcome(bench: &Bench, id: &str) -> Option<Outcome> {
    let report = bench.report();
    let launched = report.launches.get(&Id::new(id))?;
    Some(launched.answer.outcome)
}

/// A bolt and its unit, the unit waiting for its bolt's launch: the
/// unit's launch runs once the bolt's has returned.
#[test]
fn a_bolt_and_its_unit() {
    let bench = keeping_crew();
    let stub = stub(json!([]), 2);
    stub.answers("launch", "launch.json", 0);
    let mut plane = Fake::holding(vec![bolt(), unit()]);
    let (passed, lines) = bench.pass_over(&Cli::new(stub.program(), bench.run()), &mut plane);
    assert!(passed.reported, "{lines:?}");
    let container = bench.container(CREW).display().to_string();
    let launches: Vec<Vec<String>> = stub
        .calls()
        .into_iter()
        .filter(|call| call[1] == "launch")
        .collect();
    assert_eq!(
        launches,
        [
            argv(&[
                "--json",
                "launch",
                "--repository",
                &container,
                "--kind",
                "bolt",
                "--name",
                "x",
                "--drive",
                "local",
                "--base",
                "main",
                "--stream",
                "home",
                "--mark",
                "boomdrive:home/bolt/3",
            ]),
            argv(&[
                "--json",
                "launch",
                "--repository",
                &container,
                "--kind",
                "change",
                "--name",
                "a",
                "--drive",
                "local",
                "--base",
                "bolt/x",
                "--stream",
                "home",
                "--mark",
                "boomdrive:home/14",
            ]),
        ]
    );
    assert_eq!(outcome(&bench, BOLT), Some(Outcome::Launched));
    assert_eq!(outcome(&bench, UNIT), Some(Outcome::Launched));
    assert!(
        bench.sluice.calls().is_empty(),
        "{:?}",
        bench.sluice.calls()
    );
}

/// A sourced kind's launch, `boomdrive-alpha/change@1`, named `a`.
const SOURCED: &str = "home/15";

/// The branch Flume names for the place of [`SOURCED`]'s launch,
/// `<the kind's branch prefix>/<the launch's name>`: boomdrivedev/flume,
/// main at d0d0b718, crates/flume-core/src/launch.rs:1079. The prefix is
/// the `branch` the kind's declaration gives, else the kind's own name with
/// no source and no version (boomdrivedev/weir at d9d6029,
/// crates/weir-kinds/src/kinds.rs:446, `read_branch`). boomdrive-alpha's
/// change kind is change@11's statechart
/// (boomdrive-alphas-change-kind-is-change-11s-statechart-with-plugin-openspecs-change-reader),
/// whose declaration gives `branch = "change"`: flume's
/// crates/flume/src/profiles/kinds/weir/own/change@11/kind.toml:43.
const SOURCED_BRANCH: &str = "change/a";

/// A sourced kind goes to Flume whole, and the branch the runner reads for
/// its place is the one Flume names: a launch based on that branch, of the
/// neutral kind `change`, is not started while the sourced kind's launch is
/// in flight, though the stream has room for both, and is started at the
/// next pass, once the launch is made and Flume lists its place on that
/// branch.
#[test]
fn a_sourced_kind_and_the_launch_on_its_branch() {
    let bench = keeping_crew();
    let stub = stub(json!([]), 2);
    let place = json!({
        "place": "/places/change--a",
        "kind": "change",
        "version": 1,
        "declared": "host",
        "identity": "boomdrive-alpha/change@1",
        "name": "a",
        "branch": SOURCED_BRANCH,
        "base": "main",
        "mark": "boomdrive:home/15",
        "lands": true,
        "phase": "live",
        "stages": [],
        "stream": { "name": "home", "from": "launch" }
    });
    let launched = json!({ "launched": { "place": place } });
    stub.answers_text("launch", &printed(&launched), 0);
    let listing = json!({ "status": { "places": [place], "host": host(2) } });
    stub.answers_once_launched("status", &printed(&listing));
    let mut plane = Fake::holding(vec![
        Want::Offer(launch(SOURCED, "boomdrive-alpha/change@1", "a", "main")),
        Want::Offer(launch("home/16", "change", "b", SOURCED_BRANCH)),
    ]);

    let flume = Cli::new(stub.program(), bench.run());
    let control_dir = bench.control_dir();
    let carrier = bench.carrier(PART, &flume, &bench.sluice, &control_dir);
    let mut lines = Vec::new();
    // The launches in flight after each of two passes that wait on none.
    // An answer is taken only as a pass begins or by `finish`, so a launch
    // the pass started is in flight at its end.
    let mut flying: Vec<Vec<String>> = Vec::new();
    hands::carried(
        &flume,
        &bench.sluice,
        &bench.locks,
        &|| {},
        bench.pause(),
        |underway| {
            for _ in 0..2 {
                carrier.carry_pass(&mut plane, underway, Cause::Other, &mut |line| {
                    lines.push(line)
                });
                let marks = underway.launches().into_iter().map(|(_, mark)| mark);
                flying.push(marks.collect());
                carrier.finish(&mut plane, underway, &mut |line| lines.push(line));
            }
        },
    );
    assert_eq!(
        flying,
        [["boomdrive:home/15"], ["boomdrive:home/16"]],
        "{lines:?}"
    );

    let container = bench.container(CREW).display().to_string();
    let launches: Vec<Vec<String>> = stub
        .calls()
        .into_iter()
        .filter(|call| call[1] == "launch")
        .collect();
    let given = |kind: &str, name: &str, base: &str, mark: &str| {
        argv(&[
            "--json",
            "launch",
            "--repository",
            &container,
            "--kind",
            kind,
            "--name",
            name,
            "--drive",
            "local",
            "--base",
            base,
            "--stream",
            "home",
            "--mark",
            mark,
        ])
    };
    assert_eq!(
        launches,
        [
            given("boomdrive-alpha/change@1", "a", "main", "boomdrive:home/15"),
            given("change", "b", SOURCED_BRANCH, "boomdrive:home/16"),
        ]
    );
    assert_eq!(outcome(&bench, SOURCED), Some(Outcome::Launched));
}

/// A bolt counts against its stream's room within its pass: the next
/// pass's listing gives `home` a room of 1 again, as Flume gives it with
/// the base place taking none.
#[test]
fn a_bolt_counts_against_its_streams_room_within_its_pass() {
    let bench = keeping_crew();
    bench.flume.host(host(1));
    let mut plane = Fake::holding(vec![bolt(), unit()]);
    let (passed, lines) = bench.pass(&mut plane);
    assert!(passed.reported, "{lines:?}");
    let launched: Vec<String> = bench
        .flume
        .launches()
        .into_iter()
        .map(|args| args.name)
        .collect();
    assert_eq!(launched, ["x"]);
    assert_eq!(outcome(&bench, BOLT), Some(Outcome::Launched));
    assert_eq!(outcome(&bench, UNIT), None, "the unit is left unanswered");

    bench.flume.host(host(1));
    bench.pass(&mut plane);
    let launches = bench.flume.launches();
    assert_eq!(launches.len(), 2, "{launches:?}");
    assert_eq!(launches[1].name, "a");
    assert_eq!(launches[1].base.as_deref(), Some("bolt/x"));
    assert_eq!(launches[1].stream.as_deref(), Some("home"));
    assert_eq!(outcome(&bench, UNIT), Some(Outcome::Launched));
    assert!(
        bench.sluice.calls().is_empty(),
        "{:?}",
        bench.sluice.calls()
    );
}

/// The bolt's place `P`, live, as Flume lists it, marked for its launch.
fn bolt_at_p() -> Value {
    json!([{
        "place": P,
        "kind": "bolt",
        "name": "x",
        "branch": "bolt/x",
        "base": "main",
        "mark": "boomdrive:home/bolt/3",
        "lands": true,
        "phase": "live",
        "stages": [],
        "stream": { "name": "home", "from": "launch" }
    }])
}

/// A pass over `stub` holding the bolt at `P` and its send, and what the
/// report file holds of the send, with the lines the pass said.
fn sending(stub: &Stub) -> (Bench, Outcome, Option<String>, Vec<String>) {
    let bench = keeping_crew();
    let mut plane = Fake::holding(vec![bolt(), send()]);
    let (_, lines) = bench.pass_over(&Cli::new(stub.program(), bench.run()), &mut plane);
    let acted = bench.report().acts[&Id::new(format!("{BOLT}/send"))].clone();
    (bench, acted.outcome, acted.words, lines)
}

/// A bolt's send: the land is one `flume retry <place> --submission`,
/// done and said in one line; the place is found by its mark, so nothing
/// is launched, and sluice is asked nothing.
#[test]
fn a_bolts_send() {
    let stub = stub(bolt_at_p(), 2);
    stub.answers("retry", "retry.json", 0);
    let (bench, outcome, words, lines) = sending(&stub);
    let retries: Vec<Vec<String>> = stub
        .calls()
        .into_iter()
        .filter(|call| call[1] == "retry")
        .collect();
    assert_eq!(retries, [argv(&["--json", "retry", P, "--submission"])]);
    assert_eq!((outcome, words), (Outcome::Done, None));
    assert!(
        lines.contains(&format!("{BOLT}/send: land of {BOLT} at {P}: done")),
        "{lines:?}"
    );
    assert!(stub.call_of("launch").is_none(), "found by its mark");
    assert!(
        bench.sluice.calls().is_empty(),
        "{:?}",
        bench.sluice.calls()
    );
}

/// A send Flume refuses: the land is refused in Flume's words, said in
/// one line, and sluice is asked nothing.
#[test]
fn a_send_flume_refuses() {
    let stub = stub(bolt_at_p(), 2);
    let reason = "the places on bolt/x are live: Q";
    let refused = json!({ "refused": { "refusal": { "reason": reason } } });
    stub.answers_text("retry", &printed(&refused), 1);
    let (bench, outcome, words, lines) = sending(&stub);
    assert_eq!(
        (outcome, words.as_deref()),
        (Outcome::Refused, Some(reason))
    );
    assert!(
        lines.contains(&format!(
            "{BOLT}/send: land of {BOLT} at {P}: refused by Flume: {reason}"
        )),
        "{lines:?}"
    );
    assert!(
        bench.sluice.calls().is_empty(),
        "{:?}",
        bench.sluice.calls()
    );
}
