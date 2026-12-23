//! Offers taken, left or refused for their repository and clone, and
//! launched into one `flume launch` whose answer is Flume's. The hello
//! names the repositories kept, their drives, statuses and tools, and
//! each drive's target. A pull that cannot be read launches nothing, a
//! report not sent is sent at the next pass, and an offer's lease is kept
//! with its answer. A clone's keep and a launch into it take turns on the
//! clone's lock, and a launch finds its clone again under the lock. A
//! repository the configuration drops while a place the runner launched
//! there has not ended is drained, and nothing more is launched there.

mod fakes;

use boomdrive::config::Address;
use boomdrive::flume::{Cli, HostVersion, Reply};
use boomdrive_control::fake::Fake;
use boomdrive_control::{
    AgentSetting, Answer, At, Capacity, Cause, Command, CommandSort, Id, Inbox, KeptRepository,
    Launched, Lease, Offer, Outcome, Report, RepositoryStatus, ToolVersion, Want,
};
use fakes::{fixture, offer, place_of, Bench, Call, Stub, KEPT};
use serde_json::json;
use std::collections::BTreeMap;
use std::fs;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::thread;
use std::time::Duration;

fn id(text: &str) -> Id {
    Id::new(text)
}

/// The answer the report file holds for `launch`.
fn outcome(bench: &Bench, launch: &str) -> Option<Outcome> {
    let report = boomdrive::report::read(&bench.report_file()).expect("the file reads")?;
    Some(report.launches.get(&id(launch))?.answer.outcome)
}

/// `words` as a call's arguments.
fn argv(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| word.to_string()).collect()
}

/// Repositories kept: the hello names each repository whose clone is
/// made, and not one whose clone is not yet made.
#[test]
fn repositories_kept() {
    let bench = Bench::new();
    bench.clones.not_yet("example/crew");
    let mut plane = Fake::new();
    bench.pass(&mut plane);
    assert_eq!(plane.hellos()[0].repositories, [KEPT]);
}

/// One pass, as `run --once` makes it, tells its pull of no change of
/// Flume's status.
#[test]
fn one_pass_is_told_of_no_change() {
    let bench = Bench::new();
    let mut plane = Fake::new();
    bench.pass(&mut plane);
    assert_eq!(plane.causes(), [Cause::Other]);
}

/// Each drive's repositories with their folders, with carry.rs's
/// `each_drive_names_its_repositories_whose_clones_are_made`: the hello
/// names each drive with each repository whose clone is made, at its
/// container, and no drive names a repository not yet made or dropped.
#[test]
fn each_drives_repositories_with_their_folders() {
    let bench = Bench::new();
    bench.clones.not_yet("example/crew");
    bench
        .clones
        .ready_in("example/app", &bench.container("example/app"), "work");
    bench
        .clones
        .ready("example/kit", &bench.container("example/kit"));
    bench.clones.drop_named("example/kit");
    let mut plane = Fake::new();
    bench.pass(&mut plane);
    let drives = &plane.hellos()[0].drives;
    let kept = |address: &str| KeptRepository {
        address: address.to_string(),
        container_dir: bench.container(address).to_string_lossy().into_owned(),
    };
    assert_eq!(
        drives,
        &BTreeMap::from([
            ("home".to_string(), vec![kept(KEPT)]),
            ("work".to_string(), vec![kept("example/app")]),
        ])
    );
    assert!(
        drives
            .values()
            .flatten()
            .all(|kept| kept.address != "example/kit" && kept.address != "example/crew"),
        "{drives:?}"
    );
}

/// Each kept repository's status, as Flume gave it: each status the pass
/// reads names the folder of each clone made, once each and in order; the
/// hello names `agentplot/flume`'s status as Flume printed its item, and
/// `example/app`'s, which Flume's status does not name, missing, with
/// words saying so.
#[test]
fn each_kept_repositorys_status_as_flume_gave_it() {
    let bench = Bench::new();
    bench
        .clones
        .ready_in("example/app", &bench.container("example/app"), "work");
    let folder = |address: &str| bench.container(address).to_string_lossy().into_owned();
    let item = json!({
        "binding": { "read": {
            "branch": "main", "revision": "4f1c2a9e0b7d4c3a2f1e0d9c8b7a6f5e4d3c2b1a",
            "from": "origin", "declaration": ".config/flume.toml",
            "binding": { "place": null, "change": "openspec", "merge_queue": "sluice" },
        } },
        "merge_queue": { "profile": "sluice", "ready": false, "words": "sluice does not land main" },
        "kinds": [{ "kind": "flume/fix@1", "lands": true, "refused": "no merge queue lands it" }],
    });
    bench.flume.repository_answers(&folder(KEPT), item.clone());
    let mut plane = Fake::new();
    bench.pass(&mut plane);

    let mut folders = vec![folder(KEPT), folder("example/app")];
    folders.sort();
    let named = bench.flume.named();
    assert!(!named.is_empty(), "the pass read Flume's status");
    assert!(named.iter().all(|asked| *asked == folders), "{named:?}");
    let statuses = &plane.hellos()[0].repository_statuses;
    assert_eq!(
        statuses.keys().collect::<Vec<_>>(),
        [KEPT, "example/app"],
        "{statuses:?}"
    );
    let RepositoryStatus::Printed(text) = &statuses[KEPT] else {
        panic!("{statuses:?}");
    };
    let mut printed = item;
    printed["repository"] = json!(folder(KEPT));
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(text).unwrap(),
        printed
    );
    assert_eq!(
        statuses["example/app"],
        RepositoryStatus::Missing(
            "Flume's status names no status of the repository's clone".to_string()
        )
    );
}

/// A status Flume refused gives no repository's status: where Flume
/// refuses its status, each kept repository's status is missing, with
/// Flume's words.
#[test]
fn a_status_flume_refused_gives_no_repositorys_status() {
    let bench = Bench::new();
    bench
        .flume
        .listing(Ok(Reply::Refused("no store".to_string())));
    let mut plane = Fake::new();
    bench.pass(&mut plane);
    assert_eq!(
        plane.hellos()[0].repository_statuses,
        BTreeMap::from([(
            KEPT.to_string(),
            RepositoryStatus::Missing("no store".to_string())
        )])
    );
}

/// A tool missing: the hello names the missing tool's version as missing,
/// beside each other tool's as printed, and the offer is still launched.
#[test]
fn a_tool_missing() {
    let bench = Bench::new();
    bench.tools.missing("sluice");
    let mut plane = Fake::holding(vec![Want::Offer(offer("home/1", "a"))]);
    bench.pass(&mut plane);
    let tools = &plane.hellos()[0].tool_versions;
    assert!(
        matches!(tools["sluice"], ToolVersion::Missing(_)),
        "{tools:?}"
    );
    assert_eq!(tools["flume"], ToolVersion::Printed("flume 1.0.0".into()));
    assert_eq!(tools.keys().collect::<Vec<_>>(), ["flume", "git", "sluice"]);
    assert_eq!(outcome(&bench, "home/1"), Some(Outcome::Launched));
}

