//! Each part of the control plane carried on its own by the runner's loop,
//! on its edge's paused clock: its control passes on a timer of their own,
//! one at once when its implementation wakes it and the timer kept from
//! the woken pass, the timer left alone by a pass that a change made, a quiet pass saying nothing, a part's reach said once
//! each way
//! (a-tool-says-one-line-when-the-cloud-goes-and-one-when-it-returns), a
//! slow or a failing part delaying no other
//! (no-drive-delays-another-drives-work), a stop with a part's pass under
//! way, the ticks the first passes share, the configuration broken or its
//! poll interval changed while running, a keeping pass under way, and the
//! leases that hasten a pass, or set none sooner where the control plane
//! cannot be reached
//! (an-unreachable-control-plane-is-tried-again-on-a-bounded-backoff), and
//! the floor of a part that a change of Flume's status wakes, crew's 15
//! seconds, under a burst of changes and a minute of them, the last change
//! of each read by a pass
//! (sluice-host-alone-fetches-and-only-when-an-act-asks;
//! a-host-fetches-only-for-an-act-even-under-load). The
//! runner starts over a keeper and tools held in memory, so no test starts
//! a process, git or a socket, and its clock moves only when a test moves
//! it (logic-is-tested-as-units-and-few-tests-run-the-binary;
//! the-runtime-flavour-is-chosen-in-main-and-tests-pause-tokios-clock).

mod fakes;
mod held;

use boomdrive::report;
use boomdrive_control::fake::Fake;
use boomdrive_control::{At, Cause, Id, Outcome};
use boomdrive_crew::STATUS_WAKE_FLOOR;
use fakes::{FakeFlume, KEPT};
use held::{
    carrying, holding, launch, part_holding, patiently, slow, told, Clock, Heard, Running, HOUR,
    QUIET, SECOND,
};
use std::thread;
use std::time::Duration;
use tokio::time::Instant;

/// On the control timer, over a part: `home`'s first control pass follows
/// the first keeping pass, and the next come each `poll_interval`, a
/// second, while the keeping pass keeps its own `fetch_interval`, an hour.
#[test]
fn control_passes_on_their_own_timer() {
    let clock = Clock::paused();
    let (home, heard) = told(&clock, Fake::owning("home/"), 0);
    let running = Running::carrying(clock, "1s", vec![("home", home)], FakeFlume::new());

    let first = heard.pull();
    running.advance(SECOND);
    let second = heard.pull();
    running.advance(SECOND);
    let third = heard.pull();

    let kept = running.kept();
    assert_eq!(kept.len(), 1, "no keeping pass but the first");
    assert!(first >= kept[0], "the first control pass follows it");
    assert_eq!(second - first, SECOND);
    assert_eq!(third - first, 2 * SECOND);
    running.stop();
}

/// Woken by the control plane: woken through the wake its implementation
/// was handed for `home` at its opening, a control pass of `home` runs at
/// once, and none follows it within the hour's interval.
#[test]
fn woken_by_the_control_plane() {
    let clock = Clock::paused();
    let (home, heard) = told(&clock, Fake::owning("home/"), 0);
    let running = Running::carrying(clock, "1h", vec![("home", home)], FakeFlume::new());
    let first = heard.pull();
    heard.report();

    running.wake("home");
    let woken = heard.pull();
    heard.report();
    running.advance(HOUR - SECOND);
    let quiet = heard.quiet();
    running.advance(SECOND);
    let next = heard.pull();

    assert_eq!(woken, first, "the woken pass runs at once");
    assert!(quiet, "no control pass within the hour");
    assert_eq!(next - woken, HOUR);
    running.stop();
}

