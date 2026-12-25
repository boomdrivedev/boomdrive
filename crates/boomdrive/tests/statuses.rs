//! Flume's status of each place the runner launched, cut from the pass's
//! one listing as Flume printed it and carried anew only when the place's
//! entries there change; a place the listing no longer holds keeping its
//! last status, asked of Flume no more; a landing told to the keeper once;
//! no place but the runner's own acted on or carried; and each act said
//! in one line, a quiet pass saying nothing
//! (the-runners-pass-carries-each-places-status-from-its-one-listing,
//! the-runners-report-holds-each-places-own-status).

mod fakes;

use boomdrive::flume::{Cli, HostVersion, Reply, Unrun};
use boomdrive_control::fake::Fake;
use boomdrive_control::{
    ActSort, At, Carried, Cause, Command, CommandSort, ControlPlane, Hello, Id, Lease, Offer,
    Outcome, Pulled, Report, Reported, Unread, Unsent, Want,
};
use fakes::{act, fixture, offer, own_status, place_of, printed, Bench, Call, Stub, KEPT, PART};
use serde_json::{json, Value};
use std::fs;
use std::slice;
use std::time::Duration;

/// The status the report file carries for `launch`.
fn carried(bench: &Bench, launch: &str) -> Carried {
    bench.report().launches[&Id::new(launch)]
        .status
        .clone()
        .expect("a status carried")
}

/// An offer naming the recipient `scratch/planner`, so its launch names
/// the runner one more, and Flume holds its place's end for the runner.
fn planned(id: &str, name: &str) -> Offer {
    let mut planned = offer(id, name);
    planned.launch.recipients = vec!["scratch/planner".into()];
    planned
}

/// The entry of the one place the status carried for `launch` holds.
fn carried_entry(bench: &Bench, launch: &str) -> Value {
    let answer: Value = serde_json::from_str(&carried(bench, launch).text).unwrap();
    answer["status"]["places"][0].clone()
}

/// The keys of each confirmation the fake Flume was asked, forgotten once
/// given.
fn confirmed(bench: &Bench) -> Vec<Vec<String>> {
    bench
        .flume
        .take_calls()
        .into_iter()
        .filter_map(|call| match call {
            Call::Confirm(_, keys) => Some(keys),
            _ => None,
        })
        .collect()
}

/// The delivery key of the landing of the place launched as `a`.
const LANDING: &str = "a/t/submission/1/landed";

/// The delivery key of the first code stage's end of the place launched
/// as `a`.
const CODE: &str = "a/t/stage/code/1/delivered";

/// The number of `status <place>` calls the stub was run for.
fn statuses_of(stub: &Stub) -> usize {
    stub.calls()
        .iter()
        .filter(|call| call[1] == "status" && call.len() > 2)
        .count()
}

/// `status.json` with the entry of the place marked `boomdrive:scratch/4`
/// stalled, as a later listing would show it.
fn stalled(answer: &str) -> String {
    let mut value: Value = serde_json::from_str(&fixture(answer)).unwrap();
    for entry in value["status"]["places"].as_array_mut().unwrap() {
        if entry["mark"] == "boomdrive:scratch/4" {
            entry["stalled"] = json!(true);
        }
    }
    printed(&value)
}

