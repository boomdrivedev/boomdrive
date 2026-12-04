# Design

## Context

sluice's host process holds a host's queues. From sluice v0.116.3, a read of sluice's (a status, an overview, a watch) asks only a host process that answers, and starts none. A host process that a change of sluice's starts ends once nothing is in play. `sluice daemon` is the same host process, kept running, which never ends for being idle (sluice's commands reference, "`sluice daemon`" and "Who runs the rounds").

Flume reads a place's submission through sluice's reads. So where no `sluice daemon` runs, the host process that the submit started can end before Flume reads the submission held, and Flume then reads `sluice host answers on no socket`. The runner never carries the place's submission held, the control plane never sends it, and nothing lands.

The decision `the-service-manager-starts-each-resident@d0e66e466414` (accepted) says what holds: "where Boomdrive runs, the service manager starts `sluice host`. On a bare install, the first command starts it." A runner host is where Boomdrive runs. The set has two ways to make a runner host:

- the modules, `services.boomdrive.enable` on nix-darwin or NixOS, the NixOS quick start among them;
- `boomdrive setup`, on a Mac Nix does not manage, the Mac's quick start.

Neither starts `sluice daemon` today. sluice's own modules have the service, `services.sluice.daemon.enable`, off by default: a launchd agent of the primary user on nix-darwin and a systemd user unit of `services.sluice.user`, who lingers, on NixOS. With it on, sluice's module also sets `[daemon] managed = true` in sluice's file by default, so no sluice command starts a host process of its own beside the daemon.

## Decision 1: the runner's switch turns on sluice's daemon

`nix/modules/tools.nix` sets `services.sluice.daemon.enable = lib.mkDefault true` where `services.boomdrive.enable` is on, beside `services.sluice.enable`. A host's own value wins, `false` among them. Without the runner, the modules set nothing of the daemon's, and sluice's own default holds: off.

The daemon is sluice's own module's service, which the rule `each-tools-module-writes-its-own-file-from-one-option-per-key@95393f783845` admits ("a module that runs a process of sluice's other than by sluice's own module's daemon" breaks it). The Boomdrive module writes no file of sluice's and no unit of its own for it. `[daemon] managed = true` comes from sluice's module, by its own default.

## Decision 2: setup loads sluice's daemon as a launchd agent of the login

A Mac that setup sets up has no module, so setup keeps the daemon running as it keeps the runner: a launchd agent of the login. Setup writes `~/Library/LaunchAgents/io.github.agentplot.sluice.plist`, with sluice's nix-darwin agent's keys under setup's label:

- the program `/bin/sh -c '/bin/wait4path /nix/store && exec sluice daemon'`, `sluice` found by name on the agent's `PATH`, which is the runner's agent's: the person's profiles, then the system's folders. A new profile changes no plist;
- `RunAtLoad`, `KeepAlive`, `ThrottleInterval` 30, `ProcessType` `Interactive`;
- `AbandonProcessGroup` false and `ExitTimeOut` 75, so a stop ends the daemon's runs with it (`sluices-runs-end-with-its-host-process`);
- `HOME`, and the log `~/Library/Logs/sluice-daemon.log`.

The label is under the address of setup's runner's agent, `io.github.agentplot`, so one setup's agents are named alike.

Setup loads the daemon's agent before the runner's, by the same steps: `launchctl print gui/<uid>/io.github.agentplot.sluice`, then `bootstrap` where it finds none, `bootout` first where the plist changed and the agent is loaded, and neither where both hold. So the runner starts with sluice's host already kept. A refusal of `launchctl`'s refuses setup with its words, as for the runner's. The answer gains `sluice_daemon`, with `file`, `plist` and `outcome`, beside `service`. Without `--json`, setup says one line for it.

Setup runs no `sluice` and checks none on its `PATH`. The install step puts sluice in the profile that the agent's `PATH` reads.

Setup writes no file sluice reads. `[daemon] managed` stays as the person's sluice file has it: unset, a command that finds no host process answering starts one, which `sluice daemon` then takes the place of. After `nix profile upgrade`, the daemon needs no restart: a newer sluice's command has it start afresh as that sluice, keeping its runs.

## Decision 3: the quick start's landing runs the daemon that setup's agent runs

`a_change_the_drive_is_given_lands` runs setup over stand-ins, `launchctl`'s among them, so no agent is loaded. The test already starts `flume host` itself, as a resident in a process group of its own that ends with the test (`a-leaked-child-fails-its-test`). It starts `sluice daemon` the same way, by the program line it reads from the plist that setup wrote, under the scratch host's environment, in the place of launchd. So the test fails where setup's agent would run no daemon, and no person starts one by hand.

## Options not taken

- **Flume or the runner starts sluice's host.** The decision gives each resident to the service manager. The runner runs only what planning or a person asked for (`a-host-runs-only-the-work-that-planning-or-a-person-asked-for`), and keeps no resident of another tool's.
- **A quick start step that loads the plist by hand.** Setup already loads the runner's agent; one command sets up the host.
- **Setup sets `[daemon] managed = true`.** Setup would write sluice's file (`a-tools-file-is-written-only-by-its-own-module-by-hand-or-by-a-local-layer`).
- **The test runs `sluice daemon` by its own words.** It would pass where setup's plist runs no daemon.

## Risks

- A Mac that takes the set by `install.sh` and `boomdrive enroll`, with no setup, keeps no daemon: enroll loads setup's runner agent alone. That path is the hosted control plane's, and this change does not touch it.
- A sluice that is not in the person's profile leaves the agent's program failing, started again each 30 seconds. The install step installs sluice, and its log says so.