/// One part woken: the wake handed for `home` makes `home`'s control pass
/// at once, and `work`'s next pass begins when its own timer says, an hour
/// on.
#[test]
fn one_part_woken() {
    let clock = Clock::paused();
    let (home, home_heard) = told(&clock, Fake::owning("home/"), 0);
    let (work, work_heard) = told(&clock, Fake::owning("work/"), 0);
    let running = Running::carrying(
        clock,
        "1h",
        vec![("home", home), ("work", work)],
        FakeFlume::new(),
    );
    let first = home_heard.pull();
    let work_first = work_heard.pull();
    home_heard.report();

    running.wake("home");
    let woken = home_heard.pull();
    let quiet = work_heard.quiet();
    running.advance(HOUR);
    let work_next = work_heard.pull();

    assert_eq!(woken, first, "home's woken pass runs at once");
    assert!(quiet, "work is not woken");
    assert_eq!(work_next - work_first, HOUR, "work's own timer");
    running.stop();
}

/// Woken by the control plane, its timer: the pass after the woken one
/// comes `poll_interval`, four seconds, after the woken pass's start, not
/// after the start of the pass before it.
#[test]
fn the_timer_kept_from_the_woken_pass() {
    let clock = Clock::paused();
    let (home, heard) = told(&clock, Fake::owning("home/"), 0);
    let running = Running::carrying(clock, "4s", vec![("home", home)], FakeFlume::new());
    let first = heard.pull();
    heard.report();
    running.advance(SECOND);

    running.wake("home");
    let woken = heard.pull();
    heard.report();
    running.advance(3 * SECOND);
    let quiet = heard.quiet();
    running.advance(SECOND);
    let next = heard.pull();

    assert_eq!(woken - first, SECOND);
    assert!(quiet, "no pass four seconds after the one before the wake");
    assert_eq!(next - woken, 4 * SECOND);
    running.stop();
}

/// A control pass that changes nothing says nothing: over a control plane
/// wanting nothing, the runner says nothing until it stops.
#[test]
fn a_quiet_control_pass_says_nothing() {
    let clock = Clock::paused();
    let (home, heard) = told(&clock, Fake::owning("home/"), 0);
    let running = Running::carrying(clock, "1s", vec![("home", home)], FakeFlume::new());
    heard.pull();
    running.advance(SECOND);
    heard.pull();

    let said: Vec<String> = running.stop().into_iter().map(|(_, line)| line).collect();

    assert_eq!(said, ["boomdrive: stopped"]);
}

/// Three passes unread, then read: `home` refuses three pulls in a row
/// with `no network`, then gives the fourth. One line names `home`
/// unread, and one, at the fourth pass, says it is read again; the passes
/// after say nothing of it.
#[test]
fn three_passes_unread_then_read() {
    let clock = Clock::paused();
    let (home, heard) = told(&clock, Fake::new(), 3);
    let running = Running::carrying(clock, "1s", vec![("home", home)], FakeFlume::new());
    let first = heard.pull();
    let mut pulls = vec![first];
    for _ in 0..3 {
        running.advance(SECOND);
        pulls.push(heard.pull());
    }

    let (read_again, said) = running.until("boomdrive: home: the control plane is read again");
    running.advance(SECOND);
    heard.pull();
    running.advance(SECOND);
    heard.pull();
    let after: Vec<String> = running.stop().into_iter().map(|(_, line)| line).collect();

    let reach: Vec<&String> = said
        .iter()
        .filter(|line| line.starts_with("boomdrive: home: the control plane"))
        .collect();
    assert_eq!(
        reach,
        ["boomdrive: home: the control plane could not be read: no network"]
    );
    assert_eq!(read_again, pulls[3], "said at the fourth pass");
    assert_eq!(after, ["boomdrive: stopped"]);
}

/// Each part's reach its own: `home` refuses every pull, and `work` gives
/// every pull. One line names `home` as unread, and no line names
/// `work`'s reach.
#[test]
fn each_parts_reach_its_own() {
    let clock = Clock::paused();
    let mut refusing = Fake::owning("home/");
    refusing.refuse_pulls("no network");
    let (home, home_heard) = told(&clock, refusing, 0);
    let (work, work_heard) = told(&clock, Fake::owning("work/"), 0);
    let running = Running::carrying(
        clock,
        "1s",
        vec![("home", home), ("work", work)],
        FakeFlume::new(),
    );
    for _ in 0..3 {
        home_heard.pull();
        work_heard.pull();
        running.advance(SECOND);
    }

    let said: Vec<String> = running.stop().into_iter().map(|(_, line)| line).collect();

    let reach: Vec<&String> = said
        .iter()
        .filter(|line| line.contains(": the control plane "))
        .collect();
    assert_eq!(
        reach,
        ["boomdrive: home: the control plane could not be read: no network"],
        "{said:#?}"
    );
}

