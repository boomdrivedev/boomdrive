//! Room, read from the `flume --json status` a pass reads before its
//! pull, and counted down as the pass launches: a launch is made only
//! while the stream it runs in has room, or the host where it names none
//! (flume-takes-a-launch-only-under-a-lease-while-its-stream-has-room).
//! Each part's pass counts its own launches against the room its own
//! listing gives, and the runner keeps no count across parts
//! (no-drive-delays-another-drives-work).

mod fakes;

use boomdrive::flume::Reply;
use boomdrive_control::fake::Fake;
use boomdrive_control::{Id, Offer, Outcome, Want};
use fakes::{offer, Bench};
use serde_json::{json, Value};

/// A host part whose own room is `room`, holding `streams`.
fn host(room: Value, streams: Value) -> Value {
    json!({ "running": 1, "bound": null, "room": room, "queue": [], "streams": streams })
}

/// A stream `name` whose room is `room`, its queue holding `queued`
/// places.
fn stream(name: &str, room: Value, queued: usize) -> Value {
    let queue: Vec<Value> = (0..queued)
        .map(|n| json!({ "place": format!("/places/queued-{n}"), "stage": "code", "stream": name }))
        .collect();
    json!({ "name": name, "priority": 0, "running": 1, "bound": 1, "room": room, "queue": queue })
}

/// An offer `id` named `name` that runs in `stream`.
fn in_stream(id: &str, name: &str, stream: Option<&str>) -> Want {
    let mut offer: Offer = offer(id, name);
    offer.launch.stream = stream.map(str::to_string);
    Want::Offer(offer)
}

/// The outcome the report file holds for `launch`, where it answers it.
fn outcome(bench: &Bench, launch: &str) -> Option<Outcome> {
    let report = boomdrive::report::read(&bench.report_file()).unwrap()?;
    Some(report.launches.get(&Id::new(launch))?.answer.outcome)
}

/// Room for one: of two offers into a stream with room for one, the first
/// is launched and the second left unanswered.
#[test]
fn room_for_one() {
    let bench = Bench::new();
    bench
        .flume
        .host(host(json!(null), json!([stream("work", json!(1), 0)])));
    let mut plane = Fake::holding(vec![
        in_stream("home/1", "a", Some("work")),
        in_stream("home/2", "b", Some("work")),
    ]);
    let (_, lines) = bench.pass(&mut plane);
    assert_eq!(outcome(&bench, "home/1"), Some(Outcome::Launched));
    assert_eq!(outcome(&bench, "home/2"), None);
    assert_eq!(bench.flume.launches().len(), 1);
    assert_eq!(lines, ["home/1: launched at /places/a"]);
}

/// Each part counts its own room: `home` and `work` each offer one launch
/// naming no stream, and every listing Flume gives says the host's `room`
/// is 1. Each part launches its own offer, each pass counting only its
/// own launch: where both read one room at once, Flume's own bound holds
/// the later place.
#[test]
fn each_part_counts_its_own_room() {
    let bench = Bench::new();
    bench.flume.host(host(json!(1), json!([])));
    let mut home = Fake::owning("home/");
    home.set_wants(vec![in_stream("home/1", "a", None)]);
    let mut work = Fake::owning("work/");
    work.set_wants(vec![in_stream("work/1", "b", None)]);
    let (_, home_lines) = bench.pass_of("home", &bench.flume, &mut home);
    let (_, work_lines) = bench.pass_of("work", &bench.flume, &mut work);
    assert_eq!(home_lines, ["home/1: launched at /places/a"]);
    assert_eq!(work_lines, ["work/1: launched at /places/b"]);
    assert_eq!(outcome(&bench, "home/1"), Some(Outcome::Launched));
    assert_eq!(outcome(&bench, "work/1"), Some(Outcome::Launched));
}

/// A stream with a queue: an offer into a stream whose queue holds a
/// place is left unanswered, though the stream has room.
#[test]
fn a_stream_with_a_queue() {
    let bench = Bench::new();
    bench
        .flume
        .host(host(json!(null), json!([stream("work", json!(2), 1)])));
    let mut plane = Fake::holding(vec![in_stream("home/1", "a", Some("work"))]);
    let (_, lines) = bench.pass(&mut plane);
    assert_eq!(outcome(&bench, "home/1"), None);
    assert_eq!(bench.flume.commands(), []);
    assert_eq!(lines, [] as [String; 0]);
}

/// A host with no room: an offer is left unanswered, though its stream
/// is unbounded.
#[test]
fn a_host_with_no_room() {
    let bench = Bench::new();
    bench
        .flume
        .host(host(json!(0), json!([stream("work", json!(null), 0)])));
    let mut plane = Fake::holding(vec![in_stream("home/1", "a", Some("work"))]);
    bench.pass(&mut plane);
    assert_eq!(outcome(&bench, "home/1"), None);
    assert_eq!(bench.flume.commands(), []);
}

