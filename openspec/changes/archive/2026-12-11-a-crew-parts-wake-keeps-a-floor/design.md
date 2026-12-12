# Design

## Context

The runner holds one subscription to flume host while it carries parts (`one-subscription-per-plugin`). Each document that differs from the one it holds called `Bells::wake_all`, which set each part's `woken`. A part's thread waits on its bell between passes: `woken` made its next pass due at once, and a pass took `woken` only when it began, so a change heard during a pass made one more pass as soon as that pass ended. Crew's part reads and writes its partition's branches of the state repository at each pass, each a call to its remote. Under a stream of status changes, each crew part passed back to back.

The decision `sluice-host-alone-fetches-and-only-when-an-act-asks@6356e2d574f7`, point 12, holds a crew part woken by a change of Flume's status to one pass in each 15 seconds at most. Its invariant `a-host-fetches-only-for-an-act-even-under-load@c0d95988d7a2` counts 100 wakes of a crew part in one minute at 4 passes at most.

## Goals / Non-Goals

**Goals:**

- A burst of changes heard makes one pass of a crew part in each 15 seconds at most.
- The last change of a burst is never missed: a pass begins after it.
- A pass that the control plane's own wake, the timer or a lease makes due keeps its time.

**Non-Goals:**

- The keeping pass's and the landings' fetches of the clones, which the decision's unit 9 changes.
- The pass that an answer of a command brings between passes.
- The hosted part's pace: its pass calls no git remote.

## Decisions

1. **The floor is the implementation's.** `ControlPlane::status_wake_floor` names it, and each implementation names its own, as each names `read_through_the_runner`. The runner names no implementation (`control-plane-interface`'s one interface), and the floor exists for the calls that a pass makes, which only the implementation knows. Crew's is 15 seconds; the hosted implementation's is zero. A floor kept by the runner for every part would hold a hosted part's statuses back with no call to save.
2. **The floor is from the start of the last pass.** The bell keeps when the part's last pass began. A change heard makes the next pass due at that start plus the floor, or at once where that has passed. A part idle for longer than the floor passes at once at the first change of a burst, and the changes after it wait for the floor.
3. **A pass takes every change heard before it began.** `begin_pass` clears the change heard, as it clears the wake. A change heard after a pass began, its read of Flume's status among it, makes the next pass due at the floor: so the last change of a burst is always read by a pass that begins after it.
4. **The control plane's wake stays at once.** `Bell::wake` and `Bell::heard` are separate: a hosted control plane that pushes work is carried at once, with or without a floor (`A control pass runs at once when its control plane wakes the runner`).
5. **The test seam is the runner's own.** `Runner::changes` gives `Changes`, as `Runner::notices` gives `Notices`. The subscription and a test both ring it, so a test of the loop on the paused clock drives a change heard with no socket (`logic-is-tested-as-units-and-few-tests-run-the-binary`; `the-runtime-flavour-is-chosen-in-main-and-tests-pause-tokios-clock`).

## Risks / Trade-offs

- A crew part reads a change of Flume's status up to 15 seconds late. crew's records of a place's status move that much later. The timer, `poll_interval`, still bounds it from above.
- The minute's test counts the passes by the time of their pulls. The clock moves while a pass may be under way, so a pull's time is its pass's start or later. The burst's test pins the floor's exact spacing on a clock that stands.