/// A failing part: `home` refuses every pull and report with
/// `no network`, and `work` offers a launch whose stream has room.
/// `work`'s launch is made and reported, and one line says `home` cannot
/// be read.
#[test]
fn a_failing_part() {
    let clock = Clock::paused();
    let mut failing = Fake::owning("home/");
    failing.refuse_pulls("no network");
    failing.refuse_reports("no network");
    let (home, home_heard) = told(&clock, failing, 0);
    let (work, work_heard) = told(&clock, part_holding("work", vec![launch("work/1")]), 0);
    let running = Running::carrying(
        clock,
        "1s",
        vec![("home", home), ("work", work)],
        FakeFlume::new(),
    );

    let (_, launched, mut said) = running.until_starting("work/1: launched at ");
    work_heard.report();
    home_heard.pull();
    running.advance(SECOND);
    home_heard.pull();

    said.push(launched);
    said.extend(running.stop().into_iter().map(|(_, line)| line));
    let unread = "boomdrive: home: the control plane could not be read: no network";
    let named: Vec<&String> = said
        .iter()
        .filter(|line| line.starts_with("boomdrive: home") || line.starts_with("home/"))
        .collect();
    assert_eq!(named, [unread], "{said:#?}");
}

/// A slow part: `home`'s pull answers only once the test lets it go, and
/// `work` offers a launch whose stream has room.
/// `work`'s launch is made and reported while `home`'s pull waits, and
/// `work`'s next control pass begins `poll_interval` after the start of
/// its last.
#[test]
fn a_slow_part() {
    let clock = Clock::paused();
    let (home, home_heard, home_go) = slow(&clock, Fake::owning("home/"));
    let (work, work_heard) = told(&clock, part_holding("work", vec![launch("work/1")]), 0);
    let running = Running::carrying(
        clock,
        "2s",
        vec![("home", home), ("work", work)],
        FakeFlume::new(),
    );
    let began = home_heard.pull();

    let (launched, _, _) = running.until_starting("work/1: launched at ");
    let reported = work_heard.report();
    let first = work_heard.pull();
    running.advance(2 * SECOND);
    let second = work_heard.pull();

    assert_eq!(launched, began, "launched while home's pull waits");
    assert_eq!(reported, launched);
    assert_eq!(second - first, 2 * SECOND, "work's own timer");
    assert!(
        home_heard.reports.try_recv().is_err(),
        "home's pass still waits"
    );
    home_go.send(()).expect("home's pull let go");
    drop(home_go);
    running.stop();
}

/// Stopped with a part's pass under way: stopped while `home`'s control
/// pass waits on its pull and `work` waits for its next pass, `work`
/// begins no pass, `home`'s pass ends with its report saved, the runner
/// says it stopped, and no pass begins after that line.
#[test]
fn stopped_with_a_parts_pass_under_way() {
    let clock = Clock::paused();
    let (home, home_heard, home_go) = slow(&clock, part_holding("home", vec![launch("home/1")]));
    let (work, work_heard) = told(&clock, Fake::owning("work/"), 0);
    let running = Running::carrying(
        clock,
        "1h",
        vec![("home", home), ("work", work)],
        FakeFlume::new(),
    );
    home_heard.pull();
    work_heard.pull();
    work_heard.report();

    running.stopper.stop();
    home_go.send(()).expect("home's pull let go");
    let reported = home_heard.report();
    let data = running.data.clone();
    let (said, _home) = running.stopped();

    let (stopped, last) = said.last().cloned().expect("a line");
    assert_eq!(last, "boomdrive: stopped", "{said:#?}");
    assert!(reported <= stopped, "home's pass ended before the stop");
    assert!(
        work_heard.pulls.try_recv().is_err(),
        "work began no pass once stopped"
    );
    assert!(
        home_heard.pulls.try_recv().is_err(),
        "home began no pass once stopped"
    );
    let file = report::file(&report::control_dir(&data));
    let saved = report::read(&file).unwrap().expect("the report file");
    assert_eq!(
        saved.launches[&Id::new("home/1")].answer.outcome,
        Outcome::Launched
    );
}

