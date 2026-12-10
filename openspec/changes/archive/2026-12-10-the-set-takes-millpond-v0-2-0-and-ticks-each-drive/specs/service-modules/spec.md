# Spec Delta

## REMOVED Requirements

### Requirement: The modules write millpond's host configuration from one place

**Reason**: millpond v0.2.0 keeps each drive's inbox in its store for the drive and refuses a host configuration that names an inbox, so the configuration is written where a drive is named, not an inbox.

**Migration**: "The modules write millpond's host configuration where a drive is named". A host removes `services.boomdrive.millpond.settings.inbox` and names each drive in `services.boomdrive.millpond.drives`.

### Requirement: An inbox named twice or secrets in the store fail evaluation

**Reason**: millpond's host configuration names no inbox, so an inbox named twice is no longer a case; an inbox named at all fails evaluation.

**Migration**: "A drive named twice, an inbox, or secrets in the store fail evaluation".

### Requirement: The service manager ticks each inbox millpond's configuration names

**Reason**: millpond v0.2.0's tick takes `--drive` and no longer takes `--inbox` or `--json`.

**Migration**: "The service manager ticks each drive the host names", by `millpond tick --drive <drive>` for each drive `services.boomdrive.millpond.drives` names.

### Requirement: A tick refused stops no other tick

**Reason**: The tick runs once for each drive, not each inbox.

**Migration**: "A refused tick of a drive stops no other tick", whose line names the drive.

## ADDED Requirements

### Requirement: The modules write millpond's host configuration where a drive is named

With millpond's switch on and its package, and `services.boomdrive.millpond.drives` naming any drive, the modules SHALL render millpond's host configuration from `services.boomdrive.millpond.settings` at evaluation, each key as millpond names it, and link it at each activation at `~/.config/millpond/config.toml`. The configuration SHALL name no inbox. With no drive named, they SHALL render and link nothing of millpond's (record 0033).

#### Scenario: Two drives

- **WHEN** a system names the drives `home` and `work`, with the host `deneb` and a secrets folder
- **THEN** millpond's configuration renders the host, the secrets folder and the declarations, and no inbox, and the activation links it at millpond's own path, on nix-darwin and on NixOS

#### Scenario: No drive

- **WHEN** a system turns on `services.boomdrive` and names no drive
- **THEN** no configuration of millpond's is rendered or linked

### Requirement: A drive named twice, an inbox, or secrets in the store fail evaluation

A drive `services.boomdrive.millpond.drives` names more than once, a `services.boomdrive.millpond.settings.inbox`, or a `secrets` folder in the Nix store, SHALL fail evaluation, naming it (record 0033; core.4). The failure of an inbox SHALL name `services.boomdrive.millpond.drives` as the place of each drive the host ticks, since millpond refuses a host configuration that names an inbox.

#### Scenario: A drive named twice

- **WHEN** a system names the drive `home` twice
- **THEN** its evaluation fails, saying a drive is named more than once

#### Scenario: An inbox in millpond's settings

- **WHEN** a system names the drives `home` and `work` and sets `services.boomdrive.millpond.settings.inbox` to one inbox
- **THEN** its evaluation fails, naming `services.boomdrive.millpond.settings.inbox` and `services.boomdrive.millpond.drives`

### Requirement: The service manager ticks each drive the host names

With millpond's switch on, its package, and a drive named, the modules SHALL declare one job of the set's user, `boomdrive-millpond-tick`, which the service manager starts every 60 seconds and never twice at once, with a bound of 600 seconds and a grace of 10: a launchd user agent on nix-darwin, a oneshot user service with a user timer on NixOS. Each start SHALL run `millpond tick --drive <drive>` for each drive named, in order (the-service-manager-ticks-millpond).

#### Scenario: The tick on nix-darwin

- **WHEN** a nix-darwin system turns on `services.boomdrive` and names the drives `home` and `work`
- **THEN** it declares the launchd user agent `boomdrive-millpond-tick`, started every 60 seconds, neither kept alive nor run at load, whose line, run by the bound's lines with its name, `600` and `10`, waits for `/nix/store` and ticks `home`, then `work`, with the installed millpond

#### Scenario: The tick on NixOS

- **WHEN** a NixOS system turns on `services.boomdrive` for `alice` and names the drives `home` and `work`
- **THEN** it declares the systemd user service `boomdrive-millpond-tick` of type `oneshot`, for `alice` alone, with `TimeoutStartSec` `600s` and `TimeoutStopSec` `10s`, ticking `home`, then `work`, and the user timer `boomdrive-millpond-tick`, wanted by `timers.target`, for `alice` alone, every `60s`

#### Scenario: No drive, no tick

- **WHEN** a system turns on `services.boomdrive` and names no drive, or sets `services.boomdrive.millpond.enable = false` and names drives
- **THEN** it declares no job `boomdrive-millpond-tick`, on nix-darwin and on NixOS

