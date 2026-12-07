# Design

## Context

See proposal.md for why. This design rests on these claims in Boom:

- `the-places-compiler-cache-server-starts-again-when-no-compile-runs-through-it`: the refresh waits for the places' lock exclusive, stops the places' server, and lets the lock go only once a server answers again, so no compile finds the socket without a server.
- `the-service-manager-ticks-millpond`: the host's service manager runs millpond's tick on a timer.
- `no-try-of-a-git-call-to-a-remote-runs-past-thirty-seconds`: weir-bounded ends each try of a remote git call at 30 seconds. It asks the try's process group to end with TERM, gives it 2 seconds, then kills it, because git, asked, removes its lock files.
- `nothing-detached`: no process that a run started outlives it.

It proposes the rule `each-interval-job-of-the-set-ends-a-run-at-its-bound` and the decision `an-interval-jobs-bound-is-kept-by-what-a-hang-cannot-hold`, which wait on the person.

**The service managers.** launchd has no key that bounds a run of a job: `TimeOut` is an idle time it hands a job, and `ExitTimeOut` is the time between TERM and KILL when launchd stops a job. launchd starts no run of a job while one runs. systemd ends a oneshot service's run at `TimeoutStartSec`, which is off by default for a oneshot. At that limit it writes `start operation timed out` in the unit's journal, sends TERM to each process of the service's cgroup, and KILL to what is left after `TimeoutStopSec`.

**millpond's tick contract**, read from millpond's statement, `design/millpond/requirements.md` of boomdrivedev/blueprints, and millpond v0.1.0's code, the set's tag:

- Each write to an inbox is one commit made through a temporary index, landed only while the branch is at the tip it was formed on (4; C.2). An ended write leaves the branch as it was.
- The per-host state, each adapter's cursor and status, is written whole by replacing its file (88).
- A run that is not complete moves no cursor, and keeps every capture it took (23, 24). millpond takes an adapter's lines only once the adapter has exited.
- A lock that an ended holder leaves, an adapter's (22) or the inbox's `weir.lock` (C.2), stands until it is older than the settings' stale age, one hour by default. Then the next writer breaks it. Until then, a tick says that the adapter is running, or waits for the inbox's lock.
- millpond sets no limit on how long a run takes (108). An adapter runs in millpond's process group. Each try of a remote git call runs in a process group of its own, which weir-bounded ends at its limit (C.3).

So a tick ended at any moment leaves no write half applied. What git leaves is the one risk: a git killed with KILL leaves its lock files in the bare cache, and no stale age breaks them. A git asked with TERM removes them.

**The runs.** deneb's log of the refresh, `~/Library/Logs/boomdrive-sccache-places-refresh.log`, holds 605 runs from 2026-12-05 14:37Z to 2026-12-07 19:04Z. launchd starts the next run 300 seconds after a run ends, so a run's length is the gap between two lines less 300 seconds. The longest was 84 seconds: a wait for the lock, then the minute of tries after a stop that no server answered. The longest wait for the lock before a stop that a server answered was about 60 seconds. No run of deneb's hung. deneb keeps no inbox, so it runs no tick. macbook-pro has been offline since 2026-11-30, so its logs were not read. millpond-tick.sh writes no time, so no log gives a tick's length.

## Goals / Non-Goals

**Goals:**

- Each interval job of the set, on nix-darwin and on NixOS, ends a run once it passes its bound, and the next interval starts a fresh run.
- Each ending writes one line, with the time, in the job's log.
- No program from the Nix store keeps the bound on nix-darwin.
- Ending a run leaves nothing half done: the refresh stops nothing while it waits, and once it holds the lock its stop and start again run to their end; millpond's tick ends only as its contract makes safe.

**Non-Goals:**

- A change to what any job does within its bound, beyond the refresh's wait.
- A bound on the jobs that the service manager keeps alive, the residents and the compiler cache servers.
- The cause of macOS's scan holding a program at `_dyld_start`.

## Decisions

### Decision 1: on NixOS, systemd's own limit on a oneshot's run

Each interval job's service sets `TimeoutStartSec` to its bound and `TimeoutStopSec` to its grace. systemd keeps the limit, and no hang of the job's processes holds systemd. systemd's own line, `start operation timed out. Terminating.`, carries the time in the job's journal, so the modules write no line of their own.