/// Passes back to back share their ticks: the first keeping pass and the
/// first control pass run back to back, and one tick of the inbox `home`
/// follows them; no other runs before the next turn, an hour on. Flume is
/// asked through the runner's tools, which hold no settle of Flume's, so
/// none can be asked (flume-host-keeps-the-watch-over-the-host).
#[test]
fn passes_back_to_back_share_their_ticks() {
    let clock = Clock::paused();
    let (home, heard) = told(&clock, Fake::owning("home/"), 0);
    let text = format!("inboxes = [\"home\"]\n{}", carrying("1h"));
    let running = Running::over(clock, &text, vec![("home", home)], FakeFlume::new(), None);
    heard.pull();

    let ticked = patiently(|| !running.ticks().is_empty());
    thread::sleep(QUIET);

    assert!(ticked, "no tick followed the passes");
    assert_eq!(running.ticks(), ["home"]);
    running.stop();
}

/// The configuration broken while running: `home`'s next control pass
/// names the file and acts on nothing, and once the file is valid again,
/// the pass after acts as before.
#[test]
fn the_configuration_broken_while_running() {
    let clock = Clock::paused();
    let (home, heard) = told(&clock, Fake::new(), 0);
    let running = Running::carrying(clock, "1s", vec![("home", home)], FakeFlume::new());
    heard.pull();
    heard.report();
    let valid = carrying("1s");
    running.rewrite(&valid.replace(&format!("{KEPT:?}"), "\"flume\""));
    let broken = format!(
        "boomdrive: home: {}:2: `accounts.own.drives.home.repositories` entry \"flume\": an \
         address is `owner/name`: nothing carried this pass",
        running.config_file().display()
    );

    running.advance(SECOND);
    running.until(&broken);
    running.advance(SECOND);
    running.until(&broken);
    let unread = heard.pulls.try_iter().count();
    running.rewrite(&valid);
    running.advance(SECOND);
    heard.pull();

    assert_eq!(unread, 0, "no pull while the file does not read");
    running.stop();
}

/// A poll interval changed while running: the control passes keep the
/// interval the runner started with, a second.
#[test]
fn a_poll_interval_changed_while_running() {
    let clock = Clock::paused();
    let (home, heard) = told(&clock, Fake::new(), 0);
    let running = Running::carrying(clock, "1s", vec![("home", home)], FakeFlume::new());
    let first = heard.pull();
    heard.report();

    running.rewrite(&carrying("5m"));
    running.advance(SECOND);
    let second = heard.pull();
    running.advance(SECOND);
    let third = heard.pull();

    assert_eq!(second - first, SECOND);
    assert_eq!(third - second, SECOND);
    running.stop();
}

/// A keeping pass under way: a keeping pass is held under the clone's
/// lock of [`KEPT`], and `work`'s control passes fall due meanwhile: they
/// pull, answer and report while it is held.
#[test]
fn a_keeping_pass_under_way() {
    let clock = Clock::paused();
    let (work, heard) = told(&clock, part_holding("work", vec![launch("work/1")]), 0);
    let text = carrying("1s").replace("fetch_interval = \"1h\"", "fetch_interval = \"3s\"");
    let running = Running::over(clock, &text, vec![("work", work)], FakeFlume::new(), None);
    // `work/1` is launched before the keeping pass is held: a launch into
    // the clone waits on its keep.
    running.until_starting("work/1: launched at ");
    running.hold_keeping();
    running.advance(3 * SECOND);
    running.keeping_held();
    // Every pull and report heard so far may have come before the hold;
    // those that come now come while it holds.
    heard.pulls.try_iter().for_each(drop);
    heard.reports.try_iter().for_each(drop);

    running.advance(SECOND);
    heard.pull();
    heard.report();
    running.advance(SECOND);
    heard.pull();
    heard.report();

    assert_eq!(running.kept().len(), 2, "the second keeping pass is held");
    running.let_keeping_go();
    running.stop();
}