### Requirement: A refused tick of a drive stops no other tick

Each tick that millpond refuses, or that gives no answer, SHALL be said in one line naming the drive and millpond's words, and SHALL stop no tick after it. The job SHALL exit 0. It SHALL read nothing of a tick's answer but its exit.

#### Scenario: The first drive's tick refused

- **WHEN** the job runs for the drives `home` and `work`, and millpond exits 1 for `home`, saying `no such drive`
- **THEN** one line names `home` and `no such drive`, `work` is ticked after it, and the job exits 0

#### Scenario: Every tick held

- **WHEN** millpond exits 0 for each drive
- **THEN** the job says nothing and exits 0

## MODIFIED Requirements

### Requirement: The modules install millpond by its own switch, replaceable or dropped

Wherever `services.boomdrive.millpond.enable` is on, by default where `services.boomdrive.enable` is, with the set's switch or without, the modules SHALL install `services.boomdrive.millpond.package`, the set's millpond by default, in the system profile. A host's own package SHALL replace it, and `null`, or the switch off, SHALL install none, write no millpond configuration and declare no tick of millpond's (record 0033; record 0023 as amended on 2026-11-18; core.63).

#### Scenario: The set's millpond

- **WHEN** a system turns on `services.boomdrive` and names no millpond
- **THEN** the set's millpond is in its system packages, on nix-darwin and on NixOS

#### Scenario: No millpond

- **WHEN** a system sets `services.boomdrive.millpond.package = null` and names drives
- **THEN** no millpond is installed, no configuration of millpond's is rendered, and no job `boomdrive-millpond-tick` is declared

#### Scenario: millpond without the runner

- **WHEN** a system leaves `services.boomdrive` off and names drives, first leaving `services.boomdrive.millpond.enable` as it is, then turning it on, with `services.boomdrive.user = "alice"` on NixOS
- **THEN** the first installs no millpond and renders no configuration of millpond's; the second installs the set's millpond, renders its configuration, links it as the set's user and declares the job `boomdrive-millpond-tick`, failing no assertion, on nix-darwin and on NixOS

#### Scenario: millpond's switch off with the runner

- **WHEN** a system turns on `services.boomdrive`, sets `services.boomdrive.millpond.enable = false` and names drives
- **THEN** no millpond is installed, no configuration of millpond's is rendered or linked, and no job `boomdrive-millpond-tick` is declared

### Requirement: Each interval job of the set ends a run at its bound

Each job of the set's that the service manager starts on a timer SHALL end a run once it passes its bound, writing one line with the time in its log, so the next interval starts a fresh run. On NixOS, systemd's own limit SHALL end it. On nix-darwin, interval-bound.sh's lines, held in its plist and run by `/bin/sh`, SHALL end it, running no program from the Nix store. A run's processes SHALL have the job's grace after TERM before KILL.

#### Scenario: Each interval job of the set ends a run at its bound

- **WHEN** a system turns on `services.boomdrive`, its check caches and a drive millpond ticks
- **THEN** on nix-darwin each launchd job named `boomdrive-*` that launchd starts on a timer, the refresh and the tick among them, runs `/bin/sh -c` with interval-bound.sh's lines, its name, its bound, its grace and its line; and on NixOS each service that a timer named `boomdrive-*` starts sets `TimeoutStartSec` and `TimeoutStopSec` in seconds

#### Scenario: A run that hangs is ended at its bound, and the next interval runs

- **WHEN** the bound's lines run, by macOS's `/bin/sh`, a job whose first run starts a child and hangs, with a bound of 1 second, and then run it again
- **THEN** the first run and its child are ended, the job's log holds one line, the time, then that the job ran past its bound of 1 seconds, so it is ended, the first run exits 143, and the second run runs to its end and exits 0

#### Scenario: A run that ignores TERM is killed after its grace

- **WHEN** the bound's lines run a job that ignores TERM, with a bound of 1 second and a grace of 1
- **THEN** the job is killed, its log holds the one line of an ending, and the run exits 137

#### Scenario: A run within its bound ends with its own exit

- **WHEN** the bound's lines run a job that says a word and exits 3, well within its bound
- **THEN** the run exits 3, the job's log holds only its word, and no timer of the bound is left

#### Scenario: launchd's stop ends the run

- **WHEN** the bound's lines run a job, and take TERM, as launchd stops a job
- **THEN** the job takes TERM and ends, the lines exit 143, and the job's log holds no line of an ending

### Requirement: The modules install headwater by its own switch, replaceable or dropped

Wherever `services.boomdrive.headwater.enable` is on, by default where `services.boomdrive.enable` is, with the set's switch or without, the modules SHALL install `services.boomdrive.headwater.package`, the set's headwater by default, in the system profile. A host's own package SHALL replace it, and `null`, or the switch off, SHALL install none and give millpond and Flume nothing of headwater's (each-tool-of-the-set-has-a-switch-of-its-own).