/// Unbounded: a stream with no bound takes every offer of the pass.
#[test]
fn unbounded() {
    let bench = Bench::new();
    bench.flume.host(host(
        json!(null),
        json!([stream("default", json!(null), 0)]),
    ));
    let mut plane = Fake::holding(vec![
        in_stream("home/1", "a", Some("default")),
        in_stream("home/2", "b", Some("default")),
    ]);
    bench.pass(&mut plane);
    assert_eq!(outcome(&bench, "home/1"), Some(Outcome::Launched));
    assert_eq!(outcome(&bench, "home/2"), Some(Outcome::Launched));
}

/// A stream the host does not declare: the launch is still asked of
/// Flume, and Flume's refusal is the offer's answer.
#[test]
fn a_stream_the_host_does_not_declare() {
    let bench = Bench::new();
    bench
        .flume
        .host(host(json!(null), json!([stream("work", json!(0), 0)])));
    let reason =
        "the stream nosuch the launch names is not declared by the host's configuration (143)";
    bench
        .flume
        .launch_answers("a", Ok(Reply::Refused(reason.to_string())));
    let mut plane = Fake::holding(vec![in_stream("home/1", "a", Some("nosuch"))]);
    bench.pass(&mut plane);
    let answer = &bench.report().launches[&Id::new("home/1")].answer;
    assert_eq!(
        (answer.outcome, answer.words.as_deref()),
        (Outcome::Refused, Some(reason))
    );
    assert_eq!(bench.flume.launches()[0].stream.as_deref(), Some("nosuch"));
}

/// No stream named: the offer is judged by the host's room alone, and
/// launched with no `--stream`.
#[test]
fn no_stream_named() {
    let bench = Bench::new();
    bench
        .flume
        .host(host(json!(0), json!([stream("default", json!(null), 0)])));
    let mut plane = Fake::holding(vec![in_stream("home/1", "a", None)]);
    bench.pass(&mut plane);
    assert_eq!(outcome(&bench, "home/1"), None);
    assert_eq!(bench.flume.commands(), []);
    bench
        .flume
        .host(host(json!(1), json!([stream("work", json!(0), 3)])));
    bench.pass(&mut plane);
    assert_eq!(outcome(&bench, "home/1"), Some(Outcome::Launched));
    let launches = bench.flume.launches();
    assert_eq!(launches.len(), 1);
    assert_eq!(launches[0].stream, None);
}

/// Each launch counts against the host's room as well as its stream's.
#[test]
fn the_hosts_room_is_counted_down() {
    let bench = Bench::new();
    bench.flume.host(host(
        json!(1),
        json!([
            stream("work", json!(null), 0),
            stream("wide", json!(null), 0)
        ]),
    ));
    let mut plane = Fake::holding(vec![
        in_stream("home/1", "a", Some("work")),
        in_stream("home/2", "b", Some("wide")),
        in_stream("home/3", "c", None),
    ]);
    bench.pass(&mut plane);
    assert_eq!(outcome(&bench, "home/1"), Some(Outcome::Launched));
    assert_eq!(outcome(&bench, "home/2"), None);
    assert_eq!(outcome(&bench, "home/3"), None);
}

/// A room Flume's status gives as neither `null` nor a whole number reads
/// as none, and is no room.
#[test]
fn a_room_that_is_no_number_is_no_room() {
    let bench = Bench::new();
    bench
        .flume
        .host(host(json!(null), json!([stream("work", json!("1"), 0)])));
    let mut plane = Fake::holding(vec![in_stream("home/1", "a", Some("work"))]);
    bench.pass(&mut plane);
    assert_eq!(outcome(&bench, "home/1"), None);
    bench.flume.host(host(json!("unbounded"), json!([])));
    bench.pass(&mut plane);
    assert_eq!(outcome(&bench, "home/1"), None);
    assert_eq!(bench.flume.commands(), []);
}

/// The fixture `status.json`'s own streams: `wide` with room 1, `work`
/// with none and a queue.
#[test]
fn flumes_own_streams() {
    let bench = Bench::new();
    bench
        .flume
        .listing(Ok(Reply::Given(fakes::fixture("status.json"))));
    let mut plane = Fake::holding(vec![
        in_stream("home/1", "a", Some("work")),
        in_stream("home/2", "b", Some("wide")),
        in_stream("home/3", "c", Some("wide")),
        in_stream("home/4", "d", Some("default")),
    ]);
    bench.pass(&mut plane);
    // Each launch is made on a thread of its own, so they are compared in
    // no order.
    let mut launched: Vec<_> = bench
        .flume
        .launches()
        .into_iter()
        .map(|args| args.name)
        .collect();
    launched.sort();
    assert_eq!(launched, ["b", "d"]);
}