/// Streams as Flume printed them: the hello's capacity holds the host's
/// running, bound, room and streams as Flume printed them, and nothing of
/// its pools.
#[test]
fn streams_as_flume_printed_them() {
    let bench = Bench::new();
    let streams = r#"[ {"name":"wide", "priority":5,"running":2,"bound":3,"room":1,"queue":[]},{"name":"work","priority":0,"running":1,"bound":1,"room":0,"queue":[]} ]"#;
    let listing = format!(
        r#"{{"status":{{"places":[],"host":{{"running": 3,"bound":null,"room": null,"queue":[],"streams":{streams},"pools":[{{"name":"pool-a","accounts":["pool-a-1"]}}],"addresses":[],"bases":[],"terminal_kept":false}}}}}}"#
    ) + "\n";
    bench.flume.listing(Ok(Reply::Given(listing)));
    let mut plane = Fake::new();
    bench.pass(&mut plane);
    let hello = &plane.hellos()[0];
    let Capacity::Printed(part) = &hello.capacity else {
        panic!("no capacity: {:?}", hello.capacity);
    };
    assert_eq!(
        (&*part.running, &*part.bound, &*part.room, &*part.streams),
        ("3", "null", "null", streams)
    );
    let text = serde_json::to_string(hello).unwrap();
    assert!(!text.contains("pool-a"), "{text}");
}

/// A repository not kept: an offer for a repository the configuration
/// does not keep is refused, with words naming it, and nothing is
/// launched.
#[test]
fn a_repository_not_kept() {
    let bench = Bench::new();
    let mut sluice = offer("home/1", "a");
    sluice.launch.repository = "agentplot/sluice".into();
    let mut plane = Fake::holding(vec![Want::Offer(sluice)]);
    let (_, lines) = bench.pass(&mut plane);
    let answer = &bench.report().launches[&id("home/1")].answer;
    assert_eq!(answer.outcome, Outcome::Refused);
    assert_eq!(
        answer.words.as_deref(),
        Some("this host's configuration does not keep agentplot/sluice")
    );
    assert_eq!(bench.flume.commands(), []);
    assert_eq!(
        lines,
        ["home/1: refused: this host's configuration does not keep agentplot/sluice"]
    );
}

/// A clone not yet made: an offer into a repository whose clone is not
/// yet made is left unanswered, and launched into the clone's container
/// at the pass after the clone is made.
#[test]
fn a_clone_not_yet_made() {
    let bench = Bench::new();
    bench.clones.not_yet("example/crew");
    let mut crew = offer("home/1", "a");
    crew.launch.repository = "example/crew".into();
    let mut plane = Fake::holding(vec![Want::Offer(crew)]);
    let (_, lines) = bench.pass(&mut plane);
    assert_eq!(outcome(&bench, "home/1"), None);
    assert_eq!(bench.flume.commands(), []);
    assert_eq!(lines, [] as [String; 0]);
    let container = bench.container("example/crew");
    bench.clones.ready("example/crew", &container);
    bench.pass(&mut plane);
    assert_eq!(outcome(&bench, "home/1"), Some(Outcome::Launched));
    let launches = bench.flume.launches();
    assert_eq!(launches.len(), 1);
    assert_eq!(launches[0].container_dir, container);
}

/// A unit's launch, over Flume's own command line: the launch passes each
/// field of the offer as its flag, names the runner a recipient after the
/// offer's own, gives the brief in a file, and marks the place with the
/// offer's id.
#[test]
fn a_units_launch() {
    let bench = Bench::new();
    let container = bench.container("example/crew");
    bench.clones.ready("example/crew", &container);
    let stub = Stub::new();
    stub.answers("launch", "launch.json", 0);
    let mut unit = offer("home/12", "a");
    unit.launch.repository = "example/crew".into();
    unit.launch.base = Some("bolt/x".into());
    unit.launch.stream = Some("home".into());
    unit.launch.priority = Some(4);
    unit.launch.intent = Some("home/x".into());
    unit.launch.recipients = vec!["home/planner".into()];
    unit.launch.brief = Some("Parse the input.".into());
    let mut plane = Fake::holding(vec![Want::Offer(unit)]);
    bench.pass_over(&Cli::new(stub.program(), bench.run()), &mut plane);
    let brief_file = bench.control_dir().join("briefs/boomdrive%3Ahome%2F12.md");
    let launches: Vec<_> = stub
        .calls()
        .into_iter()
        .filter(|call| call[1] == "launch")
        .collect();
    assert_eq!(
        launches,
        [argv(&[
            "--json",
            "launch",
            "--repository",
            container.to_str().unwrap(),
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
            "--priority",
            "4",
            "--intent",
            "home/x",
            "--recipient",
            "home/planner",
            "--recipient",
            "boomdrive",
            "--brief-file",
            brief_file.to_str().unwrap(),
            "--mark",
            "boomdrive:home/12",
        ])]
    );
    let n = stub.call_of("launch").unwrap();
    assert_eq!(
        stub.read(&format!("brief-{n}")).as_deref(),
        Some("Parse the input.")
    );
}

/// A launch naming no stream, priority or intent passes none of their
/// flags to Flume.
#[test]
fn a_launch_naming_no_stream_priority_or_intent() {
    let bench = Bench::new();
    let stub = Stub::new();
    stub.answers("launch", "launch.json", 0);
    let mut fix = offer("home/13", "b");
    fix.launch.kind = "fix".into();
    let mut plane = Fake::holding(vec![Want::Offer(fix)]);
    bench.pass_over(&Cli::new(stub.program(), bench.run()), &mut plane);
    let n = stub.call_of("launch").expect("a launch");
    let call = &stub.calls()[n - 1];
    for flag in ["--stream", "--priority", "--intent"] {
        assert!(!call.iter().any(|arg| arg == flag), "{flag} in {call:?}");
    }
    assert_eq!(
        call[..10],
        argv(&[
            "--json",
            "launch",
            "--repository",
            bench.container(KEPT).to_str().unwrap(),
            "--kind",
            "fix",
            "--name",
            "b",
            "--drive",
            "local",
        ])
    );
}

/// The line said of the drive `drive` naming the cloud drive `id`, which
/// no attachment of the host names.
fn unattached(drive: &str, id: &str) -> String {
    format!(
        "boomdrive: home: the drive {drive} names the cloud drive {id}, which no attachment of \
         the host names, so each place of it goes to the drive local"
    )
}

/// Each launch's name and drive, as the fake Flume was asked them, sorted
/// by name, since the launches of one pass run side by side.
fn drives(bench: &Bench) -> Vec<(String, String)> {
    let mut drives: Vec<(String, String)> = bench
        .flume
        .launches()
        .into_iter()
        .map(|args| (args.name, args.drive))
        .collect();
    drives.sort();
    drives
}

/// A drive whose cloud drive is attached, over Flume's own command line:
/// the launch names `--drive drv-a` after its name, and nothing is said
/// of the drive.
#[test]
fn a_drive_whose_cloud_drive_is_attached() {
    let bench = Bench::new();
    bench.clones.cloud_id("home", Some("drv-a"));
    bench.attach("acct-1", &["drv-a"]);
    let stub = Stub::new();
    stub.answers("launch", "launch.json", 0);
    let mut plane = Fake::holding(vec![Want::Offer(offer("home/12", "a"))]);
    let lines = bench
        .pass_over(&Cli::new(stub.program(), bench.run()), &mut plane)
        .1;
    let n = stub.call_of("launch").expect("a launch");
    let call = &stub.calls()[n - 1];
    assert_eq!(
        call[6..10],
        argv(&["--name", "a", "--drive", "drv-a"]),
        "{call:?}"
    );
    assert!(
        !lines.iter().any(|line| line.contains("cloud drive")),
        "{lines:?}"
    );
}