/// A lapsed lease, over the runner: the report file holds a launch under
/// a lease that lapsed, and the control plane cannot be reached, so the
/// next control pass comes `poll_interval`, two seconds, after the one
/// before, never back to back.
#[test]
fn a_lapsed_lease_sets_no_pass_sooner() {
    let clock = Clock::paused();
    let mut fake = Fake::new();
    fake.refuse_pulls("no network");
    let (home, heard) = told(&clock, fake, 0);
    let lapsed = holding("held", At::from(At::now().time() - Duration::from_secs(60)));
    let running = Running::over(
        clock,
        &carrying("2s"),
        vec![("home", home)],
        FakeFlume::new(),
        Some(lapsed),
    );
    let first = heard.pull();

    let quiet = heard.quiet();
    running.advance(2 * SECOND);
    let second = heard.pull();

    assert!(quiet, "no control pass back to back");
    assert_eq!(second - first, 2 * SECOND);
    running.stop();
}

/// A pass that did not report, over the runner: the report file holds a
/// launch under a lease that lapses in seconds, and the control plane
/// takes no report, so no pass comes sooner than `poll_interval`, an
/// hour; hastened by the lease, the next would come within half the time
/// it has left, two and a half seconds.
#[test]
fn a_pass_that_did_not_report_sets_no_pass_sooner() {
    let clock = Clock::paused();
    let mut fake = Fake::new();
    fake.refuse_reports("no network");
    let (home, heard) = told(&clock, fake, 0);
    let lapsing = holding("held", At::from(At::now().time() + Duration::from_secs(5)));
    let running = Running::over(
        clock,
        &carrying("1h"),
        vec![("home", home)],
        FakeFlume::new(),
        Some(lapsing),
    );
    heard.pull();

    for _ in 0..4 {
        running.advance(SECOND);
    }

    assert!(heard.quiet(), "a pass that did not report hastens none");
    running.stop();
}

/// Each part on its own timer: `work` holds a lease expiring an hour after
/// a pass of `work` that reported, so `work`'s next pass comes by the
/// midpoint of the time left, half an hour on, and `home`'s keeps its own
/// `poll_interval`, two hours. The lease's expiry is the wall clock's, an
/// hour on, so no load of the host lapses it before the pass reads it,
/// and the clock moves only once `work`'s pass has ended, which is when
/// its next pass is due from (a-gate-test-asserts-no-real-time-bound).
#[test]
fn each_part_on_its_own_timer() {
    let clock = Clock::paused();
    let (home, home_heard, home_go) = slow(&clock, Fake::owning("home/"));
    let (work, work_heard) = told(&clock, Fake::owning("work/"), 0);
    let lease = holding("work/held", At::from(At::now().time() + HOUR));
    let text = format!("inboxes = [\"work\"]\n{}", carrying("2h"));
    let running = Running::over(
        clock,
        &text,
        vec![("home", home), ("work", work)],
        FakeFlume::new(),
        Some(lease),
    );
    let home_first = home_heard.pull();
    let work_first = work_heard.pull();
    work_heard.report();

    // A control pass ticks each inbox once it has set when its next pass
    // is due, and while `home`'s pull waits, only `work`'s pass ticks.
    let ended = patiently(|| running.ticks().len() == 1);
    home_go.send(()).expect("home's pull let go");
    drop(home_go);
    running.advance(HOUR / 2);
    let work_second = work_heard.pull();
    let home_quiet = home_heard.quiet();
    running.advance(2 * HOUR - HOUR / 2);
    let home_second = home_heard.pull();

    assert!(ended, "work's pass ended");
    let work_apart = work_second - work_first;
    assert!(
        work_apart <= HOUR / 2,
        "{work_apart:?} between work's passes, hastened by its lease"
    );
    assert!(home_quiet, "home's pass is not hastened by work's lease");
    assert_eq!(home_second - home_first, 2 * HOUR, "home's own timer");
    running.stop();
}