#### Scenario: The set's headwater

- **WHEN** a system turns on `services.boomdrive` and names no headwater
- **THEN** the set's `headwater` is in its system packages, failing no assertion, on nix-darwin and on NixOS

#### Scenario: headwater without the set's switch

- **WHEN** a system leaves `services.boomdrive` off and names a drive with millpond's switch on, first leaving `services.boomdrive.headwater.enable` as it is, then turning it on, with `services.boomdrive.user = "alice"` on NixOS
- **THEN** the first installs no headwater and gives millpond and Flume nothing of headwater's; the second installs the set's `headwater`, failing no assertion, on nix-darwin and on NixOS

#### Scenario: headwater's switch off with the set's

- **WHEN** a system turns on `services.boomdrive`, sets `services.boomdrive.headwater.enable = false` and names a drive
- **THEN** no headwater is installed, millpond's configuration declares no adapter of headwater's, and Flume's sources name no `headwater`, on nix-darwin and on NixOS

#### Scenario: No headwater

- **WHEN** a system turns on `services.boomdrive`, sets `services.boomdrive.headwater.package = null` and names a drive
- **THEN** no headwater is installed, millpond's configuration declares no adapter of headwater's, and Flume's sources name no `headwater`, on nix-darwin and on NixOS

### Requirement: headwater's plugin is the set's only beside the set's headwater

`services.boomdrive.headwater.plugin` SHALL be the set's `headwater-boomdrive-plugin` by default where `services.boomdrive.headwater.package` is the set's headwater, and none where it is not. A host's own plugin SHALL replace the default, and `null` SHALL give none (each-tool-of-the-set-has-a-switch-of-its-own; plugins-come-from-the-tools-flake).

#### Scenario: The set's plugin beside the set's headwater

- **WHEN** a system turns on `services.boomdrive` and names no headwater and no plugin
- **THEN** `services.boomdrive.headwater.plugin` is the set's `headwater-boomdrive-plugin`, on nix-darwin and on NixOS

#### Scenario: A host's own headwater

- **WHEN** a system turns on `services.boomdrive` and names a headwater of its own and no plugin
- **THEN** its system profile holds that headwater and not the set's, and `services.boomdrive.headwater.plugin` is none, on nix-darwin and on NixOS

#### Scenario: A host's own plugin

- **WHEN** a system turns on `services.boomdrive`, names a headwater of its own and a plugin of its own, and names a drive
- **THEN** millpond's configuration declares the host's plugin's `adapter.toml`, and Flume's source `headwater` names the host's plugin's kinds folder, on nix-darwin and on NixOS

### Requirement: millpond's declarations name headwater's adapter by default

Where headwater's switch is on with a plugin, `services.boomdrive.millpond.settings.declarations` SHALL hold the plugin's `adapter.toml` by default, so millpond's host configuration declares headwater's adapter. A host's own list SHALL replace the default whole. With headwater's switch off, or no plugin, the default SHALL be empty (headwaters-plugin-carries-the-whole-update-path-as-one-package).

#### Scenario: The set's adapter declared

- **WHEN** a system turns on `services.boomdrive` and names the drive `home`
- **THEN** millpond's configuration renders `declarations` holding the set's plugin's `adapter.toml` alone, a file that declares the adapter `headwater`, on nix-darwin and on NixOS

#### Scenario: A host's own declarations

- **WHEN** a system turns on `services.boomdrive`, names the drive `home` and sets `services.boomdrive.millpond.settings.declarations = [ "/srv/adapters/acme.toml" ]`
- **THEN** millpond's configuration renders `declarations` holding `/srv/adapters/acme.toml` alone, on nix-darwin and on NixOS

### Requirement: The tick runs with the system profile's programs on its PATH

The job `boomdrive-millpond-tick` SHALL run with the system profile's programs, `/run/current-system/sw/bin`, first on its `PATH`, ahead of the service manager's own, so an adapter whose declaration names a bare command, as headwater's names `headwater`, starts the program the host installs (the-service-manager-ticks-millpond).

#### Scenario: The tick's PATH on nix-darwin

- **WHEN** a nix-darwin system turns on `services.boomdrive` and names the drive `home`
- **THEN** the launchd user agent `boomdrive-millpond-tick` sets `PATH` to `/run/current-system/sw/bin:/usr/bin:/bin:/usr/sbin:/sbin`

#### Scenario: The tick's PATH on NixOS

- **WHEN** a NixOS system turns on `services.boomdrive` for `alice` and names the drive `home`
- **THEN** the systemd user service `boomdrive-millpond-tick` sets a `PATH` whose first folder is `/run/current-system/sw/bin`