/// Each drive to its own cloud drive: where two drives each name a cloud
/// drive that an attachment names, each drive's launch names its own,
/// and nothing is said of either.
#[test]
fn each_drive_to_its_own_cloud_drive() {
    let bench = Bench::new();
    bench
        .clones
        .ready_in("example/crew", &bench.container("example/crew"), "work");
    bench.clones.cloud_id("home", Some("drv-a"));
    bench.clones.cloud_id("work", Some("drv-b"));
    bench.attach("acct-1", &["drv-a"]);
    bench.attach("acct-2", &["drv-b"]);
    let mut plane = Fake::holding(vec![
        Want::Offer(offer_in("a", "a", KEPT)),
        Want::Offer(offer_in("b", "b", "example/crew")),
    ]);
    let (_, lines) = bench.pass(&mut plane);
    assert_eq!(
        drives(&bench),
        [
            ("a".to_string(), "drv-a".to_string()),
            ("b".to_string(), "drv-b".to_string()),
        ]
    );
    assert!(
        !lines.iter().any(|line| line.contains("cloud drive")),
        "{lines:?}"
    );
}

/// A drive that names no cloud drive on an attached host says nothing:
/// the launch names `local`, and nothing is said of the drive.
#[test]
fn a_drive_that_names_no_cloud_drive_on_an_attached_host() {
    let bench = Bench::new();
    bench
        .clones
        .ready_in("example/crew", &bench.container("example/crew"), "garden");
    bench.attach("acct-1", &["drv-a"]);
    let mut plane = Fake::holding(vec![Want::Offer(offer_in("a", "a", "example/crew"))]);
    let (_, lines) = bench.pass(&mut plane);
    assert_eq!(drives(&bench), [("a".to_string(), "local".to_string())]);
    assert!(
        !lines.iter().any(|line| line.contains("garden")),
        "{lines:?}"
    );
}

/// An attachment made while the runner runs: the attachments are read at
/// each launch's turn.
#[test]
fn an_attachment_made_while_the_runner_runs() {
    let bench = Bench::new();
    bench.clones.cloud_id("home", Some("drv-a"));
    let mut plane = Fake::holding(vec![Want::Offer(offer("a", "a"))]);
    bench.pass(&mut plane);
    bench.attach("acct-1", &["drv-a"]);
    plane.set_wants(vec![
        Want::Offer(offer("a", "a")),
        Want::Offer(offer("b", "b")),
    ]);
    bench.pass(&mut plane);
    assert_eq!(
        drives(&bench),
        [
            ("a".to_string(), "local".to_string()),
            ("b".to_string(), "drv-a".to_string()),
        ]
    );
}

/// A cloud id written while the runner runs: the drive's `cloud_id`, set
/// between two passes as a configuration read at the later pass names it,
/// is taken at that pass's launch.
#[test]
fn a_cloud_id_set_between_two_passes() {
    let bench = Bench::new();
    bench.attach("acct-1", &["drv-a"]);
    let mut plane = Fake::holding(vec![Want::Offer(offer("a", "a"))]);
    bench.pass(&mut plane);
    bench.clones.cloud_id("home", Some("drv-a"));
    plane.set_wants(vec![
        Want::Offer(offer("a", "a")),
        Want::Offer(offer("b", "b")),
    ]);
    bench.pass(&mut plane);
    assert_eq!(
        drives(&bench),
        [
            ("a".to_string(), "local".to_string()),
            ("b".to_string(), "drv-a".to_string()),
        ]
    );
}

/// The repository the drive `afterthought` keeps in the tests of the
/// cloud drive a drive takes.
const SWANCLOUD: &str = "afterthought/swancloud";

/// A bench whose drive `afterthought` keeps [`SWANCLOUD`], made, and names
/// no `cloud_id`.
fn afterthought() -> Bench {
    let bench = Bench::new();
    bench
        .clones
        .ready_in(SWANCLOUD, &bench.container(SWANCLOUD), "afterthought");
    bench
}

/// A launch into the cloud drive its drive takes: `acct-1/host.toml`
/// names `drv-b` as `Afterthought` and registers [`SWANCLOUD`] to it, so
/// `afterthought` takes `drv-b`, and the launch names it, saying nothing
/// of the drive.
#[test]
fn a_launch_into_the_cloud_drive_its_drive_takes() {
    let bench = afterthought();
    bench.attach_registered(
        "acct-1",
        &[("drv-b", Some("Afterthought"))],
        &[("drv-b", &[SWANCLOUD])],
    );
    bench.read_registered();
    let mut plane = Fake::holding(vec![Want::Offer(offer_in("a", "a", SWANCLOUD))]);
    let (_, lines) = bench.pass(&mut plane);
    assert_eq!(drives(&bench), [("a".to_string(), "drv-b".to_string())]);
    assert!(
        !lines.iter().any(|line| line.contains("cloud drive")),
        "{lines:?}"
    );
}

/// No launch goes to a cloud drive by its name: `acct-1/host.toml` names
/// `drv-b` as `Afterthought` and registers none of `afterthought`'s
/// repositories, so the launch names `local`, and nothing is said of the
/// drive.
#[test]
fn no_launch_goes_to_a_cloud_drive_by_its_name() {
    let bench = afterthought();
    bench.attach_registered(
        "acct-1",
        &[("drv-b", Some("Afterthought"))],
        &[("drv-b", &["example/openmob"])],
    );
    bench.read_registered();
    let mut plane = Fake::holding(vec![Want::Offer(offer_in("a", "a", SWANCLOUD))]);
    let (_, lines) = bench.pass(&mut plane);
    assert_eq!(drives(&bench), [("a".to_string(), "local".to_string())]);
    assert!(
        !lines.iter().any(|line| line.contains("afterthought")),
        "{lines:?}"
    );
}

/// A tied drive's launch: `home` keeps [`KEPT`] and `example/crew`,
/// `drv-a` registers the one and `drv-b` the other, so `home` takes
/// neither, and the launch in [`KEPT`] names `local`.
#[test]
fn a_tied_drives_launch() {
    let bench = Bench::new();
    bench
        .clones
        .ready_in("example/crew", &bench.container("example/crew"), "home");
    bench.attach_registered(
        "acct-1",
        &[("drv-a", None), ("drv-b", None)],
        &[("drv-a", &[KEPT]), ("drv-b", &["example/crew"])],
    );
    bench.read_registered();
    let mut plane = Fake::holding(vec![Want::Offer(offer_in("a", "a", KEPT))]);
    bench.pass(&mut plane);
    assert_eq!(drives(&bench), [("a".to_string(), "local".to_string())]);
}