Alternative: a watchdog in the service's script, as on nix-darwin. Rejected: systemd has its own limit, and the cgroup reaches every process of the run, a process group of its own among them.

### Decision 2: on nix-darwin, macOS's own programs keep the bound

Each interval job's `ProgramArguments` is `/bin/sh -c <interval-bound.sh's lines> <job> <bound> <grace> <line>`. The lines are in the plist, which launchd reads at load, so neither the Nix store nor its volume holds them. They run the job's line by `/bin/sh` in the background and wait for it, with a timer of `/bin/sleep` that sends them ALRM. A run that ends within its bound ends them with its own exit, and they end the timer. At the bound they:

1. write `<time> boomdrive: <job> ran past its bound of <bound> seconds, so it is ended` to the job's log, by `/bin/date`;
2. send TERM to the run and to each process under it, found generation by generation with `/usr/bin/pgrep -P`;
3. send KILL to the run and each process under it that is left after the grace, and end.

A TERM from launchd, which stops the job, goes to the run and each process under it too. The ending follows weir-bounded's: ask with TERM, give a grace, then kill. It reaches every process under the run, a process group of its own among them, so nothing that the run started outlives it (`nothing-detached`).

Alternatives:

- **A watchdog script in the store.** Rejected: the store's volume, or the scan of a program in it, could hold it.
- **The run in a process group of its own, by `set -m`, ended by its group.** Rejected: weir-bounded runs each remote try of millpond's in a group of its own, which the run's group misses.
- **`/bin/ps` for the processes under the run.** Rejected: `ps` is setuid, and a sandbox, as sluice's that runs the cases, refuses it. `pgrep` reads the same with no setuid.
- **KILL at the bound, with no grace.** Rejected: a git killed so leaves its lock files in millpond's bare cache, which no stale age breaks.

### Decision 3: the refresh gives up its wait, and ignores TERM once it holds the lock

`caches-refresh.sh` takes a sixth argument, the most seconds it waits for the places' lock, 120. It waits with flock's own `-w`, and where the time passes, it says so in one line and ends having stopped nothing. The next interval waits again. From the lock on, it ignores TERM, and each program it runs ignores it too, so neither the bound's TERM nor systemd's cuts the stop and the start again short. That part ends by its own limit, a minute after the stop.

The refresh's bound is 240 seconds: its wait of 120, then that minute, with room. deneb's longest run was 84 seconds. Its grace is 90 seconds, longer than that minute, so KILL comes only to a program of that part that hung past its own limit. By then the service manager has long started the places' server again, so no compile finds the socket without a server.

Alternative: the bound's TERM alone ends the wait. Rejected: a run whose wait ends near the bound would hold the lock across it. With its own wait well below the bound, an ordinary run never meets the bound.

### Decision 4: millpond's tick ends at 600 seconds, with a grace of 10

The bound is far above an ordinary tick, each of whose remote calls weir-bounded ends at 30 seconds, and below millpond's default stale age of a lock, one hour. No log gives a tick's length (Context). TERM reaches millpond, each adapter it runs and each git try in its own group, and git removes its lock files within the grace. millpond itself ends at TERM, and its contract makes that safe at any moment (Context). An adapter lock or an inbox lock that the ended tick held stands until it is stale, as millpond's contract says, and the ticks until then say so.

## Risks / Trade-offs

- **A tick ended between a launch and its send's record.** millpond launches a place for a rule's item first, then records the send. A tick ended between the two leaves the item with no send, and a later tick launches again with the same name. A crash of the host leaves the same. The bound is far above a tick's length, so it ends an ordinary tick at that point only where the tick hung there.
- **An ended tick holds the next ticks back for up to an hour.** Where it held the inbox's lock, each next tick that writes waits for it until it is stale, and each meets the bound and is ended, one line each.
- **The tick's bound rests on no measured run.** macbook-pro's logs were not read. Where a tick's ordinary length nears 600 seconds, its bound rises.
- **A process that ignores KILL.** A process held in the kernel, as by a scan, ends only when the kernel lets it go. The bound's lines end anyway, so launchd starts the next run.

## Migration Plan

1. A host takes the change at its next switch, and does nothing by hand.
2. The switch changes each interval job's plist or unit, so the service manager loads it again.

Rollback is the previous release's switch.
