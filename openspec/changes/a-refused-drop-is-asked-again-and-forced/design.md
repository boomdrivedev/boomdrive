# Design

## Context

A drop gives the work of a place up, and Flume then runs nothing more in it. Flume ends an agent that is not quiet only when its caller forces the drop (Flume's `a-drop-or-a-done-makes-the-work-over` and `flume-never-ends-an-agent-that-is-not-quiet-unless-forced`). An unforced drop of such a place is refused before it acts, and it commits nothing: `the agent <identity> is not quiet; ask again forced to end it`. Flume's conformance suite holds every such refusal to the words "not quiet".

The runner answers each act as Flume answered it (the work-into-flume spec's "Every answer is Flume's"), and it never passes `--force`. So a drop refused as not quiet stays refused. The control plane gets the refusal, and no tool asks again. The agent goes on, and the kind runs to its submission.

The family has two other paths for a refused drop:

- Crew asks a bolt's base-place drop again once nothing on the bolt's branch is live (crew's bolt-teams "A base place's drop the runner refused is asked again once nothing on its branch is live"). That is Flume's other refusal, a live place on the branch, and crew owns it. This change leaves it as it is: the runner answers that refusal in Flume's words and does not force it.
- `flume host` answers a member's drop of a place whose agent is not quiet "not done", with Flume's words (Flume's conformance case "a member's drop of a place whose agent is not quiet is answered not done with flume drop's words"). That is the cloud's path, through Flume's store, which the runner does not carry. This change does not touch it.

So the runner owns the not-quiet refusal of the drops that it carries. No other tool asks those drops again.

## Decision 1: the part reads the refusal, and a job of the same act forces the drop

The part, and no thread, judges Flume's answer (`crate::hands`; core.1). Where a drop's answer is a refusal that `flume::not_quiet` reads as not quiet, the part does not answer the act. It says one line, `<act>: drop of <launch> at <place>: refused by Flume: <words>: asked again forced in 60s`, and starts one more job for the same act, `Job::ForcedDrop`. The job waits on the runner's clock, then runs `flume --json drop <place> --force`. Its answer comes back as `ActRan::Forced`, and the part answers the act with it as every act's answer: `done` where Flume exits 0, `refused` with Flume's words otherwise. The part never asks the forced drop again.

The forced job is a flight of the act on its launch. So the act is not taken again while the job waits, acts after it on the same launch wait for its answer, and acts on other launches go on (core.50). An answer of a launch that the control plane lets go during the wait is not reported (core.10).

`flume::not_quiet` reads the words "not quiet" in Flume's reason, which Flume's conformance suite holds every such refusal to. The runner reads no other fact for it. A status read after the refusal could find the agent quiet, but only Flume reads an agent's quiet, so the runner does not compute it again from the status.

## Decision 2: the ask after the wait is forced

The brief asks again after the wait, and forces the drop if the agent is still not quiet. Flume's `--force` acts only on an agent that is not quiet. So one forced drop after the wait does both: where the agent went quiet, Flume drops the place as an unforced drop does; where it did not, Flume ends the agent and drops the place. The runner runs at most two of Flume's commands for one drop: the drop and the forced drop.

The first command was refused before it acted, and it committed nothing in Flume. So the place sees one drop, and the act has one answer. This keeps `each-act-runs-one-tools-command-once` in what it protects: an act carried out once, with one answer.

## Decision 3: the wait is 60 seconds on the runner's clock, and a stop ends it

`carry::DROP_WAIT` is 60 seconds. An agent that is ending its turn has time to go quiet, and a dropped agent has little time to submit.

The wait is the runner's pause: `Edge::pause` on the edge's clock until the wait has passed or the runner stops (`a-residents-core-stays-synchronous-behind-a-tokio-edge`; `the-runtime-flavour-is-chosen-in-main-and-tests-pause-tokios-clock`). `hands::carried` and `Carrier` take it as `hands::Pause`, a closure that waits and says whether the runner is still running. A test gives one that records the wait and returns at once, so no test asserts a bound on real time (`a-gate-test-asserts-no-real-time-bound`).

Where the runner stops during the wait, the job runs no forced drop. The part keeps no answer for the act, and says `not carried out: the runner stopped before it asked again forced`. A part that is finishing, as the runner stops, starts no forced job, since a stopped part starts no new command (core.10). The next start carries the act out again: the unforced drop, then the wait and the forced drop where Flume refuses it again.

`run --once` waits for every command it starts (core.50). So its pass waits the 60 seconds and carries the forced drop to its answer.

## Options not taken

- **Force every drop at once.** Flume's force ends a working agent with no chance to go quiet. The brief asks again after a wait.
- **Ask again unforced after the wait, then force on a second refusal.** That makes three of Flume's commands where one forced drop does the same, since Flume's force acts only on an agent that is not quiet.
- **Keep the wait across passes in the part.** The part would need the wait in its report, which goes to the control plane, or it would lose the wait at each `run --once`. A job that waits keeps the act in flight, so the act is taken once and its order on its launch holds.
- **Wait in the thread of the first drop, and read the refusal there.** A thread would judge Flume's answer, which only the part does.
- **Answer the refusal, and let crew ask again.** Crew would need to tell this refusal from its other refusals, and every control plane would repeat it. The runner owns the drops that it carries.

## Risks

- Flume can change its words. Its conformance suite holds every not-quiet refusal to the words "not quiet", and the runner reads only those words.
- An agent can be asking a question. It never goes quiet by itself, so the forced drop ends it after the wait. The work is being dropped, so its question is dropped with it.