/// A cloud id wins over the cloud drive a drive takes: `afterthought`
/// takes `drv-b`; once the local layer says `cloud_id = "drv-c"` in it, a
/// launch at a later pass names `drv-c`.
#[test]
fn a_cloud_id_wins_over_the_cloud_drive_a_drive_takes() {
    let bench = afterthought();
    bench.attach_registered(
        "acct-1",
        &[("drv-b", Some("Afterthought")), ("drv-c", None)],
        &[("drv-b", &[SWANCLOUD])],
    );
    bench.read_registered();
    let mut plane = Fake::holding(vec![Want::Offer(offer_in("a", "a", SWANCLOUD))]);
    bench.pass(&mut plane);
    bench.clones.cloud_id("afterthought", Some("drv-c"));
    bench.read_registered();
    plane.set_wants(vec![
        Want::Offer(offer_in("a", "a", SWANCLOUD)),
        Want::Offer(offer_in("b", "b", SWANCLOUD)),
    ]);
    bench.pass(&mut plane);
    assert_eq!(
        drives(&bench),
        [
            ("a".to_string(), "drv-b".to_string()),
            ("b".to_string(), "drv-c".to_string()),
        ]
    );
}

/// A taken cloud drive whose attachment is gone: a keeping pass reads
/// `afterthought` as taking `drv-b`, `acct-1/host.toml` is then removed,
/// and a launch before the next keeping pass names `local`, saying one
/// line naming `afterthought`, `drv-b` and `local`.
#[test]
fn a_taken_cloud_drive_whose_attachment_is_gone() {
    let bench = afterthought();
    bench.attach_registered(
        "acct-1",
        &[("drv-b", Some("Afterthought"))],
        &[("drv-b", &[SWANCLOUD])],
    );
    bench.read_registered();
    fs::remove_file(bench.dir.path().join("accounts/acct-1/host.toml")).expect("removed");
    let mut plane = Fake::holding(vec![Want::Offer(offer_in("a", "a", SWANCLOUD))]);
    let (_, lines) = bench.pass(&mut plane);
    assert_eq!(drives(&bench), [("a".to_string(), "local".to_string())]);
    let line = unattached("afterthought", "drv-b");
    assert_eq!(
        lines.iter().filter(|said| **said == line).count(),
        1,
        "{lines:?}"
    );
}

/// Said once while it stands: two launches in turn of a drive whose
/// `cloud_id` no attachment names each name `local`, and only the first
/// says the line.
#[test]
fn said_once_while_it_stands() {
    let bench = Bench::new();
    bench.clones.cloud_id("home", Some("drv-a"));
    let mut plane = Fake::holding(vec![Want::Offer(offer("a", "a"))]);
    let (_, first) = bench.pass(&mut plane);
    plane.set_wants(vec![
        Want::Offer(offer("a", "a")),
        Want::Offer(offer("b", "b")),
    ]);
    let (_, second) = bench.pass(&mut plane);
    assert_eq!(
        drives(&bench),
        [
            ("a".to_string(), "local".to_string()),
            ("b".to_string(), "local".to_string()),
        ]
    );
    let line = unattached("home", "drv-a");
    assert_eq!(
        first.iter().filter(|said| **said == line).count(),
        1,
        "{first:?}"
    );
    assert!(
        !second.iter().any(|said| said.contains("cloud drive")),
        "{second:?}"
    );
}

/// Each drive of the hello by its name with its target.
fn targets(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(drive, target)| (drive.to_string(), target.to_string()))
        .collect()
}

/// Each drive's target: `home`, whose `cloud_id` an attachment names, goes
/// to it; `work`, whose `cloud_id` no attachment names, and `garden`, which
/// names none and has no clone made, go to `local`; and the pass, which
/// launches nothing, says no line of `drv-b`.
#[test]
fn each_drives_target() {
    let bench = Bench::new();
    bench.clones.cloud_id("home", Some("drv-a"));
    bench
        .clones
        .ready_in("example/app", &bench.container("example/app"), "work");
    bench.clones.cloud_id("work", Some("drv-b"));
    bench.clones.not_yet_in("example/later", "garden");
    bench.attach("acct-1", &["drv-a"]);
    let mut plane = Fake::new();
    let (_, lines) = bench.pass(&mut plane);
    assert_eq!(
        plane.hellos()[0].targets,
        targets(&[("home", "drv-a"), ("work", "local"), ("garden", "local")])
    );
    assert!(
        !lines.iter().any(|line| line.contains("drv-b")),
        "{lines:?}"
    );
}

/// A taken drive's target: the drive `afterthought`, which names no
/// `cloud_id`, takes `drv-b`, which `acct-1/host.toml` names as
/// `Afterthought` and which registers [`SWANCLOUD`], and goes to it.
#[test]
fn a_taken_drives_target() {
    let bench = afterthought();
    bench.attach_registered(
        "acct-1",
        &[("drv-b", Some("Afterthought"))],
        &[("drv-b", &[SWANCLOUD])],
    );
    bench.read_registered();
    let mut plane = Fake::new();
    bench.pass(&mut plane);
    assert_eq!(
        plane.hellos()[0].targets.get("afterthought"),
        Some(&"drv-b".to_string())
    );
}

/// No drive's target is a cloud drive by its name: the drive
/// `afterthought`, which names no `cloud_id`, goes to `local` where
/// `acct-1/host.toml` names `drv-b` as `Afterthought` and registers none
/// of its repositories.
#[test]
fn no_drives_target_is_a_cloud_drive_by_its_name() {
    let bench = afterthought();
    bench.attach_registered(
        "acct-1",
        &[("drv-b", Some("Afterthought"))],
        &[("drv-b", &["example/openmob"])],
    );
    bench.read_registered();
    let mut plane = Fake::new();
    bench.pass(&mut plane);
    assert_eq!(
        plane.hellos()[0].targets.get("afterthought"),
        Some(&"local".to_string())
    );
}

/// The hello and the launch agree: the hello names `home` going to
/// `drv-a`, and the pass's launch in `home` names `--drive drv-a`.
#[test]
fn the_hello_and_the_launch_agree() {
    let bench = Bench::new();
    bench.clones.cloud_id("home", Some("drv-a"));
    bench.attach("acct-1", &["drv-a"]);
    let mut plane = Fake::holding(vec![Want::Offer(offer("a", "a"))]);
    bench.pass(&mut plane);
    assert_eq!(plane.hellos()[0].targets, targets(&[("home", "drv-a")]));
    assert_eq!(drives(&bench), [("a".to_string(), "drv-a".to_string())]);
}

/// An attachment made while the runner runs names its target at the next
/// pull: a pass with no accounts folder names `home` going to `local`, and
/// the next, once `acct-1/host.toml` names `drv-a`, going to `drv-a`.
#[test]
fn an_attachment_made_while_the_runner_runs_names_its_target_at_the_next_pull() {
    let bench = Bench::new();
    bench.clones.cloud_id("home", Some("drv-a"));
    let mut plane = Fake::new();
    bench.pass(&mut plane);
    bench.attach("acct-1", &["drv-a"]);
    bench.pass(&mut plane);
    let hellos = plane.hellos();
    assert_eq!(hellos[0].targets, targets(&[("home", "local")]));
    assert_eq!(hellos[1].targets, targets(&[("home", "drv-a")]));
}

