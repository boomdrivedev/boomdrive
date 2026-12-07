# Proposal

## Why

The set's interval jobs have no bound on a run's length, so one hung run holds a job for good. On afterthought's hosts, the launchd job `boomdrive-sccache-places-refresh` hung and never ran again. launchd keeps no bound on a run's length, and it starts no run of a job while one runs. On mac-studio the hangs were at `_dyld_start` under macOS's scan, which holds a program from the Nix store before it runs. On NixOS, the refresh's service sets no start timeout, and millpond's tick, a oneshot service, has none by systemd's default. So the same hang holds those jobs too.

## What Changes

- **Each interval job of the set ends a run once it passes its bound.** The next interval then starts a fresh run. Each ending writes one line, with the time, in the job's log. This holds for the places' server's refresh, for millpond's tick and for any later job of the set's that the service manager starts on a timer.
- **On NixOS, systemd's own limit keeps the bound.** Each such service sets `TimeoutStartSec` to its bound and `TimeoutStopSec` to its grace. At the bound, systemd writes that the start timed out in the job's journal, and sends TERM to every process of the service, then KILL after the grace.
- **On nix-darwin, macOS's own programs keep the bound.** Each such job's program is the lines of `nix/modules/interval-bound.sh`, held in the job's plist and run by `/bin/sh`. They run the job's line, and at the bound they write the line, send TERM to the run and to each process under it, and send KILL to what is left after the grace. They run only `/bin/sh`, `/bin/sleep`, `/bin/date` and `/usr/bin/pgrep`, never a program from the Nix store.
- **The refresh gives up its wait for the places' lock after 120 seconds, and stops nothing.** Once it holds the lock, it ignores TERM, so the bound never cuts its stop and start again short. Its bound is 240 seconds, with a grace of 90.
- **millpond's tick ends at 600 seconds, with a grace of 10.** TERM goes to every process of the tick, git's among them, which then removes its lock files. millpond's own contract makes an ended tick safe.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `service-modules`: each interval job of the set ends a run at its bound. The refresh gives up its wait for the places' lock after 120 seconds, and ignores TERM while it holds the lock. millpond's tick ends at its bound.

## Impact

- `nix/modules/interval-bound.sh`, new: the bound's lines on nix-darwin, which a Mac's `/bin/sh` reads.
- `nix/modules/interval.nix`, new: each platform's form of a job's bound.
- `nix/modules/caches.nix`, `nix/modules/caches-refresh.sh`: the refresh's wait for the lock, its bound, and TERM ignored while it holds the lock.
- `nix/modules/darwin.nix`, `nix/modules/nixos.nix`, `nix/modules/millpond.nix`: each interval job's bound.
- `nix/tests/interval-bound.sh`, `nix/tests/interval.nix`, new, `nix/tests/caches-refresh.sh`, `nix/tests/caches.nix`, `nix/tests/millpond.nix`, `nix/tests/default.nix` and `nix/check.sh`: the cases.
- README's install with nix and `CLAUDE.md`'s description of the modules.
- No tool's own file or module changes, and no option of the set's. A host takes the change at its next switch, and does nothing by hand.
- Boom: the change relies on `the-places-compiler-cache-server-starts-again-when-no-compile-runs-through-it`, `the-service-manager-ticks-millpond`, `no-try-of-a-git-call-to-a-remote-runs-past-thirty-seconds` and `nothing-detached`. It proposes the rule `each-interval-job-of-the-set-ends-a-run-at-its-bound` and the decision `an-interval-jobs-bound-is-kept-by-what-a-hang-cannot-hold`.
