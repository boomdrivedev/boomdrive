# Tasks

Work through the tasks in order. A task is done once the check it names passes, run as it names it.

- **The checks.** A case named in a task is a key of a file under `nix/tests`, or a case of a script that `nix/check.sh test` runs, which `sluice exec main -- moon run nix:test` prints as `nix: <case>: <what>` where it fails, an evaluated case on each platform suffixed ` on nix-darwin` and ` on NixOS`. Each case named here is the spec's scenario of the same name. Every case of `nix:test` that held before still holds.
- **What no task changes.** Any tool's own file or module, millpond-tick.sh, the compiler cache servers' jobs, the residents' jobs, and the runner.

## 1. The bound's lines on nix-darwin

- [x] 1.1 `nix/modules/interval-bound.sh`, new, run as `/bin/sh -c <its lines> <job> <bound> <grace> <line>`, runs the line by `/bin/sh` and waits for it. A run within its bound ends it with the run's exit. At the bound it writes one line with the time to the job's log, sends TERM to the run and each process under it, found by `/usr/bin/pgrep -P`, and KILL to what is left after the grace. A TERM it takes goes to the run and each process under it. It runs only `/bin/sh`, `/bin/sleep`, `/bin/date` and `/usr/bin/pgrep` (design Decision 2). `nix/tests/interval-bound.sh`, new, runs it under BOOMDRIVE_MAC_SH's bash 3.2.57 in POSIX mode, and `nix/check.sh test` runs it. True when `sluice exec main -- moon run nix:test` passes, proving *A run that hangs is ended at its bound, and the next interval runs*, *A run that ignores TERM is killed after its grace*, *A run within its bound ends with its own exit* and *launchd's stop ends the run*, and `sluice exec main -- moon run nix:mac-sh` passes, reading `interval-bound.sh`.

## 2. Each interval job of the set ends a run at its bound

- [x] 2.1 `nix/modules/interval.nix`, new, gives a job's `ProgramArguments` on nix-darwin, the bound's lines with the job's name, its bound, its grace and its line, and its `TimeoutStartSec` and `TimeoutStopSec` on NixOS (design Decisions 1 and 2). `nix/tests/interval.nix`, new, holds every interval job of the set's to them. True when `sluice exec main -- moon run nix:test` passes, proving *Each interval job of the set ends a run at its bound*.
- [x] 2.2 `nix/modules/caches-refresh.sh` takes a sixth argument, the most seconds it waits for the places' lock, waits with flock's `-w`, says that it gives up its wait and stops nothing where the time passes, and ignores TERM once it holds the lock. `nix/modules/caches.nix` gives it 120, and the refresh's bound, 240 seconds with a grace of 90, which `darwin.nix` and `nixos.nix` give its job (design Decision 3). `nix/tests/caches-refresh.sh` runs it with the wait and under its bound's lines. True when `sluice exec main -- moon run nix:test` passes, proving *The places' server's refresh*, *The refresh waits for each compile through the places' server*, *The refresh holds the lock until a server answers again*, *The refresh with no places' server*, *The refresh gives up its wait for the places' lock*, *The bound ends a refresh that waits for the lock, which stops nothing* and *The bound never cuts the stop and the start again short*.
- [x] 2.3 `nix/modules/millpond.nix` gives the tick's job its bound, 600 seconds with a grace of 10, on nix-darwin and on NixOS (design Decision 4). True when `sluice exec main -- moon run nix:test` passes, proving *The tick on nix-darwin*, *The tick on NixOS* and *No inbox, no tick*.
- [x] 2.4 The flake's files are nixfmt's and pass statix, deadnix and actionlint. True when `sluice exec main -- moon run nix:format nix:lint` passes.

## 3. The words

- [x] 3.1 README's **Installing with nix** says that each interval job ends a run at its bound, with each job's bound, and the refresh's wait for the lock. `CLAUDE.md`'s description of the modules says so. True when `sluice exec main -- moon run root:format` passes.

## 4. The specs

- [x] 4.1 The change's delta passes OpenSpec's strict check and archives cleanly. True when `devenv shell -- openspec validate each-interval-job-ends-a-hung-run --strict` and `sluice exec main -- moon run root:changes` pass.