/// The status byte for byte: a launched place's status is cut from the
/// listing, over Flume 0.4.1's own answers: `status.json` is the listing,
/// and `status-answer.json` is `fix--tabs`'s status, whose entry
/// `status.json` holds as it stands. The status carried is the place's
/// own, its entry as the listing printed it, with no host part, and is
/// carried anew only when the entry changes; no `flume status <place>` is
/// run
/// (the-runners-pass-carries-each-places-status-from-its-one-listing,
/// the-runners-report-holds-each-places-own-status).
#[test]
fn the_status_byte_for_byte() {
    let bench = Bench::new();
    let stub = Stub::new();
    let flume = Cli::new(stub.program(), bench.run());
    let mut plane = Fake::holding(vec![Want::Offer(offer("scratch/4", "tabs"))]);
    let before = At::now();
    bench.pass_over(&flume, &mut plane);
    let status = carried(&bench, "scratch/4");
    assert_eq!(status.text, own_status(&fixture("status-answer.json")));
    assert!(!status.text.contains(r#""host""#), "no host part");
    assert_eq!(status.text.lines().count(), 1, "on one line");
    assert!(status.at >= before && status.listed);
    assert_eq!(statuses_of(&stub), 0);

    let (_, lines) = bench.pass_over(&flume, &mut plane);
    assert_eq!(statuses_of(&stub), 0);
    assert_eq!(
        carried(&bench, "scratch/4"),
        status,
        "the entry has not changed"
    );
    assert_eq!(lines, [] as [String; 0]);

    stub.answers_text("status", &stalled("status.json"), 0);
    let before = At::now();
    bench.pass_over(&flume, &mut plane);
    assert_eq!(statuses_of(&stub), 0);
    let status = carried(&bench, "scratch/4");
    assert_eq!(status.text, own_status(&stalled("status-answer.json")));
    assert!(!status.text.contains(r#""host""#), "no host part");
    assert!(status.at >= before && status.listed);
}

/// A launch read through the runner alone: an offer that names no
/// recipient, from a control plane read through the runner, is launched
/// with the runner alone as its recipient, and the question its place
/// stops short on, `status-answer.json`'s, reaches the report the control
/// plane takes, in the place's own status cut from the listing.
#[test]
fn a_launch_read_through_the_runner_alone() {
    let bench = Bench::new();
    let stub = Stub::new();
    // Flume lists no place of `scratch/4` until it launches it, and its
    // launch answers with `tabs`'s entry.
    let mut listing: Value = serde_json::from_str(&fixture("status.json")).unwrap();
    let places = listing["status"]["places"].as_array_mut().unwrap();
    let at = places
        .iter()
        .position(|entry| entry["mark"] == "boomdrive:scratch/4")
        .unwrap();
    let entry = places.remove(at);
    stub.answers_text("status", &printed(&listing), 0);
    stub.answers_text(
        "launch",
        &printed(&json!({ "launched": { "place": entry } })),
        0,
    );
    let flume = Cli::new(stub.program(), bench.run());
    let tabs = offer("scratch/4", "tabs");
    assert!(tabs.launch.recipients.is_empty(), "the offer names none");
    let mut plane = Fake::holding(vec![Want::Offer(tabs)]).reading_through_the_runner();
    bench.pass_over(&flume, &mut plane);
    stub.answers("status", "status.json", 0);
    bench.pass_over(&flume, &mut plane);
    let launch = stub
        .calls()
        .into_iter()
        .find(|call| call[1] == "launch")
        .expect("a launch");
    let recipients: Vec<&str> = launch
        .windows(2)
        .filter(|pair| pair[0] == "--recipient")
        .map(|pair| pair[1].as_str())
        .collect();
    assert_eq!(recipients, ["boomdrive"]);
    let taken = plane.reports().last().expect("a report taken").clone();
    let status = taken.launches[&Id::new("scratch/4")]
        .status
        .clone()
        .expect("a status carried");
    assert_eq!(status.text, own_status(&fixture("status-answer.json")));
    let answer: Value = serde_json::from_str(&status.text).unwrap();
    assert_eq!(
        answer["status"]["places"][0]["waiting_on"]["words"],
        "Which width is a tab: 4 or 8?"
    );
}

/// Only the host changed: where `status.json` and `status-bounded.json`
/// differ only in Flume's host part, no `flume status <place>` is run and
/// the report stays as it was.
#[test]
fn only_the_host_changed() {
    let bench = Bench::new();
    let stub = Stub::new();
    let flume = Cli::new(stub.program(), bench.run());
    let mut plane = Fake::holding(vec![Want::Offer(offer("scratch/4", "tabs"))]);
    bench.pass_over(&flume, &mut plane);
    assert_eq!(statuses_of(&stub), 0, "no status <place> is run");
    let held = fs::read(bench.report_file()).unwrap();
    stub.answers("status", "status-bounded.json", 0);
    let (_, lines) = bench.pass_over(&flume, &mut plane);
    assert_eq!(statuses_of(&stub), 0, "no status <place> is run");
    assert_eq!(fs::read(bench.report_file()).unwrap(), held);
    assert_eq!(lines, [] as [String; 0]);
}

/// A place tidied: a carried place the listing no longer holds keeps its
/// last status, not listed, its text and time as they were, and no
/// `flume status <place>` is run, at that pass or the pass after.
#[test]
fn a_place_tidied() {
    let bench = Bench::new();
    let mut plane = Fake::holding(vec![Want::Offer(offer("a", "a"))]);
    bench.pass(&mut plane);
    let launched = carried(&bench, "a");
    assert!(
        launched.listed,
        "the listing is read again after the launch"
    );
    bench.pass(&mut plane);
    let listed = carried(&bench, "a");
    assert_eq!((&listed.text, listed.at), (&launched.text, launched.at));
    assert!(listed.listed);
    bench.flume.tidy(&place_of("a"));
    bench.flume.take_calls();
    let (_, lines) = bench.pass(&mut plane);
    let tidied = carried(&bench, "a");
    assert_eq!((&tidied.text, tidied.at), (&launched.text, launched.at));
    assert!(!tidied.listed);
    assert_eq!(lines, [] as [String; 0]);
    assert_eq!(asked(&bench), [] as [Call; 0]);
    bench.pass(&mut plane);
    assert_eq!(asked(&bench), [] as [Call; 0], "nor at the pass after");
    assert_eq!(carried(&bench, "a"), tidied);
}

/// A place tidied while the pass answers its wants: a carried place that
/// lands and is tidied while the pass launches another is carried that
/// pass as Flume's record of it, `<location>@<at>`, tidied and landed,
/// though the listing the pass read before the launch holds it live: the
/// record is the place's entry in the listing read after the launch, and
/// no `flume status <place>` is run. Each status is carried against the
/// listing as it stands once the pass's launches have run.
#[test]
fn a_place_tidied_while_the_pass_answers_its_wants() {
    let bench = Bench::new();
    let mut plane = Fake::holding(vec![Want::Offer(offer("a", "a"))]);
    bench.pass(&mut plane);
    let place = place_of("a");
    let tidied = place.clone();
    bench
        .flume
        .meanwhile(move |flume| flume.tidy_pending(&tidied, 1793559694));
    plane.set_wants(vec![
        Want::Offer(offer("a", "a")),
        Want::Offer(offer("b", "b")),
    ]);
    bench.flume.take_calls();
    bench.pass(&mut plane);
    let calls = bench.flume.take_calls();
    let listings = |calls: &[Call]| calls.iter().filter(|c| **c == Call::Status).count();
    assert_eq!(listings(&calls), 2, "read again once b is launched");
    assert!(
        !calls.iter().any(|call| matches!(call, Call::StatusOf(..))),
        "{calls:?}"
    );
    let status = carried(&bench, "a");
    let answer: Value = serde_json::from_str(&status.text).unwrap();
    assert_eq!(answer["status"]["places"].as_array().map(Vec::len), Some(1));
    let entry = &answer["status"]["places"][0];
    assert_eq!(entry["place"], format!("{place}@1793559694"));
    assert_eq!(
        entry["phase"]["tidied"]["over"],
        json!({ "landed": { "commit": "c0ffee" } })
    );
    assert!(status.listed);
    let launched = carried(&bench, "b");
    assert!(launched.listed, "b's place is in the listing read after it");

    bench.pass(&mut plane);
    assert_eq!(
        listings(&bench.flume.take_calls()),
        1,
        "a quiet pass reads it once"
    );
    assert_eq!(carried(&bench, "a"), status);
}

/// Hundreds of places in one read: the runner holds 200 launched places,
/// each in the listing, and between two passes the entry of each
/// changes; the second pass reads Flume's status once, runs no
/// `flume status <place>`, and carries the changed entry of each
/// (the-runners-pass-carries-each-places-status-from-its-one-listing).
#[test]
fn hundreds_of_places_in_one_read() {
    let bench = Bench::new();
    let names: Vec<String> = (0..200).map(|n| format!("p{n}")).collect();
    let mut plane = Fake::holding(
        names
            .iter()
            .map(|name| Want::Offer(offer(name, name)))
            .collect(),
    );
    bench.pass(&mut plane);
    for name in &names {
        assert!(carried(&bench, name).listed, "{name} launched and carried");
        bench.flume.set(&place_of(name), "stalled", json!(true));
    }
    bench.flume.take_calls();
    bench.pass(&mut plane);
    let calls = bench.flume.take_calls();
    let listings = calls.iter().filter(|call| **call == Call::Status).count();
    assert_eq!(listings, 1, "Flume's status read once");
    assert!(
        !calls.iter().any(|call| matches!(call, Call::StatusOf(..))),
        "no flume status <place>"
    );
    for name in &names {
        assert_eq!(
            carried_entry(&bench, name)["stalled"],
            json!(true),
            "{name}"
        );
    }
}

/// A pass that answers a command reads the listing once: a command runs
/// no tool, so it makes Flume's listing be read no second time.
#[test]
fn a_pass_that_answers_a_command_reads_the_listing_once() {
    let bench = Bench::new();
    let mut plane = Fake::holding(vec![Want::Offer(offer("a", "a"))]);
    bench.pass(&mut plane);
    assert!(
        bench.flume.entry(&place_of("a")).is_some(),
        "a's place stands"
    );
    let branch = Want::Command(Command {
        id: Id::new("branch/1"),
        lease: Lease {
            number: 1,
            expires: None,
        },
        what: CommandSort::Branch {
            repository: KEPT.to_string(),
            branch: "bolt/x".to_string(),
            from: "main".to_string(),
        },
    });
    plane.set_wants(vec![Want::Offer(offer("a", "a")), branch]);
    bench.flume.take_calls();
    bench.pass(&mut plane);
    let calls = bench.flume.take_calls();
    let listings = calls.iter().filter(|c| **c == Call::Status).count();
    assert_eq!(listings, 1, "{calls:?}");
    assert_eq!(calls.first(), Some(&Call::Status), "read before the pull");
    let commanded = &bench.report().commands[&Id::new("branch/1")];
    assert_eq!(
        (commanded.outcome, commanded.words.as_deref()),
        (
            Outcome::Refused,
            Some("this binary does not carry sluice's commands")
        )
    );
}

/// A landing held for the runner: a carried place that lands and is
/// tidied between two passes, its record held for the runner alone, is
/// carried as `<location>@<at>`, tidied and landed, reported, and, once
/// the control plane's answer names its status taken, its landing
/// confirmed once as the runner, with no read of the place and no inbox;
/// and at the pass after, the listing holding the record no more, that
/// status stands, not listed, and nothing is confirmed.
#[test]
fn a_landing_held_for_the_runner() {
    let bench = Bench::new();
    let mut plane = Fake::holding(vec![Want::Offer(planned("a", "a"))]);
    bench.pass(&mut plane);
    assert!(carried(&bench, "a").listed);
    let place = place_of("a");
    bench.flume.tidy_held(&place, 1793559694, &["boomdrive"]);
    bench.flume.take_calls();
    let (_, lines) = bench.pass(&mut plane);
    let calls = bench.flume.take_calls();
    let record = format!("{place}@1793559694");
    let status = carried(&bench, "a");
    let entry = carried_entry(&bench, "a");
    assert_eq!(entry["place"], record);
    assert_eq!(
        entry["phase"]["tidied"]["over"],
        json!({ "landed": { "commit": "c0ffee" } })
    );
    assert_eq!(
        entry["phase"]["tidied"]["pending_for"],
        json!(["boomdrive"])
    );
    assert!(status.listed);
    let confirms: Vec<_> = calls
        .iter()
        .enumerate()
        .filter(|(_, call)| matches!(call, Call::Confirm(..)))
        .collect();
    assert_eq!(confirms.len(), 1, "{calls:?}");
    assert_eq!(
        confirms[0].1,
        &Call::Confirm("boomdrive".into(), vec![LANDING.into()])
    );
    assert!(
        calls
            .iter()
            .all(|call| matches!(call, Call::Status | Call::Confirm(..))),
        "no read of the place and no inbox: {calls:?}"
    );
    assert_eq!(lines, [] as [String; 0]);
    let sent = plane.reports().last().expect("the report sent");
    assert_eq!(sent.launches[&Id::new("a")].status.as_ref(), Some(&status));

    let (_, lines) = bench.pass(&mut plane);
    let after = carried(&bench, "a");
    assert_eq!((&after.text, after.at), (&status.text, status.at));
    assert!(!after.listed, "the listing holds the record no more");
    assert_eq!(confirmed(&bench), [] as [Vec<String>; 0]);
    assert_eq!(lines, [] as [String; 0]);
}

/// A drop held for the runner: an act drops a launch whose place Flume
/// then tidies, holding its record for the runner, and the pass carries
/// the record, tidied and dropped, as the launch's status and, once its
/// answer names that status taken, confirms the drop's end once.
#[test]
fn a_drop_held_for_the_runner() {
    let bench = Bench::new();
    let mut plane = Fake::holding(vec![Want::Offer(planned("a", "a"))]);
    bench.pass(&mut plane);
    plane.set_wants(vec![
        Want::Offer(planned("a", "a")),
        act("a/drop", "a", ActSort::Drop),
    ]);
    bench.flume.take_calls();
    let (_, lines) = bench.pass(&mut plane);
    let record = format!("{}@101", place_of("a"));
    let entry = carried_entry(&bench, "a");
    assert_eq!(entry["place"], record);
    assert_eq!(entry["phase"]["tidied"]["over"], json!("dropped"));
    assert_eq!(
        entry["phase"]["tidied"]["pending_for"],
        json!(["boomdrive"])
    );
    assert!(carried(&bench, "a").listed);
    assert_eq!(confirmed(&bench), [vec!["a/t/over/dropped".to_string()]]);
    assert_eq!(
        lines,
        [format!("a/drop: drop of a at {}: done", place_of("a"))]
    );

    bench.pass(&mut plane);
    assert_eq!(confirmed(&bench), [] as [Vec<String>; 0], "confirmed once");
    assert!(!carried(&bench, "a").listed);
}

/// A live place's end: a stage's end of a live place, pending for the
/// runner and `scratch/planner`, is confirmed as the runner once the
/// answer to the report names the status taken, and the next pass, Flume
/// giving the end pending for `scratch/planner` alone, confirms nothing
/// (each-recipient-confirms-its-own-ends).
#[test]
fn a_live_places_end() {
    let bench = Bench::new();
    let mut plane = Fake::holding(vec![Want::Offer(planned("a", "a"))]);
    bench.pass(&mut plane);
    let place = place_of("a");
    bench.flume.end(
        &place,
        "stage/code/1/delivered",
        &["boomdrive", "scratch/planner"],
    );
    bench.flume.take_calls();
    let (_, lines) = bench.pass(&mut plane);
    assert_eq!(lines, [] as [String; 0]);
    let entry = carried_entry(&bench, "a");
    assert_eq!(entry["phase"], json!("live"));
    assert_eq!(
        entry["ends"][0]["pending_for"],
        json!(["boomdrive", "scratch/planner"])
    );
    assert_eq!(confirmed(&bench), [vec![CODE.to_string()]]);

    bench.pass(&mut plane);
    assert_eq!(confirmed(&bench), [] as [Vec<String>; 0]);
    let entry = carried_entry(&bench, "a");
    assert_eq!(entry["ends"][0]["delivery"], CODE);
    assert_eq!(entry["ends"][0]["pending_for"], json!(["scratch/planner"]));
    assert!(carried(&bench, "a").listed);
}

/// A bench that launched `a`, naming `scratch/planner`, at its place, and
/// whose Flume then landed and tidied that place, holding its record with
/// its landing pending for the runner alone; and the record.
fn held_for_the_runner() -> (Bench, Fake, String) {
    let bench = Bench::new();
    let mut plane = Fake::holding(vec![Want::Offer(planned("a", "a"))]);
    bench.pass(&mut plane);
    let place = place_of("a");
    bench.flume.tidy_held(&place, 1793559694, &["boomdrive"]);
    bench.flume.take_calls();
    (bench, plane, format!("{place}@1793559694"))
}

/// A report not taken: a pass whose report the control plane refuses
/// confirms nothing, and the record stays pending for the runner; the
/// next pass, its report taken, confirms the landing.
#[test]
fn a_report_not_taken() {
    let (bench, mut plane, record) = held_for_the_runner();
    plane.refuse_reports("the control plane is away");
    let (passed, _) = bench.pass(&mut plane);
    assert!(!passed.reported);
    assert_eq!(confirmed(&bench), [] as [Vec<String>; 0]);
    let held = bench.flume.entry(&place_of("a")).expect("Flume holds it");
    assert_eq!(held["place"], record);
    assert_eq!(held["phase"]["tidied"]["pending_for"], json!(["boomdrive"]));
    plane.take_reports();
    let (passed, _) = bench.pass(&mut plane);
    assert!(passed.reported);
    assert_eq!(confirmed(&bench), [vec![LANDING.to_string()]]);
    assert!(bench.flume.entry(&place_of("a")).is_none());
}

/// A status not taken: a report the control plane takes, leaving the
/// launch's status, confirms nothing of it; a later pass whose answer
/// names it taken confirms the landing.
#[test]
fn a_status_not_taken() {
    let (bench, mut plane, record) = held_for_the_runner();
    plane.leave_status(Id::new("a"));
    for _ in 0..2 {
        let (passed, _) = bench.pass(&mut plane);
        assert!(passed.reported);
        assert_eq!(confirmed(&bench), [] as [Vec<String>; 0]);
    }
    let sent = plane.reports().last().expect("the report sent");
    let status = sent.launches[&Id::new("a")].status.as_ref().unwrap();
    assert!(status.text.contains(&record));
    plane.take_status(Id::new("a"));
    bench.pass(&mut plane);
    assert_eq!(confirmed(&bench), [vec![LANDING.to_string()]]);
}

/// The report file lost: the control plane took a report carrying `a`
/// live; its place then lands and is tidied, held for the runner; a pass
/// whose report is refused confirms nothing; and with the report file
/// removed, the next pass takes `a` from its pull, carries the record from
/// Flume, still pending for the runner, and confirms its landing once its
/// answer names the status taken.
#[test]
fn the_report_file_lost() {
    let bench = Bench::new();
    let mut plane = Fake::holding(vec![Want::Offer(planned("a", "a"))]);
    bench.pass(&mut plane);
    let (passed, _) = bench.pass(&mut plane);
    assert!(passed.reported);
    let live = plane.held().expect("the control plane holds the report");
    assert_eq!(carried_entry(&bench, "a")["phase"], json!("live"));
    assert!(live.launches[&Id::new("a")].status.is_some());
    let place = place_of("a");
    let record = format!("{place}@1793559694");
    bench.flume.tidy_held(&place, 1793559694, &["boomdrive"]);
    plane.refuse_reports("the control plane is away");
    bench.flume.take_calls();
    bench.pass(&mut plane);
    assert_eq!(confirmed(&bench), [] as [Vec<String>; 0]);
    fs::remove_file(bench.report_file()).expect("the report file removed");
    plane.take_reports();
    let (passed, _) = bench.pass(&mut plane);
    assert!(passed.reported);
    let entry = carried_entry(&bench, "a");
    assert_eq!(entry["place"], record);
    assert_eq!(
        entry["phase"]["tidied"]["pending_for"],
        json!(["boomdrive"])
    );
    assert_eq!(confirmed(&bench), [vec![LANDING.to_string()]]);
}

/// Nothing confirmed below the least: with flume host naming `0.38.3`,
/// older than the least version that confirms, in its answer to the
/// runner's hello, a record held for the runner is carried and reported,
/// and no `flume confirm` is run.
#[test]
fn nothing_confirmed_below_the_least() {
    let (bench, mut plane, record) = held_for_the_runner();
    bench
        .flume
        .host_names(HostVersion::Named("0.38.3".to_string()));
    let (passed, lines) = bench.pass(&mut plane);
    assert!(passed.reported);
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(
        lines[0].contains(r#"flume host names the version "0.38.3""#),
        "{lines:?}"
    );
    let entry = carried_entry(&bench, "a");
    assert_eq!(entry["place"], record);
    assert!(carried(&bench, "a").listed);
    let sent = plane.reports().last().expect("the report sent");
    assert_eq!(
        sent.launches[&Id::new("a")].status.as_ref(),
        Some(&carried(&bench, "a"))
    );
    assert_eq!(confirmed(&bench), [] as [Vec<String>; 0]);
    let held = bench.flume.entry(&place_of("a")).expect("Flume holds it");
    assert_eq!(held["phase"]["tidied"]["pending_for"], json!(["boomdrive"]));
}

/// A record pending for a recipient too: a record Flume holds for the
/// runner and for `scratch/planner` has its landing confirmed once, and at
/// the next pass is carried as Flume gives it, pending for
/// `scratch/planner` alone, listed, and nothing more is confirmed
/// (each-recipient-confirms-its-own-ends).
#[test]
fn a_record_pending_for_a_recipient_too() {
    let bench = Bench::new();
    let mut plane = Fake::holding(vec![Want::Offer(planned("a", "a"))]);
    bench.pass(&mut plane);
    let place = place_of("a");
    let record = format!("{place}@1793559694");
    bench
        .flume
        .tidy_held(&place, 1793559694, &["boomdrive", "scratch/planner"]);
    bench.flume.take_calls();
    bench.pass(&mut plane);
    assert_eq!(confirmed(&bench), [vec![LANDING.to_string()]]);
    bench.pass(&mut plane);
    assert_eq!(
        confirmed(&bench),
        [] as [Vec<String>; 0],
        "no second confirmation"
    );
    let entry = carried_entry(&bench, "a");
    assert_eq!(entry["place"], record);
    assert_eq!(
        entry["phase"]["tidied"]["pending_for"],
        json!(["scratch/planner"])
    );
    assert!(carried(&bench, "a").listed);
}

/// A record pending for no end of the runner's: a place launched naming
/// no recipient, as one launched before the runner named itself one,
/// tidied while its landing is pending for `scratch/planner` alone, is
/// carried as its record and nothing of it is confirmed.
#[test]
fn a_record_pending_for_no_end_of_the_runners() {
    let bench = Bench::new();
    let mut plane = Fake::holding(vec![Want::Offer(offer("a", "a"))]);
    bench.pass(&mut plane);
    let place = place_of("a");
    bench.flume.tidy_pending(&place, 1793559694);
    bench.flume.take_calls();
    bench.pass(&mut plane);
    bench.pass(&mut plane);
    assert_eq!(confirmed(&bench), [] as [Vec<String>; 0]);
    let entry = carried_entry(&bench, "a");
    assert_eq!(entry["place"], format!("{place}@1793559694"));
    assert!(carried(&bench, "a").listed);
}

/// The delivery key of the landing of Flume's fix of the place launched
/// as `a`.
const FIX_LANDING: &str = "a-1/t/submission/1/landed";

/// A bench that launched `a`, naming `scratch/planner`, whose Flume then
/// made its own fix of `a`'s place, which takes `a`'s recipients and bears
/// no mark, as each of the fixes deneb held on 2026-12-07 did, and tidied
/// it with its landing pending for each of `pending_for`; and the fix's
/// record.
fn a_fix_held(pending_for: &[&str]) -> (Bench, Fake, String) {
    let bench = Bench::new();
    let mut plane = Fake::holding(vec![Want::Offer(planned("a", "a"))]);
    bench.pass(&mut plane);
    let fix = a_fix_of_a(&bench);
    bench.flume.tidy_held(&fix, 1793559700, pending_for);
    bench.flume.take_calls();
    (bench, plane, format!("{fix}@1793559700"))
}

/// Flume's own fix of the place launched as `a`, standing live, which
/// takes `a`'s recipients and bears no mark; and its place.
fn a_fix_of_a(bench: &Bench) -> String {
    let fix = place_of("a-1");
    bench.flume.stand(json!({
        "place": fix,
        "repository": bench.container(KEPT),
        "kind": "fix",
        "name": "a-1",
        "mark": null,
        "phase": "live",
        "ends": [],
        "fix_of": { "place": place_of("a"), "number": 1 },
        "recipients_from": { "from": "base-place" },
    }));
    fix
}

/// A tidied fix of a carried bolt: Flume's fix of `a`'s place, tidied
/// with its landing pending for `boomdrive/ops` and the runner, has its
/// landing confirmed once as the runner at the next pass, `a` carried
/// still, and stays pending for `boomdrive/ops`.
#[test]
fn a_tidied_fix_of_a_carried_bolt() {
    let (bench, mut plane, record) = a_fix_held(&["boomdrive/ops", "boomdrive"]);
    let (passed, lines) = bench.pass(&mut plane);
    assert!(passed.reported);
    assert_eq!(lines, [] as [String; 0]);
    assert_eq!(confirmed(&bench), [vec![FIX_LANDING.to_string()]]);
    let held = bench
        .flume
        .entry(&place_of("a-1"))
        .expect("Flume holds its record");
    assert_eq!(held["place"], record);
    assert_eq!(
        held["phase"]["tidied"]["pending_for"],
        json!(["boomdrive/ops"])
    );
    assert!(bench.report().launches.contains_key(&Id::new("a")));
    bench.pass(&mut plane);
    assert_eq!(confirmed(&bench), [] as [Vec<String>; 0], "confirmed once");
}

/// A fix's confirmation Flume refuses: the pass says one line naming the
/// part, the fix's record and Flume's words, and the next pass, Flume
/// taking it, confirms the landing again.
#[test]
fn a_fixs_confirmation_flume_refuses() {
    let (bench, mut plane, record) = a_fix_held(&["boomdrive"]);
    let words = "the delivery key was not confirmed as boomdrive: the store is busy";
    bench
        .flume
        .confirm_answers(FIX_LANDING, Ok(Reply::Refused(words.to_string())));
    let (_, lines) = bench.pass(&mut plane);
    assert_eq!(
        lines,
        [format!(
            "boomdrive: {PART}: Flume refused to confirm the ends of {record} as boomdrive: {words}"
        )]
    );
    assert_eq!(confirmed(&bench), [vec![FIX_LANDING.to_string()]]);
    bench.flume.confirm_as_flume(FIX_LANDING);
    let (_, lines) = bench.pass(&mut plane);
    assert_eq!(lines, [] as [String; 0]);
    assert_eq!(confirmed(&bench), [vec![FIX_LANDING.to_string()]]);
    assert!(bench.flume.entry(&place_of("a-1")).is_none());
}

/// A let-go launch's late landing: the control plane lets go of `a`
/// while its place works, and the place then lands and is tidied, its
/// landing pending for the runner; the next pass confirms the landing as
/// the runner at once, though the control plane refuses its report.
#[test]
fn a_let_go_launchs_late_landing() {
    let bench = Bench::new();
    let mut plane = Fake::holding(vec![Want::Offer(planned("a", "a"))]);
    bench.pass(&mut plane);
    plane.let_go(Id::new("a"));
    let (_, lines) = bench.pass(&mut plane);
    assert_eq!(lines, ["a: let go by the control plane"]);
    assert!(bench.report().launches.is_empty());
    let place = place_of("a");
    bench.flume.tidy_held(&place, 1793559694, &["boomdrive"]);
    bench.flume.take_calls();
    plane.refuse_reports("the control plane is away");
    let (passed, lines) = bench.pass(&mut plane);
    assert!(!passed.reported);
    assert_eq!(lines.len(), 1, "the report unsent alone: {lines:?}");
    assert_eq!(confirmed(&bench), [vec![LANDING.to_string()]]);
    assert!(bench.flume.entry(&place).is_none());
}

/// A carried launch's ends wait for its control plane: a record of part
/// `home`'s launch, bearing no mark, its landing held for the runner while
/// `home`'s control plane takes no status of it, is confirmed by no pass
/// of `home`'s nor of part `away`'s, each telling it carried by its place
/// in the report file; and once `home`'s control plane names the status
/// taken, `home`'s pass confirms it (each-recipient-confirms-its-own-ends).
#[test]
fn a_carried_launchs_ends_wait_for_its_control_plane() {
    let bench = Bench::new();
    let mut home = Fake::owning("home/");
    home.set_wants(vec![Want::Offer(planned("home/a", "a"))]);
    bench.pass_of("home", &bench.flume, &mut home);
    let place = place_of("a");
    bench.flume.set(&place, "mark", Value::Null);
    bench.flume.tidy_held(&place, 1793559694, &["boomdrive"]);
    home.leave_status(Id::new("home/a"));
    bench.flume.take_calls();
    let (passed, _) = bench.pass_of("home", &bench.flume, &mut home);
    assert!(passed.reported);
    assert_eq!(confirmed(&bench), [] as [Vec<String>; 0]);
    let mut away = Fake::owning("away/");
    let (passed, lines) = bench.pass_of("away", &bench.flume, &mut away);
    assert!(passed.reported);
    assert_eq!(lines, [] as [String; 0]);
    assert_eq!(confirmed(&bench), [] as [Vec<String>; 0]);
    home.take_status(Id::new("home/a"));
    bench.pass_of("home", &bench.flume, &mut home);
    assert_eq!(confirmed(&bench), [vec![LANDING.to_string()]]);
}

/// The delivery key of the landing of the place launched as `b`.
const B_LANDING: &str = "b/t/submission/1/landed";

/// Whether Flume holds the record of the place launched as `launch` with
/// its landing pending for the runner.
fn held_for_the_runner_still(bench: &Bench, launch: &str) -> bool {
    bench
        .flume
        .entry(&place_of(launch))
        .is_some_and(|held| held["phase"]["tidied"]["pending_for"] == json!(["boomdrive"]))
}

/// A bench that launched `a` and `b`, each naming `scratch/planner`, whose
/// Flume then landed and tidied `a`'s place, then `b`'s, holding each
/// record with its landing pending for the runner alone, so `a`'s landing
/// comes before `b`'s in the host's feed.
fn two_held_for_the_runner() -> (Bench, Fake) {
    let bench = Bench::new();
    let mut plane = Fake::holding(vec![
        Want::Offer(planned("a", "a")),
        Want::Offer(planned("b", "b")),
    ]);
    bench.pass(&mut plane);
    bench
        .flume
        .tidy_held(&place_of("a"), 1793559694, &["boomdrive"]);
    bench
        .flume
        .tidy_held(&place_of("b"), 1793559695, &["boomdrive"]);
    bench.flume.take_calls();
    (bench, plane)
}

/// An end not yet taken holds back every confirm after it: `a`'s landing
/// comes first in the host's feed and its status is left, `b`'s comes
/// after and its status is taken, and no pass confirms either, so Flume
/// still owes the runner both. Confirming `b`'s landing alone would move
/// the runner's position past `a`'s, and Flume would drop it.
#[test]
fn an_end_not_yet_taken_holds_back_every_confirm_after_it() {
    let (bench, mut plane) = two_held_for_the_runner();
    plane.leave_status(Id::new("a"));
    for _ in 0..2 {
        let (passed, lines) = bench.pass(&mut plane);
        assert!(passed.reported);
        assert_eq!(lines, [] as [String; 0]);
        assert_eq!(confirmed(&bench), [] as [Vec<String>; 0]);
    }
    assert!(held_for_the_runner_still(&bench, "a"));
    assert!(held_for_the_runner_still(&bench, "b"));
}

/// Once it is taken, the confirms run on in order: the pass whose answer
/// names `a`'s status taken too confirms `a`'s landing, then `b`'s, in
/// the order of the host's feed, and the pass after confirms nothing.
#[test]
fn once_taken_the_confirms_run_on_in_order() {
    let (bench, mut plane) = two_held_for_the_runner();
    plane.leave_status(Id::new("a"));
    bench.pass(&mut plane);
    assert_eq!(confirmed(&bench), [] as [Vec<String>; 0]);
    plane.take_status(Id::new("a"));
    let (_, lines) = bench.pass(&mut plane);
    assert_eq!(lines, [] as [String; 0]);
    assert_eq!(
        confirmed(&bench),
        [vec![LANDING.to_string()], vec![B_LANDING.to_string()]]
    );
    assert!(bench.flume.entry(&place_of("a")).is_none());
    assert!(bench.flume.entry(&place_of("b")).is_none());
    bench.pass(&mut plane);
    assert_eq!(confirmed(&bench), [] as [Vec<String>; 0], "confirmed once");
}

/// An end on a place no carried launch holds does not hold the order
/// back: Flume's own fix of `a`'s place lands first in the host's feed,
/// then `a`'s place, then `b`'s; with `a`'s status taken and `b`'s left,
/// one pass confirms the fix's landing at once, then `a`'s, in that
/// order, and stops at `b`'s.
#[test]
fn an_end_no_carried_launch_holds_does_not_hold_the_order_back() {
    let bench = Bench::new();
    let mut plane = Fake::holding(vec![
        Want::Offer(planned("a", "a")),
        Want::Offer(planned("b", "b")),
    ]);
    bench.pass(&mut plane);
    let fix = a_fix_of_a(&bench);
    bench.flume.tidy_held(&fix, 1793559693, &["boomdrive"]);
    bench
        .flume
        .tidy_held(&place_of("a"), 1793559694, &["boomdrive"]);
    bench
        .flume
        .tidy_held(&place_of("b"), 1793559695, &["boomdrive"]);
    plane.leave_status(Id::new("b"));
    bench.flume.take_calls();
    let (passed, lines) = bench.pass(&mut plane);
    assert!(passed.reported);
    assert_eq!(lines, [] as [String; 0]);
    assert_eq!(
        confirmed(&bench),
        [vec![FIX_LANDING.to_string()], vec![LANDING.to_string()]]
    );
    assert!(bench.flume.entry(&fix).is_none());
    assert!(bench.flume.entry(&place_of("a")).is_none());
    assert!(held_for_the_runner_still(&bench, "b"));
}

/// Another part's end holds a part's confirms back: part `home` carries
/// `home/a` at `a`'s place and part `away` carries `away/b` at `b`'s;
/// `a`'s place lands first in the host's feed, then `b`'s, and each
/// control plane takes its status. `away`'s pass confirms nothing, the
/// first end owed being `home`'s; `home`'s confirms `a`'s landing and
/// stops at `b`'s; and `away`'s next pass confirms `b`'s.
#[test]
fn another_parts_end_holds_a_parts_confirms_back() {
    let bench = Bench::new();
    let mut home = Fake::owning("home/");
    home.set_wants(vec![Want::Offer(planned("home/a", "a"))]);
    let mut away = Fake::owning("away/");
    away.set_wants(vec![Want::Offer(planned("away/b", "b"))]);
    bench.pass_of("home", &bench.flume, &mut home);
    bench.pass_of("away", &bench.flume, &mut away);
    bench
        .flume
        .tidy_held(&place_of("a"), 1793559694, &["boomdrive"]);
    bench
        .flume
        .tidy_held(&place_of("b"), 1793559695, &["boomdrive"]);
    bench.flume.take_calls();
    let (passed, lines) = bench.pass_of("away", &bench.flume, &mut away);
    assert!(passed.reported);
    assert_eq!(lines, [] as [String; 0]);
    assert_eq!(confirmed(&bench), [] as [Vec<String>; 0]);
    bench.pass_of("home", &bench.flume, &mut home);
    assert_eq!(confirmed(&bench), [vec![LANDING.to_string()]]);
    assert!(held_for_the_runner_still(&bench, "b"));
    bench.pass_of("away", &bench.flume, &mut away);
    assert_eq!(confirmed(&bench), [vec![B_LANDING.to_string()]]);
    assert!(bench.flume.entry(&place_of("b")).is_none());
}

/// A refused confirmation ends the pass's confirms: with both statuses
/// taken and Flume refusing `a`'s landing, the pass says one line for it
/// and asks nothing of `b`'s, which comes after it in the host's feed;
/// and the next pass, Flume taking it, confirms both in order.
#[test]
fn a_refused_confirmation_ends_the_passs_confirms() {
    let (bench, mut plane) = two_held_for_the_runner();
    let words = "the host's state is held by another";
    bench
        .flume
        .confirm_answers(LANDING, Ok(Reply::Refused(words.into())));
    let (_, lines) = bench.pass(&mut plane);
    assert_eq!(
        lines,
        [format!(
            "a: Flume refused to confirm the ends of {}@1793559694 as boomdrive: {words}",
            place_of("a")
        )]
    );
    assert_eq!(confirmed(&bench), [vec![LANDING.to_string()]]);
    assert!(held_for_the_runner_still(&bench, "b"));
    bench.flume.confirm_as_flume(LANDING);
    let (_, lines) = bench.pass(&mut plane);
    assert_eq!(lines, [] as [String; 0]);
    assert_eq!(
        confirmed(&bench),
        [vec![LANDING.to_string()], vec![B_LANDING.to_string()]]
    );
}

/// An end with no number holds the order back: Flume gives a record, no
/// launch's, whose drop is pending for the runner with a delivery but no
/// number in the host's feed, beside `a`'s landing, taken; the pass says
/// one line naming that end and its record, and confirms nothing.
#[test]
fn an_end_with_no_number_holds_the_order_back() {
    let (bench, mut plane, _) = held_for_the_runner();
    let record = format!("{}@1793559690", place_of("c"));
    bench.flume.stand(json!({
        "place": record,
        "repository": bench.container(KEPT),
        "kind": "fix",
        "name": "c",
        "mark": null,
        "phase": { "tidied": { "over": "dropped", "at": 1793559690, "pending_for": ["boomdrive"] } },
        "ends": [{
            "key": "over/dropped",
            "delivery": "c/t/over/dropped",
            "pending_for": ["boomdrive"],
        }],
    }));
    let (passed, lines) = bench.pass(&mut plane);
    assert!(passed.reported);
    assert_eq!(
        lines,
        [format!(
            "boomdrive: {PART}: Flume gives the end c/t/over/dropped of {record} pending for \
             boomdrive with no number in the host's feed: no end after it is confirmed this pass"
        )]
    );
    assert_eq!(confirmed(&bench), [] as [Vec<String>; 0]);
    assert!(held_for_the_runner_still(&bench, "a"));
}

/// A control plane that, as it takes each report, has Flume forget the
/// record `record`, as Flume forgot a tidied place's record while a send
/// to crew's state repository took its time on deneb on 2026-11-19.
struct Forgetting<'a> {
    plane: &'a mut Fake,
    flume: &'a fakes::FakeFlume,
    record: String,
}

impl ControlPlane for Forgetting<'_> {
    fn pull(&mut self, hello: &Hello, report: &Report, cause: Cause) -> Result<Pulled, Unread> {
        self.plane.pull(hello, report, cause)
    }

    fn report(&mut self, report: &Report) -> Result<Reported, Unsent> {
        self.flume.tidy(&self.record);
        self.plane.report(report)
    }

    fn owns(&self, id: &Id) -> bool {
        self.plane.owns(id)
    }

    fn read_through_the_runner(&self) -> bool {
        self.plane.read_through_the_runner()
    }

    fn status_wake_floor(&self) -> Duration {
        self.plane.status_wake_floor()
    }
}

/// A record Flume forgot before the confirm: the pass carries `P@<at>`
/// pending for the runner, Flume forgets the record while the report is
/// sent and taken, and no `flume confirm` is run, so nothing is said; the
/// pass after asks nothing more of it. The runner confirms only an end
/// that Flume's listing, read once the report is taken, still owes it.
#[test]
fn a_record_flume_forgot_before_the_confirm() {
    let (bench, mut plane, record) = held_for_the_runner();
    let mut forgetting = Forgetting {
        plane: &mut plane,
        flume: &bench.flume,
        record: record.clone(),
    };
    let (passed, lines) = bench.pass_of(PART, &bench.flume, &mut forgetting);
    assert!(passed.reported);
    assert_eq!(lines, [] as [String; 0]);
    assert_eq!(confirmed(&bench), [] as [Vec<String>; 0]);
    let (passed, lines) = bench.pass(&mut plane);
    assert!(passed.reported);
    assert_eq!(lines, [] as [String; 0]);
    assert_eq!(confirmed(&bench), [] as [Vec<String>; 0]);
    assert!(!carried(&bench, "a").listed);
}

/// Flume's listing unread at the confirm: where Flume's listing cannot be
/// read once the report is taken, nothing is confirmed that pass, and the
/// next pass confirms the landing.
#[test]
fn flumes_listing_unread_at_the_confirm() {
    let (bench, mut plane, _) = held_for_the_runner();
    bench.pass_of(
        PART,
        &bench.flume,
        &mut Unlisting {
            plane: &mut plane,
            flume: &bench.flume,
        },
    );
    assert_eq!(confirmed(&bench), [] as [Vec<String>; 0]);
    bench.flume.listing_as_flume();
    let (passed, _) = bench.pass(&mut plane);
    assert!(passed.reported);
    assert_eq!(confirmed(&bench), [vec![LANDING.to_string()]]);
}

/// A control plane that, as it takes each report, leaves Flume's listing
/// unread from then on.
struct Unlisting<'a> {
    plane: &'a mut Fake,
    flume: &'a fakes::FakeFlume,
}

impl ControlPlane for Unlisting<'_> {
    fn pull(&mut self, hello: &Hello, report: &Report, cause: Cause) -> Result<Pulled, Unread> {
        self.plane.pull(hello, report, cause)
    }

    fn report(&mut self, report: &Report) -> Result<Reported, Unsent> {
        self.flume
            .listing(Err(Unrun("flume was ended: signal: 9".into())));
        self.plane.report(report)
    }

    fn owns(&self, id: &Id) -> bool {
        self.plane.owns(id)
    }

    fn read_through_the_runner(&self) -> bool {
        self.plane.read_through_the_runner()
    }

    fn status_wake_floor(&self) -> Duration {
        self.plane.status_wake_floor()
    }
}

/// A confirmation Flume could not run: the pass says one line, prefixed
/// with the launch's id, naming the record and why, and the next pass,
/// Flume running, confirms the landing.
#[test]
fn a_confirmation_flume_could_not_run() {
    let (bench, mut plane, record) = held_for_the_runner();
    bench
        .flume
        .confirm_answers(LANDING, Err(Unrun("flume was ended: signal: 9".into())));
    let (passed, lines) = bench.pass(&mut plane);
    assert!(passed.reported);
    let unrun =
        format!("a: the ends of {record} could not be confirmed: flume was ended: signal: 9");
    assert_eq!(lines, slice::from_ref(&unrun));
    assert_eq!(confirmed(&bench), [vec![LANDING.to_string()]]);
    bench.flume.confirm_as_flume(LANDING);
    let (_, lines) = bench.pass(&mut plane);
    assert_eq!(lines, [] as [String; 0]);
    assert_eq!(confirmed(&bench), [vec![LANDING.to_string()]]);
    assert!(
        bench.flume.entry(&place_of("a")).is_none(),
        "Flume holds the record no more"
    );
}

/// A confirmation Flume refuses: the pass says one line, prefixed with
/// the launch's id, naming the record and Flume's words, and the next
/// pass confirms the landing again.
#[test]
fn a_confirmation_flume_refuses() {
    let (bench, mut plane, record) = held_for_the_runner();
    bench.flume.confirm_answers(
        LANDING,
        Ok(Reply::Refused("the host's state is held by another".into())),
    );
    let refused = format!(
        "a: Flume refused to confirm the ends of {record} as boomdrive: \
         the host's state is held by another"
    );
    let (_, lines) = bench.pass(&mut plane);
    assert_eq!(lines, slice::from_ref(&refused));
    assert_eq!(confirmed(&bench), [vec![LANDING.to_string()]]);
    let (_, lines) = bench.pass(&mut plane);
    assert_eq!(lines, slice::from_ref(&refused));
    assert_eq!(
        confirmed(&bench),
        [vec![LANDING.to_string()]],
        "confirmed again"
    );
}

/// A landing told once: the keeper is told of a place's landing at the
/// pass that first sees it, and at no later pass, the place's tidying
/// included.
#[test]
fn a_landing_told_once() {
    let bench = Bench::new();
    let mut plane = Fake::holding(vec![Want::Offer(offer("a", "a"))]);
    bench.pass(&mut plane);
    assert_eq!(bench.landings(), [] as [String; 0]);
    bench.flume.land(&place_of("a"));
    bench.pass(&mut plane);
    assert_eq!(bench.landings(), [KEPT]);
    bench.pass(&mut plane);
    bench.flume.tidy(&place_of("a"));
    bench.pass(&mut plane);
    assert_eq!(bench.landings(), [] as [String; 0]);
}

/// The repository a test drains.
const KIT: &str = "example/kit";

/// A bench that launched `a` at its place in `repository`, its clone made,
/// and carried its status, the control plane holding it.
fn launched_in(repository: &str) -> (Bench, Fake) {
    let bench = Bench::new();
    bench.clones.ready(repository, &bench.container(repository));
    let mut a = offer("a", "a");
    a.launch.repository = repository.to_string();
    let mut plane = Fake::holding(vec![Want::Offer(a)]);
    bench.pass(&mut plane);
    assert!(carried(&bench, "a").listed);
    (bench, plane)
}

/// The `status <place>` calls made of the fake Flume since last asked:
/// none of a pass's, which carries each place's status from its listing.
fn asked(bench: &Bench) -> Vec<Call> {
    bench
        .flume
        .take_calls()
        .into_iter()
        .filter(|call| matches!(call, Call::StatusOf(..)))
        .collect()
}

/// A place in a repository drained, and a landing in a repository not
/// kept: a launch's place is followed to its end through its repository's
/// clone, which the runner drains once the configuration drops it, its
/// landing and its tidied record carried from the listing, no
/// `flume status <place>` run, and no keeper told.
#[test]
fn a_place_in_a_repository_drained() {
    let (bench, mut plane) = launched_in(KIT);
    bench.clones.drop_named(KIT);
    bench.flume.take_calls();
    let place = place_of("a");
    bench.flume.land(&place);
    let (_, lines) = bench.pass(&mut plane);
    assert_eq!(lines, [] as [String; 0]);
    assert_eq!(plane.hellos()[1].draining, [KIT]);
    assert_eq!(asked(&bench), [] as [Call; 0]);
    let landed: Value = serde_json::from_str(&carried(&bench, "a").text).unwrap();
    assert_eq!(
        landed["status"]["places"],
        json!([bench.flume.entry(&place).expect("Flume lists it")]),
        "the place's entry in the listing"
    );
    assert_eq!(
        landed["status"]["places"][0]["phase"]["over"]["over"],
        json!({ "landed": { "commit": "c0ffee" } })
    );
    assert_eq!(bench.landings(), [] as [String; 0], "no keeper told");

    bench.flume.tidy_pending(&place, 1793559694);
    bench.pass(&mut plane);
    assert_eq!(asked(&bench), [] as [Call; 0]);
    let tidied = carried(&bench, "a");
    assert!(tidied.listed);
    let tidied: Value = serde_json::from_str(&tidied.text).unwrap();
    assert_eq!(
        tidied["status"]["places"],
        json!([bench.flume.entry(&place).expect("Flume keeps its record")]),
        "the record's entry in the listing"
    );
    let entry = &tidied["status"]["places"][0];
    assert_eq!(entry["place"], format!("{place}@1793559694"));
    assert_eq!(
        entry["phase"]["tidied"]["over"],
        json!({ "landed": { "commit": "c0ffee" } })
    );
    assert_eq!(
        bench.report().launches[&Id::new("a")].answer.place_dir,
        Some(place)
    );
    assert_eq!(bench.landings(), [] as [String; 0], "no keeper told");

    bench.pass(&mut plane);
    assert_eq!(
        plane.hellos()[3].draining,
        [] as [String; 0],
        "a place tidied has ended"
    );
}

/// A place in a repository with no clone: once the runner has no clone of
/// its repository, nothing new of a launch's place is carried from the
/// listing, though its entry there changes, no `flume status <place>` is
/// run, and its last status stands.
#[test]
fn a_place_in_a_repository_with_no_clone() {
    let (bench, mut plane) = launched_in("example/old-kit");
    let before = carried(&bench, "a");
    bench.clones.gone("example/old-kit");
    bench.flume.take_calls();
    bench.flume.land(&place_of("a"));
    let (passed, lines) = bench.pass(&mut plane);
    assert!(passed.reported);
    assert_eq!(lines, [] as [String; 0]);
    assert_eq!(asked(&bench), [] as [Call; 0]);
    assert_eq!(carried(&bench, "a"), before);
    assert_eq!(bench.landings(), [] as [String; 0]);
}

/// The user's own place: a place with no mark, and one marked for a
/// launch the runner does not hold, are read in the listing and left
/// alone.
#[test]
fn the_users_own_place() {
    let bench = Bench::new();
    bench
        .flume
        .stand(json!({ "place": "/places/mine", "phase": "live", "mark": null }));
    bench
        .flume
        .stand(json!({ "place": "/places/theirs", "phase": "live", "mark": "boomdrive:work/3" }));
    let mut plane = Fake::holding(vec![Want::Offer(offer("a", "a"))]);
    bench.pass(&mut plane);
    bench.flume.land("/places/mine");
    bench.pass(&mut plane);
    for call in bench.flume.calls() {
        let named = match &call {
            Call::Act(place, _) | Call::StatusOf(place) => Some(place.as_str()),
            Call::Launch(_) | Call::Status | Call::Confirm(..) => None,
        };
        assert!(
            !matches!(named, Some("/places/mine" | "/places/theirs")),
            "{call:?}"
        );
    }
    let report = bench.report();
    assert_eq!(report.launches.keys().collect::<Vec<_>>(), [&Id::new("a")]);
    assert_eq!(bench.landings(), [] as [String; 0]);
}

/// A launch said: a pass that launches says one line, prefixed with the
/// launch's id, naming its place.
#[test]
fn a_launch_said() {
    let bench = Bench::new();
    let mut plane = Fake::holding(vec![Want::Offer(offer("home/12", "a"))]);
    let (_, lines) = bench.pass(&mut plane);
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].starts_with("home/12: "));
    assert!(lines[0].contains(&place_of("a")));
}

/// A quiet pass: a pass that launches and acts on nothing new says
/// nothing.
#[test]
fn a_quiet_pass() {
    let bench = Bench::new();
    let mut plane = Fake::holding(vec![
        Want::Offer(offer("a", "a")),
        fakes::act("a/priority", "a", boomdrive_control::ActSort::Priority(3)),
    ]);
    let (_, lines) = bench.pass(&mut plane);
    assert_eq!(lines.len(), 2, "{lines:?}");
    for _ in 0..2 {
        let (passed, lines) = bench.pass(&mut plane);
        assert_eq!(lines, [] as [String; 0]);
        assert!(passed.reported);
    }
}