/// The runner is one more recipient: the pass's launch of an offer naming
/// `home/planner` names the runner after it, and its launch of an offer
/// naming no recipient names none, so Flume's default is its recipient.
#[test]
fn the_runner_is_one_more_recipient() {
    let bench = Bench::new();
    let stub = Stub::new();
    stub.answers("launch", "launch.json", 0);
    let mut named = offer("home/12", "a");
    named.launch.recipients = vec!["home/planner".into()];
    let none = offer("home/13", "b");
    let mut plane = Fake::holding(vec![Want::Offer(named), Want::Offer(none)]);
    bench.pass_over(&Cli::new(stub.program(), bench.run()), &mut plane);
    // The launches run side by side, so the stub's calls are read by the
    // launch each names.
    let mut recipients: Vec<(String, Vec<String>)> = stub
        .calls()
        .into_iter()
        .filter(|call| call[1] == "launch")
        .map(|call| {
            let of = |flag: &str| -> Vec<String> {
                call.windows(2)
                    .filter(|pair| pair[0] == flag)
                    .map(|pair| pair[1].clone())
                    .collect()
            };
            (of("--name").concat(), of("--recipient"))
        })
        .collect();
    recipients.sort();
    assert_eq!(
        recipients,
        [
            ("a".to_string(), argv(&["home/planner", "boomdrive"])),
            ("b".to_string(), Vec::<String>::new()),
        ]
    );
}

/// The words said, once, of a flume host that names the version `0.38.3`
/// in its answer to the runner's hello, naming the least, `flume::LEAST`.
fn below_the_least() -> String {
    let (major, minor, patch) = boomdrive::flume::LEAST;
    format!(
        "boomdrive: home: flume host names the version \"0.38.3\": \
         boomdrive launches with Flume {major}.{minor}.{patch} or later, \
         the first that numbers each end in the host's feed"
    )
}

/// The words said, once, of a flume host that names no version, naming
/// the least, `flume::LEAST`.
fn none_named() -> String {
    let (major, minor, patch) = boomdrive::flume::LEAST;
    format!(
        "boomdrive: home: flume host names no version: \
         boomdrive launches with Flume {major}.{minor}.{patch} or later, \
         the first that numbers each end in the host's feed"
    )
}

/// The version flume host names of the least, `flume::LEAST`.
fn the_least() -> HostVersion {
    let (major, minor, patch) = boomdrive::flume::LEAST;
    HostVersion::Named(format!("{major}.{minor}.{patch}"))
}

/// `version`, as flume host names it in its answer to the runner's hello.
fn named(version: &str) -> HostVersion {
    HostVersion::Named(version.to_string())
}

/// A Flume older than the least: an offer pulled with room for it, while
/// flume host names `0.38.3` in its answer to the runner's hello, is not
/// launched, and has no answer in the report.
#[test]
fn a_flume_older_than_the_least() {
    let bench = Bench::new();
    bench.flume.host_names(named("0.38.3"));
    let mut plane = Fake::holding(vec![Want::Offer(offer("a", "a"))]);
    let (passed, lines) = bench.pass(&mut plane);
    assert!(passed.reported);
    assert_eq!(bench.flume.launches(), []);
    assert_eq!(outcome(&bench, "a"), None);
    assert_eq!(lines, [below_the_least()]);
}

/// A Flume at the least: the same offer, pulled again once flume host
/// names the least, is launched.
#[test]
fn a_flume_at_the_least() {
    let bench = Bench::new();
    bench.flume.host_names(named("0.38.3"));
    let mut plane = Fake::holding(vec![Want::Offer(offer("a", "a"))]);
    bench.pass(&mut plane);
    assert_eq!(outcome(&bench, "a"), None);
    bench.flume.host_names(the_least());
    let (_, lines) = bench.pass(&mut plane);
    assert_eq!(outcome(&bench, "a"), Some(Outcome::Launched));
    let names: Vec<_> = bench.flume.launches().into_iter().map(|a| a.name).collect();
    assert_eq!(names, ["a"]);
    assert_eq!(lines, [format!("a: launched at {}", place_of("a"))]);
}

/// A Flume whose `--version` names no version, as Flume's does from
/// 0.56.0, its revision and its build in place of one, while flume host
/// names `0.57.1`: the offer is launched, since the least is judged by
/// flume host's version alone, and the hello names the line as Flume
/// printed it.
#[test]
fn a_flume_whose_version_line_names_no_version() {
    let bench = Bench::new();
    let line = "flume revision 1a2b3c4, built by rustc 1.92.0";
    bench.tools.prints("flume", line);
    bench.flume.host_names(named("0.57.1"));
    let mut plane = Fake::holding(vec![Want::Offer(offer("a", "a"))]);
    let (_, lines) = bench.pass(&mut plane);
    assert_eq!(outcome(&bench, "a"), Some(Outcome::Launched));
    assert_eq!(lines, [format!("a: launched at {}", place_of("a"))]);
    assert_eq!(
        plane.hellos()[0].tool_versions["flume"],
        ToolVersion::Printed(line.into())
    );
}

/// A flume host that names no version, as one whose package wrote no
/// `flume.version` does: an offer pulled with room for it is not
/// launched, and has no answer in the report
/// (a-tool-reads-its-version-from-the-package-that-installed-it).
#[test]
fn a_flume_host_that_names_no_version() {
    let bench = Bench::new();
    bench.flume.host_names(HostVersion::Unnamed);
    let mut plane = Fake::holding(vec![Want::Offer(offer("a", "a"))]);
    let (passed, lines) = bench.pass(&mut plane);
    assert!(passed.reported);
    assert_eq!(bench.flume.launches(), []);
    assert_eq!(outcome(&bench, "a"), None);
    assert_eq!(lines, [none_named()]);
}

/// No flume host: where none answers the pass's status read, nothing is
/// judged, and a launch of the offer is tried, as for a missing Flume,
/// whatever `flume --version` printed.
#[test]
fn no_flume_host_tries_the_launch() {
    let bench = Bench::new();
    bench.tools.prints("flume", "flume 0.38.3");
    bench.flume.host_names(HostVersion::Unanswered);
    let mut plane = Fake::holding(vec![Want::Offer(offer("a", "a"))]);
    let (_, lines) = bench.pass(&mut plane);
    let names: Vec<_> = bench.flume.launches().into_iter().map(|a| a.name).collect();
    assert_eq!(names, ["a"]);
    assert_eq!(outcome(&bench, "a"), Some(Outcome::Launched));
    assert_eq!(lines, [format!("a: launched at {}", place_of("a"))]);
}

/// Said once while it lasts: two passes in turn read flume host naming
/// `0.38.3`, an offer pulled at each, and only the first says so.
#[test]
fn said_once_while_it_lasts() {
    let bench = Bench::new();
    bench.flume.host_names(named("0.38.3"));
    let mut plane = Fake::holding(vec![Want::Offer(offer("a", "a"))]);
    let (_, lines) = bench.pass(&mut plane);
    assert_eq!(lines, [below_the_least()]);
    plane.set_wants(vec![
        Want::Offer(offer("a", "a")),
        Want::Offer(offer("b", "b")),
    ]);
    let (_, lines) = bench.pass(&mut plane);
    assert_eq!(lines, [] as [String; 0]);
    assert_eq!(bench.flume.launches(), []);
}

/// A flume host that names none, said once: two passes in turn read
/// flume host naming no version, an offer pulled at each, and only the
/// first says so, naming the least.
#[test]
fn a_flume_host_that_names_none_is_said_once() {
    let bench = Bench::new();
    bench.flume.host_names(HostVersion::Unnamed);
    let mut plane = Fake::holding(vec![Want::Offer(offer("a", "a"))]);
    let (_, lines) = bench.pass(&mut plane);
    assert_eq!(lines, [none_named()]);
    plane.set_wants(vec![
        Want::Offer(offer("a", "a")),
        Want::Offer(offer("b", "b")),
    ]);
    let (_, lines) = bench.pass(&mut plane);
    assert_eq!(lines, [] as [String; 0]);
    assert_eq!(bench.flume.launches(), []);
}

