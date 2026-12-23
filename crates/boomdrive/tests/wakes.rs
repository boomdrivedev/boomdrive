//! crew's own part carried by the runner's loop on a paused clock, over a
//! scratch state repository, while Flume's status changes many times a
//! minute: the git it starts is counted
//! (a-host-fetches-only-for-an-act-even-under-load;
//! sluice-host-alone-fetches-and-only-when-an-act-asks).

mod fakes;
mod held;
#[path = "../../boomdrive-crew/tests/common/mod.rs"]
mod records;

use boomdrive_control::Cause;
use fakes::FakeFlume;
use held::{told_over, Clock, Running};
use records::calls::{count, Calls};
use records::State;
use std::time::Duration;

/// How far apart the changes are heard: 100 in a minute.
const APART: Duration = Duration::from_millis(600);

/// The changes heard between two passes a change makes, crew's floor of 15
/// seconds apart.
const IN_A_FLOOR: u32 = 25;

/// A minute of wakes makes one fetch: 100 changes, one each 600
/// milliseconds from the part's first pass, make three passes beside it,
/// and one `git fetch` in all; the timer's next pass, at the minute, makes
/// the second. The clock moves on only once each pass due has reported.
#[test]
fn a_minute_of_wakes_makes_one_fetch() {
    let calls = Calls::counted();
    let state = State::new();
    state.main(&[("plan.rec", &records::plan(&["a"], &[]))]);
    let (mut parts, _said) = state.parts("host-a", &[("home", "example/home-state")]);
    let part = parts.pop().expect("home's part");
    let clock = Clock::paused();
    let (home, heard) = told_over(&clock, part.plane, 0);
    calls.read();
    let running = Running::carrying(clock, "1m", vec![("home", home)], FakeFlume::new());
    let first = heard.pull();
    heard.report();

    let mut passes = 1;
    for change in 1..100 {
        running.change_heard();
        running.advance(APART);
        if change % IN_A_FLOOR == 0 {
            heard.pull();
            heard.report();
            passes += 1;
        }
    }
    running.change_heard();
    assert!(heard.quiet(), "a pass within the floor");
    let minute = calls.read();

    running.advance(APART);
    let next = heard.pull();
    heard.report();
    let after = calls.read();
    running.stop();

    assert_eq!(passes, 4);
    assert_eq!(count(&minute, "git fetch"), 1, "{minute:?}");
    assert_eq!(count(&minute, "git ls-remote"), 0, "{minute:?}");
    assert_eq!(next - first, Duration::from_secs(60));
    assert_eq!(count(&after, "git fetch"), 1, "{after:?}");
    let causes: Vec<Cause> = heard.causes.try_iter().collect();
    let woken = Cause::Change;
    assert_eq!(causes, [Cause::Other, woken, woken, woken, Cause::Other]);
}
