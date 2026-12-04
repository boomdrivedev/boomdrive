# Proposal

## Why

When the runner asks Flume to drop a place, and the place's agent is not quiet, Flume refuses the drop: `the agent <identity> is not quiet; ask again forced to end it`. The runner answers the act `refused` with those words, and nobody asks again. The place stays live, its agent goes on coding, and Flume runs the kind to its submission. Between 12 November and 2 December 2026, dropped work submitted six times this way (afterthought-design's punch list, a hand-off to fix first, crew to runner to Flume).

The runner never passes `--force` (the work-into-flume spec), so it cannot stop such an agent. Crew asks a refused drop again only for a bolt's base place, and only for Flume's other refusal: a place on the bolt's branch is live (crew's bolt-teams "A base place's drop the runner refused is asked again once nothing on its branch is live").

## What Changes

- **A drop refused as not quiet is asked again, forced, after a set wait.** Where Flume refuses a drop because the place's agent is not quiet, the runner says so in one line, waits 60 seconds on its clock, and asks Flume again with `flume drop <place> --force`. Flume's force acts only on an agent that is not quiet, so an agent that went quiet during the wait is dropped as an unforced drop would drop it. Either way the place's work stops, and nothing of it submits.
- **The drop's outcome is reported as every act's is.** The act's one answer is Flume's answer to the forced drop: `done`, or `refused` with Flume's words. The first refusal is not reported.
- **Any other refusal is not forced.** A drop that Flume refuses for any other reason is answered `refused` in Flume's words, as now, and the runner does not ask it again.
- **A stop during the wait leaves the act for the next start.** Where the runner stops during the wait, it runs no forced drop and keeps no answer. The next start carries the act out again from its unforced drop.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `work-into-flume`: a drop that Flume refuses as its agent not quiet is asked again, forced, after a set wait. A drop is the one act that the runner ever forces.

## Impact

- `crates/boomdrive`: `flume::Act::Drop` gets `force`, and `flume::not_quiet` reads Flume's refusal. `hands::Job::ForcedDrop` waits on the runner's clock, then drops the place forced. `hands::carried` and `Carrier` take the runner's pause. `carry.rs` asks a drop again, forced, where Flume refused it as not quiet. `run.rs` gives the pause from its edge and its stop.
- No protocol version changes. No setting changes. No other act changes.
