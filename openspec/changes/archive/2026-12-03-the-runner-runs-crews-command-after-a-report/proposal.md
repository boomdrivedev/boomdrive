# Proposal

## Why

A bolt lands on green unless it is held (`a-landing-is-never-a-persons-act`). Under crew, planning asks for that landing with a land request (`a-land-is-flumes-retry-of-the-places-submission`). The runner reports a proof by committing to the drive's runner branch, and runs nothing after it. crew runs no service, so nothing reads the report until an agent or a person runs a crew command. On deneb on 2026-12-03, green bolts waited between 9 minutes and 1 hour 25 minutes for their land, with no hold on any of them.

The Boom decision `the-crew-control-plane-runs-crews-command-after-a-report` closes the gap. After the runner's crew control plane commits a report whose places changed, it runs `crew _reported <drive>`, crew's own command, which asks for the landing of each proven bolt that is not held. crew's half, the command, is built by crew's fix `main--a-proven-bolt-asks-to-land-at-once`. This change builds the runner's half.

## What Changes

- **crew's command runs after a report whose places changed.** When crew's implementation writes `<label>/runner/<host>` at a report and the commit adds, changes or removes a `Place` of `places.rec`, it runs `crew _reported <label>` once, with its standard input closed. A report that changes no place runs nothing.
- **The first report of a start runs it too.** The runner keeps nothing between starts, so the first report of each start runs the command whether or not a place changed.
- **The run delays nothing else.** Each partition runs the command on a thread of its own. No report, pull, launch or act of the partition, and nothing of another partition, waits on it. A report made while a run goes is answered at once, and runs the command once more after the run in hand where it changed a place.
- **The run is bounded.** It runs by `weir-bounded`, in a process group of its own, stopped at five minutes or at the runner's stop, with everything it started.
- **A failed run is said once for each cause and run again.** The runner says one line for each cause, and runs the command again after the next report, changed place or not, until a run succeeds. It says one line when a run succeeds after a failure.
- **crew's program is `crew` on the runner's `PATH`**, as Flume's and sluice's are. The crate's tests give a stand-in program, and no test runs the host's own `crew`.
- No clock of its own: no follower runs the command each minute.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `crew-control-plane`: crew's implementation runs crew's command after a report whose places changed, and after the first report of a start; the run is bounded, runs beside the part's pass, and is run again after a failure.

## Impact

- `crates/boomdrive-crew/src/reported.rs`, new: the run of crew's command for each partition, its thread, its bound and what it says.
- `crates/boomdrive-crew/src/lib.rs`: `Crew` runs the command after a report; `parts` takes crew's program; `open` gives `crew` on the `PATH`. `crates/boomdrive-crew/src/write.rs`: whether a write changes a place.
- `crates/boomdrive-crew/tests/`: a test file for the run, and `common` gives `parts` no program.
- `crates/boomdrive/tests/`: a stand-in `crew` first on the binary's `PATH`, so no test runs the host's own.
- `README.md`: the paragraph on control passes says what runs after a report.
- Boom: the change relies on `the-crew-control-plane-runs-crews-command-after-a-report`, and proposes no claim of its own.

## Touches

```
crates/boomdrive-crew/src/reported.rs
crates/boomdrive-crew/src/lib.rs
crates/boomdrive-crew/src/write.rs
crates/boomdrive-crew/tests/
crates/boomdrive/tests/
README.md
openspec/specs/crew-control-plane/spec.md
```