/// A kind named by its identity: the launch passes the identity whole to
/// `--kind`, each agent setting to `--agent`, and no `--kinds`.
#[test]
fn a_kind_named_by_its_identity() {
    let bench = Bench::new();
    let container = bench.container("example/home-blueprints");
    bench.clones.ready("example/home-blueprints", &container);
    let stub = Stub::new();
    stub.answers("launch", "launch.json", 0);
    let mut planner = offer("home/planner/1", "home");
    planner.launch.repository = "example/home-blueprints".into();
    planner.launch.kind = "crew/crew-planner".into();
    planner.launch.agent_settings = vec![AgentSetting {
        field: "model".into(),
        value: "opus".into(),
    }];
    let mut plane = Fake::holding(vec![Want::Offer(planner)]);
    bench.pass_over(&Cli::new(stub.program(), bench.run()), &mut plane);
    let n = stub.call_of("launch").expect("a launch");
    let call = &stub.calls()[n - 1];
    let pairs: Vec<_> = call.windows(2).map(|w| (&*w[0], &*w[1])).collect();
    assert!(pairs.contains(&("--kind", "crew/crew-planner")), "{call:?}");
    assert!(pairs.contains(&("--agent", "model=opus")), "{call:?}");
    assert!(!call.iter().any(|arg| arg == "--kinds"), "{call:?}");
}

/// A launch's environment and brief: every call of Flume runs with
/// `FLUME_RECIPIENT` unset, the launch reads the whole brief from its
/// file, and no brief file is left after.
#[test]
fn a_launchs_environment_and_brief() {
    let bench = Bench::new();
    let stub = Stub::new();
    stub.answers("launch", "launch.json", 0);
    let mut briefed = offer("home/14", "c");
    briefed.launch.brief = Some("Read the words.\n\nAll of them.".into());
    let mut plane = Fake::holding(vec![Want::Offer(briefed)]);
    std::env::set_var("FLUME_RECIPIENT", "someone/else");
    bench.pass_over(&Cli::new(stub.program(), bench.run()), &mut plane);
    std::env::remove_var("FLUME_RECIPIENT");
    let n = stub.call_of("launch").expect("a launch");
    for m in 1..=stub.calls().len() {
        assert_eq!(
            stub.read(&format!("recipient-{m}")).as_deref(),
            Some("unset\n")
        );
    }
    assert_eq!(
        stub.read(&format!("brief-{n}")).as_deref(),
        Some("Read the words.\n\nAll of them.")
    );
    let briefs = bench.control_dir().join("briefs");
    let left: Vec<_> = fs::read_dir(&briefs)
        .map(|entries| entries.map(|entry| entry.unwrap().path()).collect())
        .unwrap_or_default();
    assert_eq!(left, [] as [std::path::PathBuf; 0]);
}

/// Flume refuses, over Flume 0.4.1's own refusal of a stream it does not
/// declare: the offer is answered refused, with Flume's reason and no
/// place.
#[test]
fn flume_refuses() {
    let bench = Bench::new();
    let stub = Stub::new();
    stub.answers("launch", "launch-refused.json", 1);
    let mut nowhere = offer("home/15", "nowhere");
    nowhere.launch.stream = Some("nosuch".into());
    let mut plane = Fake::holding(vec![Want::Offer(nowhere)]);
    let (_, lines) = bench.pass_over(&Cli::new(stub.program(), bench.run()), &mut plane);
    let reason =
        "the stream nosuch the launch names is not declared by the host's configuration (143)";
    let answer = &bench.report().launches[&id("home/15")].answer;
    assert_eq!(
        (answer.outcome, answer.words.as_deref(), &answer.place_dir),
        (Outcome::Refused, Some(reason), &None)
    );
    assert!(fixture("launch-refused.json").contains(reason));
    assert_eq!(lines, [format!("home/15: refused by Flume: {reason}")]);
}

/// Flume is not there: the pass still reports, the offer is left
/// unanswered, the hello's capacity is missing and one line says why;
/// once Flume is there, the next pass launches the offer.
#[test]
fn flume_is_not_there() {
    let bench = Bench::new();
    let stub = Stub::absent();
    let mut plane = Fake::holding(vec![Want::Offer(offer("home/16", "d"))]);
    let flume = Cli::new(stub.program(), bench.run());
    let (passed, lines) = bench.pass_over(&flume, &mut plane);
    assert!(passed.reported);
    assert_eq!(outcome(&bench, "home/16"), None);
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(
        lines[0]
            .starts_with("boomdrive: home: Flume's status could not be read: flume could not run:"),
        "{lines:?}"
    );
    assert!(matches!(plane.hellos()[0].capacity, Capacity::Missing(_)));
    stub.write();
    stub.answers("status", "status.json", 0);
    stub.answers("launch", "launch.json", 0);
    let (passed, _) = bench.pass_over(&flume, &mut plane);
    assert!(passed.reported);
    assert_eq!(outcome(&bench, "home/16"), Some(Outcome::Launched));
}

/// A launch Flume could not be run for is kept unanswered, named, and
/// launched at the next pass.
#[test]
fn a_launch_flume_could_not_run() {
    let bench = Bench::new();
    bench.flume.launch_answers(
        "e",
        Err(boomdrive::flume::Unrun("flume was ended: signal: 9".into())),
    );
    let mut plane = Fake::holding(vec![Want::Offer(offer("home/17", "e"))]);
    let (passed, lines) = bench.pass(&mut plane);
    assert!(passed.reported);
    assert_eq!(lines, ["home/17: not launched: flume was ended: signal: 9"]);
    assert!(boomdrive::report::read(&bench.report_file())
        .unwrap()
        .is_none());
}

/// A pull that cannot be read: the pass reports nothing, says one line,
/// and asks Flume for nothing but its status.
#[test]
fn a_pull_that_cannot_be_read() {
    let bench = Bench::new();
    let mut plane = Fake::holding(vec![Want::Offer(offer("home/1", "a"))]);
    plane.refuse_pulls("no network");
    let (passed, lines) = bench.pass(&mut plane);
    assert!(!passed.reported);
    assert_eq!(
        lines,
        ["boomdrive: home: the control plane could not be read: no network"]
    );
    assert_eq!(bench.flume.calls(), [Call::Status]);
    assert_eq!(plane.reports(), [] as [Report; 0]);
}

/// An offer's lease kept with its answer: the report file and each report
/// hold the offer's lease number with its answer, and the next hello
/// names it.
#[test]
fn an_offers_lease_kept_with_its_answer() {
    let bench = Bench::new();
    let mut a = offer("a", "a");
    a.lease = Lease {
        number: 3,
        expires: None,
    };
    let mut plane = Fake::holding(vec![Want::Offer(a)]);
    bench.pass(&mut plane);
    assert_eq!(bench.report().launches[&id("a")].lease.number, 3);
    assert_eq!(plane.reports()[0].launches[&id("a")].lease.number, 3);
    bench.pass(&mut plane);
    assert_eq!(plane.hellos()[1].leases[&id("a")], 3);
    assert_eq!(plane.reports()[1].launches[&id("a")].lease.number, 3);
}