/// Each pull of `heard`'s part made while the clock stands, as offsets
/// from `from`.
fn pulls_while_the_clock_stands(heard: &Heard, from: Instant) -> Vec<Duration> {
    std::iter::from_fn(|| heard.pulls.recv_timeout(QUIET).ok())
        .map(|at| at - from)
        .collect()
}

/// A burst of changes heard makes one pass at the floor: with
/// `poll_interval` an hour, 100 changes of Flume's status heard while the
/// clock stands, once `home`'s first pass has ended, make no pass until
/// crew's floor, 15 seconds, after the first pass began; then one pass,
/// which reads the last of them, and none after it while the clock stands
/// (sluice-host-alone-fetches-and-only-when-an-act-asks).
#[test]
fn a_burst_of_changes_heard_makes_one_pass_at_the_floor() {
    let clock = Clock::paused();
    let crews = Fake::owning("home/").keeping_a_floor(STATUS_WAKE_FLOOR);
    let (home, heard) = told(&clock, crews, 0);
    let running = Running::carrying(clock, "1h", vec![("home", home)], FakeFlume::new());
    let first = heard.pull();
    heard.report();

    for _ in 0..100 {
        running.change_heard();
    }
    let at_once = pulls_while_the_clock_stands(&heard, first);
    assert_eq!(
        at_once,
        [] as [Duration; 0],
        "passes of one burst within the floor, after the first pass"
    );
    running.advance(STATUS_WAKE_FLOOR - SECOND);
    let before_the_floor = pulls_while_the_clock_stands(&heard, first);
    running.advance(SECOND);
    let at_the_floor = heard.pull();
    heard.report();
    let after = pulls_while_the_clock_stands(&heard, first);
    running.stop();

    assert_eq!(before_the_floor, [] as [Duration; 0]);
    assert_eq!(at_the_floor - first, STATUS_WAKE_FLOOR);
    assert_eq!(after, [] as [Duration; 0], "a second pass for one burst");
}

/// A minute of changes heard makes four passes at most, and the last is
/// never missed: with `poll_interval` an hour, 100 changes of Flume's
/// status heard over one minute after `home`'s first pass, one each 600
/// milliseconds of the clock, make four passes at most within that
/// minute, the first among them; a pass begins after the last change, and
/// none follows it while the clock stands
/// (a-host-fetches-only-for-an-act-even-under-load). At each tenth change
/// the clock stands while the part takes it, so a part that a change
/// wakes at once passes then, each run. Between them the clock moves on
/// while a pass may be under way, so a pull's time is its pass's start or
/// later, and the spacing of the passes is the burst's test's.
#[test]
fn a_minute_of_changes_heard_makes_four_passes_at_most() {
    let clock = Clock::paused();
    let crews = Fake::owning("home/").keeping_a_floor(STATUS_WAKE_FLOOR);
    let (home, heard) = told(&clock, crews, 0);
    let running = Running::carrying(clock, "1h", vec![("home", home)], FakeFlume::new());
    let first = heard.pull();
    let step = Duration::from_millis(600);

    let mut pulls = vec![first];
    for change in 0..100 {
        running.change_heard();
        if change % 10 == 0 {
            pulls.extend(std::iter::from_fn(|| heard.pulls.recv_timeout(QUIET).ok()));
        }
        running.advance(step);
    }
    // The last change was heard at the clock's 59.4 seconds, and a pass
    // that begins after it began after the change, by the clock that
    // only the test moves.
    let last_change = first + 99 * step;
    running.advance(STATUS_WAKE_FLOOR);
    while pulls.last().is_some_and(|at| *at <= last_change) {
        pulls.push(heard.pull());
    }
    let after = pulls_while_the_clock_stands(&heard, first);
    running.stop();

    let from_first: Vec<Duration> = pulls.iter().map(|at| *at - first).collect();
    let in_the_minute = pulls
        .iter()
        .filter(|at| **at < first + Duration::from_secs(60))
        .count();
    assert!(
        in_the_minute <= 4,
        "{in_the_minute} passes in the minute: {from_first:?}"
    );
    assert_eq!(after, [] as [Duration; 0], "a pass after the last change's");
}

