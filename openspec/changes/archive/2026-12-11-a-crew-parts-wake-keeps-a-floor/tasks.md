# Tasks

Work through the tasks in order. A task is done once the check it names passes, run as it names it.

- **The checks.** Each project's tasks run through sluice: `sluice exec main -- moon run <project>:<task>`.
- **What no task changes.** The keeping pass and its landings, the subscription's protocol, the pass that an answer of a command brings, and any configuration key.
- **The claims.** The decision `sluice-host-alone-fetches-and-only-when-an-act-asks@6356e2d574f7`, point 12, and the invariant `a-host-fetches-only-for-an-act-even-under-load@c0d95988d7a2`. A comment that relies on one cites it by name.

## 1. The test that fails on main

- [x] 1.1 `crates/boomdrive/tests/parts.rs` gains *a burst of changes heard makes one pass at the floor*, *a minute of changes heard makes four passes at most* and *the control plane's wake and a part with no floor pass at once*, driven by `Runner::changes` through the held runner's `change_heard`, on the paused clock. On main's wake every one fails: the burst makes two passes at once, and the minute makes 20 passes. True when `sluice exec main -- moon run boomdrive:test-files -- --test parts` fails on those three before task 2, with those words.

## 2. The floor

- [x] 2.1 `ControlPlane::status_wake_floor` is named by each implementation: crew's `STATUS_WAKE_FLOOR`, 15 seconds; the hosted implementation's zero; the fake's zero unless `keeping_a_floor` gives one; every plane of the tests names its fake's. True when `sluice exec main -- moon run boomdrive-control:typecheck boomdrive-crew:test boomdrive-hosted:test` passes, proving *a crew part's wake keeps a floor* and *a hosted part's wake keeps no floor*.
- [x] 2.2 The part's bell keeps its floor, a change heard and the start of its last pass; a change heard makes its next pass due at that start plus the floor, at once where it has passed; a pass takes every change heard before it began; the control plane's wake stays at once (design Decisions 2 to 4). The subscription tells each part a change heard through `Changes`. True when `sluice exec main -- moon run boomdrive:test` passes, the three tests of task 1.1 among it, and every test that held before.

## 3. Format and lint

- [x] 3.1 Each crate this change writes is rustfmt's and clippy's. True when `sluice exec main -- moon run boomdrive:format boomdrive:lint boomdrive-control:format boomdrive-control:lint boomdrive-crew:format boomdrive-crew:lint boomdrive-hosted:format boomdrive-hosted:lint` passes.