/// A report not sent: the answer is kept in the report file, one line
/// says the report is sent at the next pass, and the next pass sends the
/// same answer with no second launch.
#[test]
fn a_report_not_sent() {
    let bench = Bench::new();
    let mut plane = Fake::holding(vec![Want::Offer(offer("a", "a"))]);
    plane.refuse_reports("offline");
    let (passed, lines) = bench.pass(&mut plane);
    assert!(!passed.reported);
    assert_eq!(plane.reports(), [] as [Report; 0]);
    assert!(lines.contains(
        &"boomdrive: home: the report could not be sent: offline: it is sent at the next pass"
            .to_string()
    ));
    let held = bench.report();
    assert_eq!(held.launches[&id("a")].answer.outcome, Outcome::Launched);
    plane.take_reports();
    bench.pass(&mut plane);
    let reported = &plane.reports()[0].launches[&id("a")];
    assert_eq!(reported.answer, held.launches[&id("a")].answer);
    assert_eq!(bench.flume.launches().len(), 1);
}

/// How long the keeper of these tests holds a clone's lock.
const KEEPING: Duration = Duration::from_millis(300);

/// The keeper, on a thread of its own, holding `address`'s lock among
/// `bench`'s for a while, doing `meanwhile` before it lets it go; given
/// once it holds it.
fn keeping(
    bench: &Bench,
    address: &str,
    meanwhile: impl FnOnce() + Send + 'static,
) -> thread::JoinHandle<()> {
    let locks = Arc::clone(&bench.locks);
    let address = Address::parse(address).unwrap();
    let (held, holding) = mpsc::channel();
    let keeper = thread::spawn(move || {
        let kept = locks.keep(&address);
        held.send(()).unwrap();
        thread::sleep(KEEPING);
        meanwhile();
        drop(kept);
    });
    holding.recv().expect("the keeper holds the lock");
    keeper
}

/// A launch waits for its own repository's fetch alone: the keeper holds
/// `agentplot/flume`'s lock for its fetch, and a pass offers a launch
/// into `agentplot/flume`, then one into `agentplot/sluice`. The launch
/// into `agentplot/sluice` is made at once, and the one into
/// `agentplot/flume` once the fetch is done.
#[test]
fn a_launch_waits_for_its_own_repositorys_fetch_alone() {
    let bench = Bench::new();
    let container = bench.container("agentplot/sluice");
    bench.clones.ready("agentplot/sluice", &container);
    let mut sluice = offer("home/2", "b");
    sluice.launch.repository = "agentplot/sluice".into();
    let mut plane = Fake::holding(vec![Want::Offer(offer("home/1", "a")), Want::Offer(sluice)]);
    let keeper = keeping(&bench, KEPT, || {});

    let began = std::time::Instant::now();
    bench.pass(&mut plane);
    let took = began.elapsed();
    keeper.join().unwrap();

    let launched: Vec<String> = bench
        .flume
        .launches()
        .into_iter()
        .map(|args| args.name)
        .collect();
    assert_eq!(launched, ["b", "a"], "sluice's at once, flume's once kept");
    assert!(took >= KEEPING / 2, "flume's launch waited for the keep");
    assert_eq!(outcome(&bench, "home/1"), Some(Outcome::Launched));
    assert_eq!(outcome(&bench, "home/2"), Some(Outcome::Launched));
}

/// Two parts launch into one clone at once: while `home`'s launch into
/// `agentplot/flume` runs, holding the clone's lock, `work`'s pass offers
/// a launch into it, which is made without waiting for `home`'s to end.
#[test]
fn two_parts_launch_into_one_clone_at_once() {
    let home = Bench::new();
    let mut work = Bench::new();
    work.locks = Arc::clone(&home.locks);
    let mut home_plane = Fake::owning("home/");
    home_plane.set_wants(vec![Want::Offer(offer("home/1", "a"))]);
    let mut work_plane = Fake::owning("work/");
    work_plane.set_wants(vec![Want::Offer(offer("work/1", "b"))]);
    let open = Arc::new(AtomicBool::new(false));
    let opened = Arc::clone(&open);
    home.flume.hold("a", move |_| opened.load(Ordering::SeqCst));
    let control_dir = home.control_dir();
    let carrier = home.carrier("home", &home.flume, &home.sluice, &control_dir);
    let (rang, woke) = mpsc::channel();
    let wake = move || {
        let _ = rang.send(());
    };
    let pause = home.pause();
    boomdrive::hands::carried(
        &home.flume,
        &home.sluice,
        &home.locks,
        &wake,
        pause,
        |underway| {
            carrier.carry_pass(&mut home_plane, underway, Cause::Other, &mut |_| {});
            // home's `flume launch` is running, and holds the clone's lock.
            while !home.flume.launches().iter().any(|args| args.name == "a") {
                thread::sleep(Duration::from_millis(5));
            }
            let (_, during) = work.pass_of("work", &work.flume, &mut work_plane);
            assert_eq!(
                during,
                [format!("work/1: launched at {}", fakes::place_of("b"))]
            );
            assert!(!underway.idle(), "home's launch still runs");
            open.store(true, Ordering::SeqCst);
            let mut lines = Vec::new();
            while !underway.idle() || lines.is_empty() {
                woke.recv_timeout(Duration::from_secs(10)).unwrap();
                carrier.collect(&mut home_plane, underway, &mut |line| lines.push(line));
            }
            assert_eq!(
                lines,
                [format!("home/1: launched at {}", fakes::place_of("a"))]
            );
        },
    );
}

/// A clone let go before the launch: a pass finds `agentplot/flume`'s
/// clone made, and the keeper removes it, as dropped, before the pass
/// takes its lock. The offer is left unanswered, and no `flume launch` is
/// run for it.
#[test]
fn a_clone_let_go_before_the_launch() {
    let bench = Bench::new();
    let container = bench.container(KEPT);
    let mut plane = Fake::holding(vec![Want::Offer(offer("home/1", "a"))]);
    let keeper = keeping(&bench, KEPT, move || {
        fs::remove_dir_all(&container).expect("the clone removed");
    });

    let (_, lines) = bench.pass(&mut plane);
    keeper.join().unwrap();

    assert_eq!(outcome(&bench, "home/1"), None);
    assert!(bench.flume.launches().is_empty());
    assert_eq!(lines, [] as [String; 0]);
}

/// The repository a test drains.
const KIT: &str = "example/kit";

/// An offer `id` of a `change` named `name` in `repository`.
fn offer_in(id: &str, name: &str, repository: &str) -> Offer {
    let mut offer = offer(id, name);
    offer.launch.repository = repository.to_string();
    offer
}

/// A bench that launched `a` at its place in [`KIT`], whose carried status
/// reads it live, and whose configuration then dropped [`KIT`], its clone
/// standing: the runner drains [`KIT`] for `a`.
fn draining() -> (Bench, Fake) {
    let bench = Bench::new();
    bench.clones.ready(KIT, &bench.container(KIT));
    let mut plane = Fake::holding(vec![Want::Offer(offer_in("a", "a", KIT))]);
    bench.pass(&mut plane);
    let a = &bench.report().launches[&id("a")];
    assert_eq!(a.answer.outcome, Outcome::Launched);
    assert!(a.status.as_ref().is_some_and(|status| status.listed));
    bench.clones.drop_named(KIT);
    (bench, plane)
}