/// The control plane's own wake keeps no floor, and a part whose
/// implementation names none passes at once on a change heard: `home`,
/// with crew's floor, is woken by its control plane and passes at once;
/// `work`, with none, passes at once on a change heard, as a hosted
/// part does.
#[test]
fn the_control_planes_wake_and_a_part_with_no_floor_pass_at_once() {
    let clock = Clock::paused();
    let crews = Fake::owning("home/").keeping_a_floor(STATUS_WAKE_FLOOR);
    let (home, home_heard) = told(&clock, crews, 0);
    let (work, work_heard) = told(&clock, Fake::owning("work/"), 0);
    let running = Running::carrying(
        clock,
        "1h",
        vec![("home", home), ("work", work)],
        FakeFlume::new(),
    );
    let home_first = home_heard.pull();
    home_heard.report();
    let work_first = work_heard.pull();
    work_heard.report();

    running.wake("home");
    let home_woken = home_heard.pull();
    home_heard.report();
    running.change_heard();
    let work_woken = work_heard.pull();
    work_heard.report();
    let home_held = pulls_while_the_clock_stands(&home_heard, home_first);
    running.stop();

    assert_eq!(home_woken, home_first, "the control plane's wake at once");
    assert_eq!(
        work_woken, work_first,
        "a change heard at once with no floor"
    );
    assert_eq!(
        home_held,
        [] as [Duration; 0],
        "home's change within its floor"
    );
}

/// Each pull is told what made its pass due: `home`, with crew's floor,
/// passes first, then for a change heard, 15 seconds in, then at its
/// implementation's wake.
#[test]
fn each_pull_is_told_what_made_its_pass_due() {
    let clock = Clock::paused();
    let crews = Fake::owning("home/").keeping_a_floor(STATUS_WAKE_FLOOR);
    let (home, heard) = told(&clock, crews, 0);
    let running = Running::carrying(clock, "1m", vec![("home", home)], FakeFlume::new());
    let first = heard.pull();
    heard.report();

    running.change_heard();
    running.advance(STATUS_WAKE_FLOOR);
    let changed = heard.pull();
    heard.report();
    running.wake("home");
    let woken = heard.pull();
    heard.report();
    running.stop();

    assert_eq!(changed - first, STATUS_WAKE_FLOOR);
    assert_eq!(woken, changed, "the implementation's wake at once");
    let causes: Vec<Cause> = heard.causes.try_iter().collect();
    assert_eq!(causes, [Cause::Other, Cause::Change, Cause::Other]);
}

/// A change heard as the timer comes due is the timer's pass: `home`'s
/// floor is its `poll_interval`, a minute, so a change heard after its
/// first pass and its timer make its next due at one instant. One pass
/// runs, its pull told of no change, and none follows it.
#[test]
fn a_change_heard_as_the_timer_comes_due_is_the_timers_pass() {
    let clock = Clock::paused();
    let minute = 60 * SECOND;
    let floored = Fake::owning("home/").keeping_a_floor(minute);
    let (home, heard) = told(&clock, floored, 0);
    let running = Running::carrying(clock, "1m", vec![("home", home)], FakeFlume::new());
    let first = heard.pull();
    heard.report();

    running.change_heard();
    running.advance(minute);
    let next = heard.pull();
    heard.report();
    let after = pulls_while_the_clock_stands(&heard, first);
    running.stop();

    assert_eq!(next - first, minute);
    assert_eq!(after, [] as [Duration; 0], "a second pass for the change");
    let causes: Vec<Cause> = heard.causes.try_iter().collect();
    assert_eq!(causes, [Cause::Other, Cause::Other]);
}

