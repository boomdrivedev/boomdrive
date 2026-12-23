# Proposal

## Why

A change of Flume's status wakes a crew part up to four times a minute, and each pass asks the remote for crew's state again: 4 calls, and one more for each other runner. Each pass starts at least 25 short git processes, on a computer whose person asked for the number of such processes to fall. weir-branch now reads and writes from its copy, so only the part's own fetches keep the calls there, and `sluice-host-alone-fetches-and-only-when-an-act-asks` gives the part one fetch a minute.

What crew's implementation starts in one pass, its pull and its report, with `r` other runners' branches in the state repository. Today's numbers were measured on 2026-12-23 at `2e060629e` for `r` of 0, 1 and 2, by a `git` and a `recfix` on the `PATH` that log each call. The numbers after are read from weir-branch's code at the pinned revision, and this change's test counts them.

| One pass | Today | After | Calls to the remote today | After |
|---|---|---|---|---|
| Woken, the report unchanged | 25 + 9r | 0 | 4 + r | 0 |
| Woken, one place's status changed | 42 + 9r | 10 | 5 + r | 1, the push |
| The timer's, nothing changed | 25 + 9r | 4 + r | 4 + r | 1, the fetch |

With one other runner, a minute of four passes that change nothing starts 136 processes today and 5 after. Where each of the four changes a status, it starts 204 today and 45 after.

## What Changes

- The part fetches crew's state at the pass its timer makes and at no other time. One `git fetch` brings `<label>/main` and every `<label>/runner/*`, and the other runners' branches are listed from the copy. The part runs no `git ls-remote`.
- A pass that a change of Flume's status wakes reads the copy, and starts no process to read it. It pushes only its own report, only where the report changed, and fetches only if the push is refused.
- Each pull is told whether a change of Flume's status alone made its pass due.
- A woken pass no longer moves the part's timer, so the pass that fetches comes each minute however often Flume's status changes. Where the timer comes due within 15 seconds of a woken pass, it waits out the 15 seconds.
- **A launch that names no host starts up to a minute later.** Its claim is checked against the other runners' branches by the timer's next fetch, not by a second round of fetches in the same pass, and only the timer's passes claim. `boomdrive run --once` claims such a launch and does not launch it.
- After a failed fetch, woken passes are unread with the same words and start no git, until the timer's next pass.
- A test drives the runner's own loop with crew's part through 100 wakes in one minute of a paused clock, and counts 1 fetch. Another counts the processes of each pass in the table.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `child-processes`: the git calls of the runner's own to a remote are its clones' fetches alone, since crew's listing goes.
- `crew-control-plane`: when the part fetches, what a woken pass reads and writes, and when a claim is checked. The requirements of the listing go, and those of a call's limit and of the runner's stop name the fetch and the push.
- `running`: a woken pass leaves the part's timer as it stands, and the timer's pass keeps the floor after a woken one.
- `control-plane-interface`: a pull is told whether a change alone made its pass due.

## Impact

- `crates/boomdrive-control`: `ControlPlane::pull`'s signature, the fake and the shared cases.
- `crates/boomdrive-crew`: `src/read.rs`, `src/write.rs`, `src/lib.rs` and their tests.
- `crates/boomdrive-hosted/src/plane.rs`: takes the new argument and reads it for nothing.
- `crates/boomdrive`: `src/run.rs`, `src/carry.rs`, and the tests that stand in a control plane.
- `README.md`: when a part passes, and how crew's state is read.
- crew changes in nothing: the branches, their files and their formats stand. A host with this change and one without it claim safely against each other, since each still reads the other's branch after its own claim.
- Outside this change, each control pass, woken or not, still starts `flume --version`, `sluice --version` and `git --version` for its hello, one `millpond tick` for each inbox, and sluice's reads of the submissions and previews it carries. A commit that changes a place still runs `crew _reported` once.