/// A launch's repository kept with its answer: the report keeps with each
/// answer the repository its offer named, as named. An answer of before
/// that names none takes it at the next pull of its offer, which launches
/// nothing again, and no later pull changes it.
#[test]
fn a_launchs_repository_kept_with_its_answer() {
    let bench = Bench::new();
    let before = Launched {
        lease: Lease {
            number: 1,
            expires: None,
        },
        repository: None,
        answer: Answer {
            outcome: Outcome::Launched,
            place_dir: Some(place_of("b")),
            words: None,
            at: At::parse("2026-11-01T10:00:00Z").unwrap(),
        },
        status: None,
        entry: None,
        entry_refused: None,
    };
    let of_before = Report {
        launches: BTreeMap::from([(id("b"), before)]),
        ..Report::default()
    };
    boomdrive::report::save(&bench.report_file(), &of_before).unwrap();
    let written = fs::read_to_string(bench.report_file()).unwrap();
    assert!(!written.contains("\"repository\""), "{written}");
    let mut plane = Fake::holding(vec![Want::Offer(offer("a", "a"))]);
    bench.pass(&mut plane);
    let report = bench.report();
    assert_eq!(report.launches[&id("a")].repository.as_deref(), Some(KEPT));
    assert_eq!(report.launches[&id("b")].repository, None);
    let file: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(bench.report_file()).unwrap()).unwrap();
    assert_eq!(file["launches"]["a"]["repository"], json!(KEPT));

    let mut b = offer("b", "b");
    b.launch.repository = "Agentplot/Flume".into();
    plane.set_wants(vec![Want::Offer(offer("a", "a")), Want::Offer(b)]);
    bench.pass(&mut plane);
    let report = bench.report();
    assert_eq!(
        report.launches[&id("b")].repository.as_deref(),
        Some("Agentplot/Flume")
    );
    assert_eq!(report.launches[&id("b")].answer.outcome, Outcome::Launched);
    assert_eq!(bench.flume.launches().len(), 1, "b is not launched again");

    let mut renamed = offer("a", "a");
    renamed.launch.repository = KIT.into();
    plane.set_wants(vec![Want::Offer(renamed)]);
    bench.pass(&mut plane);
    assert_eq!(
        bench.report().launches[&id("a")].repository.as_deref(),
        Some(KEPT),
        "no later pull changes it"
    );
}

/// A repository draining in the hello: once the configuration drops a
/// repository where a launched place has not ended, the next hello names
/// it draining and no longer kept.
#[test]
fn a_repository_draining_in_the_hello() {
    let (bench, mut plane) = draining();
    assert_eq!(plane.hellos()[0].draining, [] as [String; 0]);
    bench.pass(&mut plane);
    let hello = &plane.hellos()[1];
    assert_eq!(hello.draining, [KIT]);
    assert_eq!(hello.repositories, [KEPT]);
}

/// A mark in a repository not kept, in a repository with no clone and in
/// one whose clone stands dropped with nothing launched there: the offer
/// is refused, though Flume holds a place under its mark.
#[test]
fn a_mark_in_a_repository_not_kept() {
    let bench = Bench::new();
    bench.clones.ready(KIT, &bench.container(KIT));
    bench.clones.drop_named(KIT);
    for (id, name) in [("a", "a"), ("b", "b")] {
        bench.flume.stand(json!({
            "place": place_of(name),
            "mark": format!("boomdrive:{id}"),
            "phase": "live",
        }));
    }
    let mut plane = Fake::holding(vec![
        Want::Offer(offer_in("a", "a", "example/old-kit")),
        Want::Offer(offer_in("b", "b", KIT)),
    ]);
    let (_, lines) = bench.pass(&mut plane);
    let report = bench.report();
    for (launch, repository) in [("a", "example/old-kit"), ("b", KIT)] {
        let answer = &report.launches[&id(launch)].answer;
        let words = format!("this host's configuration does not keep {repository}");
        assert_eq!(
            (answer.outcome, answer.words.as_deref(), &answer.place_dir),
            (Outcome::Refused, Some(words.as_str()), &None)
        );
    }
    assert_eq!(bench.flume.commands(), []);
    assert_eq!(
        lines,
        [
            "a: refused: this host's configuration does not keep example/old-kit",
            "b: refused: this host's configuration does not keep example/kit",
        ]
    );
    assert_eq!(plane.hellos()[0].draining, [] as [String; 0]);
}

/// A repository drained: a new offer there is refused, but one whose
/// place Flume's listing holds under its mark is answered launched at it,
/// and an inbox there is answered as one in a repository not kept. A
/// branch command there is refused naming sluice, as every command is,
/// and nothing of the repository is read for it.
#[test]
fn a_repository_drained() {
    let (bench, mut plane) = draining();
    bench.flume.stand(json!({
        "place": place_of("c"),
        "mark": "boomdrive:c",
        "phase": "live",
    }));
    let branch = Want::Command(Command {
        id: id("branch/1"),
        lease: Lease {
            number: 1,
            expires: None,
        },
        what: CommandSort::Branch {
            repository: KIT.to_string(),
            branch: "bolt/x".to_string(),
            from: "main".to_string(),
        },
    });
    let inbox = Want::Inbox(Inbox {
        id: id("inbox/1"),
        repository: KIT.to_string(),
        branch: "inbox".to_string(),
    });
    plane.set_wants(vec![
        Want::Offer(offer_in("a", "a", KIT)),
        Want::Offer(offer_in("b", "b", KIT)),
        Want::Offer(offer_in("c", "c", KIT)),
        branch,
        inbox,
    ]);
    bench.flume.take_calls();
    let (_, lines) = bench.pass(&mut plane);
    let words = "this host's configuration does not keep example/kit";
    let report = bench.report();
    let b = &report.launches[&id("b")].answer;
    assert_eq!(
        (b.outcome, b.words.as_deref()),
        (Outcome::Refused, Some(words))
    );
    let c = &report.launches[&id("c")].answer;
    assert_eq!(
        (c.outcome, c.place_dir.clone()),
        (Outcome::Launched, Some(place_of("c")))
    );
    assert_eq!(report.launches[&id("c")].repository.as_deref(), Some(KIT));
    let refused = "this binary does not carry sluice's commands";
    let command = &report.commands[&id("branch/1")];
    assert_eq!(
        (command.outcome, command.words.as_deref(), &command.text),
        (Outcome::Refused, Some(refused), &None)
    );
    let carried = &report.inboxes[&id("inbox/1")];
    assert_eq!(
        (carried.words.as_deref(), &carried.tip),
        (Some(words), &None)
    );
    assert!(bench.flume.launches().is_empty(), "nothing is launched");
    assert!(lines.contains(&format!("b: refused: {words}")), "{lines:?}");
    assert!(
        lines.contains(&format!("branch/1: refused: {refused}")),
        "{lines:?}"
    );
    assert!(
        lines.contains(&format!("inbox/1: not carried: {words}")),
        "{lines:?}"
    );
    assert_eq!(bench.sluice.calls(), [] as [Vec<String>; 0]);
}