/// Changes heard all through two minutes leave the timer: with crew's
/// floor and `poll_interval` a minute, a change heard at each second of
/// two minutes makes a pass at each floor, the timer makes its own one
/// minute after the first pass and one minute after that, and no two
/// passes begin within the floor of each other. The clock moves on only
/// once the pass due at that second has reported, so each pull's time is
/// its pass's start.
#[test]
fn changes_all_through_two_minutes_leave_the_timer() {
    let clock = Clock::paused();
    let crews = Fake::owning("home/").keeping_a_floor(STATUS_WAKE_FLOOR);
    let (home, heard) = told(&clock, crews, 0);
    let running = Running::carrying(clock, "1m", vec![("home", home)], FakeFlume::new());
    let first = heard.pull();
    heard.report();

    let mut passes = vec![(Duration::ZERO, heard.causes.recv().expect("its cause"))];
    for second in 1..=120 {
        running.change_heard();
        running.advance(SECOND);
        if second % STATUS_WAKE_FLOOR.as_secs() == 0 {
            let at = heard.pull() - first;
            passes.push((at, heard.causes.recv().expect("its cause")));
            heard.report();
        }
    }
    let after = pulls_while_the_clock_stands(&heard, first);
    running.stop();

    let expected: Vec<(Duration, Cause)> = (0..=8)
        .map(|n| {
            let cause = if n % 4 == 0 {
                Cause::Other
            } else {
                Cause::Change
            };
            (n * STATUS_WAKE_FLOOR, cause)
        })
        .collect();
    assert_eq!(passes, expected);
    assert_eq!(after, [] as [Duration; 0], "a pass within the floor");
}

/// The passes of `home`, its floor `floor` and `poll_interval` a minute,
/// after its first pass began: a change is heard 50 seconds in, then the
/// clock moves on a second at a time to `until`. Each as its offset from
/// the first and what made it due.
fn passes_after_a_change_at_fifty_seconds(floor: Duration, until: u64) -> Vec<(u64, Cause)> {
    let clock = Clock::paused();
    let (home, heard) = told(&clock, Fake::owning("home/").keeping_a_floor(floor), 0);
    let running = Running::carrying(clock, "1m", vec![("home", home)], FakeFlume::new());
    let first = heard.pull();
    heard.report();
    heard.causes.recv().expect("its cause");

    let mut passes = Vec::new();
    for second in 1..=until {
        running.advance(SECOND);
        if second == 50 {
            running.change_heard();
        }
        if second >= 50 {
            while let Ok(at) = heard.pulls.recv_timeout(QUIET) {
                let cause = heard.causes.recv().expect("its cause");
                passes.push(((at - first).as_secs(), cause));
                heard.report();
            }
        }
    }
    running.stop();
    passes
}

/// The timer comes due within the floor of a woken pass: a change heard 50
/// seconds after the first pass makes its pass then, the timer's waits out
/// crew's 15 seconds from it, to 65, and the timer's next comes a minute
/// after that.
#[test]
fn the_timer_waits_out_the_floor_of_a_woken_pass() {
    assert_eq!(
        passes_after_a_change_at_fifty_seconds(STATUS_WAKE_FLOOR, 125),
        [(50, Cause::Change), (65, Cause::Other), (125, Cause::Other)]
    );
}

/// A part with no floor keeps its timer: a change heard 50 seconds after
/// the first pass makes its pass then, and the timer's comes at the
/// minute.
#[test]
fn a_part_with_no_floor_keeps_its_timer() {
    assert_eq!(
        passes_after_a_change_at_fifty_seconds(Duration::ZERO, 60),
        [(50, Cause::Change), (60, Cause::Other)]
    );
}
