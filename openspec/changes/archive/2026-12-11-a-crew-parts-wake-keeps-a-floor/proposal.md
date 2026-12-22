# Proposal

## Why

On deneb, on 2026-12-11, the runner started 144 of the host's 1,228 git processes in 74 seconds. On 2026-12-12, crew's passes fetched crew's state repository several times a second on deneb and on a client's machine. The cause is in the runner: each document from flume host that differs from the one it holds wakes every part, and a woken part passes at once. A part woken while its pass is under way passes again as soon as that pass ends. On a busy host, Flume's status changes several times a second, so each crew part passes back to back, as fast as its own git calls let it.

Each crew pass calls the remote of the partition's state repository for each read and write: a fetch of `<label>/main`, a `git ls-remote` of `<label>/runner/*`, a fetch of each other host's runner branch, a fetch of its own, and at its report a fetch of its own branch again and a push where its files changed. With two hosts that is five calls or more for each pass.

The person accepted the decision `sluice-host-alone-fetches-and-only-when-an-act-asks@6356e2d574f7` on 2026-12-12. Its point 12 says: a crew part of the runner passes one time in each 15 seconds at most when a change of the status of flume wakes it. Its invariant `a-host-fetches-only-for-an-act-even-under-load@c0d95988d7a2` gives boomdrive's count: 100 wakes of a crew part in one minute make 4 passes at most.

## What Changes

- **A change heard keeps the part's floor.** A document that differs from the one held tells every part a change of Flume's status was heard. The part's next pass is due once its floor has passed since its last pass began, at once where it has. Every change heard within the floor joins that one pass, and that pass reads the last of them, since it begins after each.
- **Each implementation names its floor.** `ControlPlane` gains `status_wake_floor`, which each implementation names. Crew's is 15 seconds, `boomdrive_crew::STATUS_WAKE_FLOOR`: its pass calls its state repository's remote. The hosted implementation's is zero: its pass calls no git remote, and its control plane takes Flume's statuses as soon as they change. The fake control plane's is zero unless a test gives one.
- **The control plane's own wake keeps no floor.** A part that its implementation wakes, as a hosted control plane does when it pushes work, still passes at once. The timer and the leases keep their own pace.
- **The runner's seam for a change heard.** `Runner::changes` gives `Changes`, whose `heard` tells every part a change was heard, as the subscription does. A test of the loop on a paused clock rings it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `running`: a change of Flume's status heard makes a part's pass due at its implementation's floor from its last pass's start.
- `control-plane-interface`: each implementation names the floor of a pass that a change of Flume's status wakes.
- `crew-control-plane`: a crew part's floor is 15 seconds.

## Impact

- `crates/boomdrive-control`: the trait's `status_wake_floor`, and the fake's `keeping_a_floor`.
- `crates/boomdrive-crew`: `STATUS_WAKE_FLOOR`, 15 seconds, and its part's floor.
- `crates/boomdrive-hosted`: its part's floor, zero.
- `crates/boomdrive/src/run.rs`: the part's bell keeps the floor, the change heard and the start of its last pass; `Changes`.
- Tests: `crates/boomdrive/tests/parts.rs` (a burst of 100 changes makes one pass at the floor; a minute of 100 changes makes 4 passes at most and misses no last change; the control plane's wake and a part with no floor pass at once), `crates/boomdrive-crew/tests/shared.rs` and `crates/boomdrive-hosted/tests/plane.rs`. Every other plane of the tests names its fake's floor.
- No host moves by hand, and no configuration key changes. crew's state repository is outside the host's clone root, and this change moves no read of it: it bounds how often a crew part reads it.
- Not changed: a pass that an answer of a command brings, which collects and reports between passes, and the runner's keeping pass and its landings' fetches, which unit 9 of the decision, `the-runner-fetches-no-clone-that-stands`, changes.
