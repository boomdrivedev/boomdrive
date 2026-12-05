# service-modules Specification

## Purpose
The flake's nix-darwin and NixOS modules for the runner's service: their options, which are the runner's file under its own names, the file they render and link, the launchd agent and systemd user unit they keep and restart, the tools they put on `PATH`, and what they leave to the host, its credentials and enrollment among them (core.46; record 0020).

## Requirements

### Requirement: No credential reaches the store

Evaluation SHALL fail, naming the key's path, where a key of `settings` at any depth is named `token`, `key`, `secret` or `password`, or ends in `_token`, `_key`, `_secret` or `_password`. No option of the modules SHALL hold a token, a key or an enrollment.

#### Scenario: A token in the hosted table

- **WHEN** `settings.control_plane.hosted.token` is set
- **THEN** evaluation fails, naming `control_plane.hosted.token` and saying a partition's key is made on the host by `boomdrive enroll`

### Requirement: On nix-darwin the runner is a launchd agent of the primary user's login

With `services.boomdrive.enable`, the nix-darwin module SHALL declare `launchd.user.agents.boomdrive`, loaded in `system.primaryUser`'s login. It SHALL run `boomdrive run --config <the file>`, start at load, be kept alive at most once in 30 seconds, run as interactive, leave its process group when stopped, be given `HOME` and `PATH` alone by the module, beside any variable the host gives the job, and log to `logFile`. Evaluation SHALL fail where the primary user has no home.

#### Scenario: The agent

- **WHEN** the module is enabled for the primary user `alice`, whose home is `/Users/alice`
- **THEN** the agent runs `boomdrive run --config` with the file, `RunAtLoad`, `KeepAlive`, `ThrottleInterval` 30, `ProcessType` `Interactive` and `AbandonProcessGroup`, with `HOME` `/Users/alice`, and logs to `/Users/alice/Library/Logs/boomdrive.log`

#### Scenario: No home for the primary user

- **WHEN** the module is enabled and `users.users.alice.home` is not set
- **THEN** evaluation fails, naming the primary user and the option

### Requirement: On NixOS the runner is a systemd user unit of its user

With `services.boomdrive.enable`, the NixOS module SHALL declare `systemd.user.services.boomdrive` for `services.boomdrive.user` alone, wanted by `default.target`. It SHALL run `<package>/bin/boomdrive run --config <the file>`, restart always after 30 seconds with no limit on starts, and stop only its main process. The user SHALL linger, so the unit runs from boot. Where `settings` names a hosted control plane, evaluation SHALL fail on a systemd older than 256.

#### Scenario: The unit

- **WHEN** the module is enabled for the user `alice`
- **THEN** the unit runs the package's `boomdrive run --config` with the file, with `ConditionUser=alice`, `Restart=always`, `RestartSec=30s`, `StartLimitIntervalSec=0` and `KillMode=process`, and `alice` lingers

#### Scenario: A hosted control plane on an old systemd

- **WHEN** `settings` names a hosted control plane and the system's systemd is 255
- **THEN** evaluation fails, saying `systemd-creds` of systemd 256 or later keeps a partition's key

### Requirement: A changed file or package restarts the runner, and nothing else does

On nix-darwin, the agent's program SHALL name the package and the file, so nix-darwin, which reloads an agent whose plist changed, reloads it when either changes and leaves it running when neither does. On NixOS, the module's user activation SHALL, for the service's user alone, start the unit where it is not running, restart it where the running runner's command line is not the unit's, and do nothing else.

#### Scenario: A new file on nix-darwin

- **WHEN** two configurations differ only in `settings.fetch_interval`
- **THEN** their agents' programs differ, in the file alone, and their plists differ

#### Scenario: A new package on nix-darwin

- **WHEN** two configurations differ only in `package`
- **THEN** their agents' programs differ, in the package alone, and their plists differ

#### Scenario: Nothing else changed on nix-darwin

- **WHEN** two configurations differ only in `services.flume.package`
- **THEN** their agents' plists are the same, byte for byte

#### Scenario: Not running on NixOS

- **WHEN** the activation runs for `alice` and the unit is not running
- **THEN** it starts the unit

#### Scenario: Nothing changed on NixOS

- **WHEN** the activation runs for `alice` and the running runner's command line is the unit's
- **THEN** it neither starts nor restarts the unit

#### Scenario: A new file on NixOS

- **WHEN** the activation runs for `alice` and the running runner's command line names another file
- **THEN** it restarts the unit

#### Scenario: Another user's activation

- **WHEN** the activation runs for `bob`
- **THEN** it starts, restarts and links nothing

### Requirement: The file is at the runner's own path for commands run by hand

Each module's activation SHALL link the service's user's `~/.config/boomdrive/config.toml` to the module's file, so `boomdrive enroll` and `boomdrive run --once` run by hand read what the service reads. A link there SHALL be replaced, and a file or folder there that is no link SHALL be moved aside once, to `config.toml.before-nix`, and named in its output. It SHALL leave the runner's local layer, `config.local.toml` beside it, as it is (record 0009 as amended 2026-11-06; core.18).

#### Scenario: An empty home

- **WHEN** the activation runs for a home with no `.config/boomdrive`
- **THEN** `~/.config/boomdrive/config.toml` is a link to the module's file

#### Scenario: A person's own file

- **WHEN** the activation finds a file at `~/.config/boomdrive/config.toml` that is no link
- **THEN** it moves it to `config.toml.before-nix`, links the module's file, and names both paths

#### Scenario: A file moved aside before

- **WHEN** the activation finds a file at `~/.config/boomdrive/config.toml` that is no link, and one at `config.toml.before-nix`
- **THEN** it changes neither, names both paths, and fails the link alone

#### Scenario: Already linked

- **WHEN** the activation finds the link to the module's file
- **THEN** it changes nothing and says nothing

#### Scenario: A local layer beside it

- **WHEN** the activation runs for a home whose `.config/boomdrive` holds a `config.local.toml`
- **THEN** it links `config.toml` to the module's file, and `config.local.toml` is there as it was, its text unchanged

### Requirement: The runner finds its tools on the profiles' PATH

Each module SHALL put `package` in the system profile, and each tool's own module SHALL put that tool's package there, the set's unless the host gives its own. The service's `PATH` SHALL be the user's profiles, then the system's, then the operating system's folders, so the runner, what it launches and a person's shell run one copy of each tool. git SHALL be left to the host.

#### Scenario: The set's tools

- **WHEN** the module is enabled with no tool's package named
- **THEN** the system profile holds the package, the set's Flume and the set's sluice

#### Scenario: A host's own tools

- **WHEN** the module is enabled with `services.flume.package` and `services.sluice.package` each `null`
- **THEN** the system profile holds the package and no Flume or sluice of the set's

#### Scenario: The user's profile first

- **WHEN** the module is enabled for `alice`
- **THEN** the service's `PATH` names `/etc/profiles/per-user/alice/bin` and `alice`'s `~/.nix-profile/bin` before the system profile's `bin`, and holds no package's own folder

### Requirement: On nix-darwin the agent waits for the Nix store

The nix-darwin module's agent SHALL run its command behind `/bin/wait4path /nix/store`, the shell handing its process to the runner by `exec`, whether it runs the signed copy or the package's own binary, so an agent loaded before the Nix store's volume is mounted waits for it, and a stop's signal reaches the runner.

#### Scenario: The agent waits for the Nix store

- **WHEN** the module is enabled, with no `settings` or with a crew control plane's
- **THEN** the agent's program is `/bin/sh -c` with a line that runs `/bin/wait4path /nix/store`, then `exec`s `boomdrive run --config` with the file, by the signed copy or by the package's `bin/boomdrive`, each by `exec`

### Requirement: The options are the runner's file, its accounts always written

`services.boomdrive.accounts` and `services.boomdrive.settings` SHALL hold the runner's file: `accounts` its `accounts`, and `settings` every other key, each named as the file names it. Each module SHALL render them as TOML at evaluation, a key of `settings` written only where it is set, so the runner's own default holds, and `accounts`, each account's `drives` and each drive's `repositories` always. One `accounts` and `settings` SHALL render one text on either platform.

#### Scenario: Only accounts

- **WHEN** neither `accounts` nor `settings` sets anything
- **THEN** the file's settings are an empty `[accounts]` table alone, after the module's header line

#### Scenario: A host under crew

- **WHEN** `accounts` names the account `own`, naming the state repository `example/state`, whose drive `home` keeps the owner `agentplot`'s `flume` and `sluice`, and `settings` names `repository_root = "~/Code"`, `fetch_interval = "2m"`, `code_workspaces = true` and a crew control plane for the host `host-a` with the partition `home` at `example/state`
- **THEN** the file is `nix/tests/files/crew.toml`, byte for byte, on nix-darwin and on NixOS

#### Scenario: A host under a hosted control plane

- **WHEN** `accounts` names the account `home`, whose drive `garden` keeps the owner `agentplot`'s `flume`, and the account `work` with no drive, and `settings` names a hosted control plane at `https://control.example` with the partitions `home`, serving `agentplot/flume`, and `work`, serving none
- **THEN** the file is `nix/tests/files/hosted.toml`, byte for byte

#### Scenario: The runner reads each file

- **WHEN** the runner reads each file under `nix/tests/files`
- **THEN** it reads it, refusing no key, with the accounts, drives, repositories and control plane its `accounts` and `settings` named

### Requirement: A flat list of before fails evaluation

Evaluation SHALL fail where `settings` names `repositories` at its top, saying each repository is named under its drive and its owner, `services.boomdrive.accounts.<account>.drives.<drive>.repositories.<owner>` (record 0028), and where `settings` names `accounts`, naming `services.boomdrive.accounts`, so each repository is named in one place. A key in an account or a drive of `accounts` that the module does not declare SHALL fail evaluation, so no file holding it is written.

#### Scenario: The flat list in settings

- **WHEN** `settings.repositories = [ "agentplot/flume" ]` is set
- **THEN** evaluation fails, naming `settings.repositories` and `services.boomdrive.accounts.<account>.drives.<drive>.repositories.<owner>`

#### Scenario: A stream in a drive's settings

- **WHEN** `settings.accounts.own.drives.home.stream = "home"` is set
- **THEN** evaluation fails, naming `settings.accounts` and `services.boomdrive.accounts`

#### Scenario: A key a drive does not hold

- **WHEN** `accounts.own.drives.home.pool = "home"` is set
- **THEN** evaluation fails, and no file is rendered

### Requirement: The modules bring each tool's own module

`darwinModules.default` and `nixosModules.default`, each the same value as the platform's `boomdrive`, SHALL import the runner's module and the modules of Flume, sluice, crew, timber and boom, each as its tool's flake gives it at the release tag the lock names. Each option of each tool's `services.<tool>` SHALL be declared in that tool's input; this tree SHALL declare one again only to add to its submodule type a module giving facts the set knows (core.57).

#### Scenario: Each tool's options are its own flake's

- **WHEN** a system imports the platform's `default` module
- **THEN** every option of `services.flume`, `services.sluice`, `services.crew`, `services.timber` and `services.boom` is declared in a file of that tool's input; none is declared again in a file of this tree but `services.crew.settings` and its `drives`, each in `nix/modules/crew-drives.nix`, setting no description, default or example; and every other option of crew's settings, and every option of a drive of crew's, is declared in crew's input alone, on nix-darwin and on NixOS

### Requirement: The flake re-exports each tool's module

The flake SHALL give each of Flume's, sluice's, crew's, timber's and boom's modules, as that tool's flake gives it, as `darwinModules.<tool>` and `nixosModules.<tool>`, beside `boomdrive` and `default`.

#### Scenario: The tools' modules re-exported

- **WHEN** the flake's `darwinModules` and `nixosModules` are listed, and a system imports the platform's `sluice` module alone
- **THEN** each gives `boom`, `boomdrive`, `crew`, `default`, `flume`, `sluice` and `timber`, and the system declares `services.sluice` from sluice's input and no `services.boomdrive`

### Requirement: The Boomdrive module is taken once however often it is imported

The platform's `boomdrive` module SHALL carry the key `github:agentplot/boomdrive#<platform>Modules.boomdrive`, so a system that imports it more than once, as `default` and as `boomdrive`, takes it and the tools' modules it imports once. A system that imports the platform's `default` module and timber's or boom's flake's own module for the platform SHALL take that tool's module once.

#### Scenario: Imported twice

- **WHEN** a system imports the platform's `default` module and its `boomdrive` module
- **THEN** it evaluates, failing no assertion, on nix-darwin and on NixOS

#### Scenario: timber's own module beside the set's

- **WHEN** a system turns on `services.boomdrive`, importing the platform's `default` module and timber's flake's own `darwinModules.timber` or `nixosModules.timber`
- **THEN** it evaluates, failing no assertion, on nix-darwin and on NixOS

#### Scenario: boom's own module beside the set's

- **WHEN** a system turns on `services.boomdrive` and `services.boom`, importing the platform's `default` module and boom's flake's own `darwinModules.boom` or `nixosModules.boom`
- **THEN** it evaluates, failing no assertion, and its system profile holds the set's `boom` once, on nix-darwin and on NixOS

### Requirement: The Boomdrive module turns on Flume's, sluice's and timber's modules and leaves crew's to the host

With `services.boomdrive.enable`, the modules SHALL set `services.flume.enable`, `services.sluice.enable` and `services.timber.enable` true by default, a host's own value winning. They SHALL leave `services.crew.enable` to the host. On NixOS, wherever the host names `services.boomdrive.user`, with the runner or without, they SHALL set `services.flume.user`, `services.sluice.user`, `services.crew.user` and `services.timber.user` to it by default, a host's own value winning.

#### Scenario: A host with the runner alone

- **WHEN** a system turns on `services.boomdrive` and sets no option of Flume's, sluice's, crew's or timber's
- **THEN** `services.flume.enable`, `services.sluice.enable` and `services.timber.enable` are true, `services.crew.enable` is false, and the system fails no assertion, on nix-darwin and on NixOS

#### Scenario: A host that keeps its own Flume file

- **WHEN** a system turns on `services.boomdrive` and sets `services.flume.enable = false`
- **THEN** its activation links no file of Flume's, and its system profile holds no Flume of the set's

#### Scenario: The tools' user on NixOS

- **WHEN** the NixOS module is enabled for `alice`, with crew turned on with its host, its drives and its hosts, and again with `services.sluice.user = "bob"`
- **THEN** Flume's, sluice's, crew's and timber's `user` are `alice` in the first, and sluice's is `bob` in the second

#### Scenario: The tools' user without the runner

- **WHEN** a NixOS system leaves `services.boomdrive` off, sets `services.boomdrive.user = "alice"`, and turns on Flume's and sluice's modules, naming neither's user
- **THEN** Flume's and sluice's `user` are `alice`, and the system fails no assertion

### Requirement: Each tool's package is the set's unless the host gives its own

The modules SHALL set `services.flume.package`, `services.sluice.package`, `services.crew.package` and `services.timber.package` to the set's package of that tool for the host's system by default, whether or not the runner is enabled. A host's own value SHALL win, and SHALL change nothing of the tool's file.

#### Scenario: The set's packages

- **WHEN** a system turns on `services.boomdrive` and crew with its host, its drives and its hosts, naming no tool's package
- **THEN** the system profile holds the set's `boomdrive`, `flume`, `sluice`, `crew` and `timber`, on nix-darwin and on NixOS

#### Scenario: A host's own crew

- **WHEN** `services.crew.package` is a package of the host's own
- **THEN** the system profile holds it and not the set's crew, and crew's activation links the same file it links with the set's

#### Scenario: No sluice of the set's

- **WHEN** `services.sluice.package` is `null`
- **THEN** the system profile holds no sluice of the set's, and sluice's file is still linked

### Requirement: The Boomdrive module writes no file of the other tools'

The modules' own activation SHALL link the runner's file, write Pending You's folder where crew's companions are installed, link `services.boomdrive.herdr.plugins` by herdr's own `plugin link`, run `activate.sh claude` where the runner and Flume are on, write or remove Claude Code's two managed documents on nix-darwin, and do nothing else of a tool's. Each other tool's files, crew's source in Flume's folder and Flume's and sluice's `[telemetry]` among them, SHALL be written by its own module.

#### Scenario: The tools' activation is their own

- **WHEN** a system with `services.boomdrive` and crew turned on is set beside one that imports Flume's, sluice's, crew's and timber's own modules alone, each turned on with the same settings, packages and user, and Flume's with crew's source declared as the modules declare it
- **THEN** on nix-darwin their activations are the same but for the runner's own link, Pending You's folder, herdr's plugins' links, `activate.sh claude` and the managed telemetry and transcripts documents' steps, each run once, and on NixOS their user activations are the same but for the runner's own

#### Scenario: The tools' telemetry is their own

- **WHEN** a system with `services.boomdrive` and crew turned on names the collector `http://localhost:4318`, and is set beside one that imports Flume's, sluice's, crew's and timber's own modules alone, as above, with Flume's and sluice's `settings.telemetry` each `{ send = true; collector = "http://localhost:4318"; }`
- **THEN** on nix-darwin their activations are the same but for what the scenario above leaves aside, and on NixOS their user activations' Flume and sluice snippets are each the same

### Requirement: The modules hold no option that installs a tool its own module installs

The modules SHALL hold no option of their own that installs a tool whose own module installs it: setting `services.boomdrive.tools` SHALL fail evaluation, naming `services.flume.package` and `services.sluice.package`. Their own options SHALL install herdr, Rex, Ghostty, portless, worktrunk, the launcher, Pending You, Plannotator and plannotator-tui. The README's install with nix SHALL name each option that installs a tool of the set, and the shell, and no `services.boomdrive.tools`.

#### Scenario: The tools option is gone

- **WHEN** a system sets `services.boomdrive.tools = [ ]`
- **THEN** evaluation fails, naming `services.flume.package` and `services.sluice.package`

#### Scenario: The README's words

- **WHEN** the README's install with nix is read
- **THEN** it names `services.flume.package`, `services.sluice.package`, `services.crew.package`, `services.boomdrive.herdr.package`, `services.boomdrive.herdr.plugins`, `services.boomdrive.rex.package`, `services.boomdrive.ghostty.package`, `services.boomdrive.portless.package`, `services.boomdrive.worktrunk.package`, `services.boomdrive.launcher.package`, `services.boomdrive.pendingyou.package`, `services.boomdrive.plannotator.package`, `services.boomdrive.plannotator-tui.package` and `nix develop github:boomdrivedev/boomdrive`, and no `services.boomdrive.tools`

### Requirement: A crew table written out wins whole

Where the host writes `settings.control_plane.crew`, the file's `[control_plane.crew]` SHALL be that table, whole, with none of the accounts' drives merged into it.

#### Scenario: A table written out wins

- **WHEN** `settings` names a crew control plane whose table is the host `host-a` with the partition `garden` at `example/garden` alone, `accounts` names the account `own`, naming the state repository `example/state`, whose drive `home` keeps the owner `agentplot`'s `flume` and `sluice`, and crew's module is on with the host `host-a` and crew's own keys for the drive `home`
- **THEN** `settings.control_plane.crew` is the table written, the partition `garden` alone, and the file is that table's rendering, on nix-darwin and on NixOS

### Requirement: No crew table beside another control plane

Where no account names `control_plane = "crew"`, the modules SHALL write no `[control_plane.crew]`, whatever crew's module holds.

#### Scenario: A hosted control plane beside crew

- **WHEN** `accounts` names the account `home`, whose drive `garden` keeps the owner `agentplot`'s `flume`, and the account `work` with no drive, each naming `control_plane = "hosted"`, and `settings` names a hosted control plane at `https://control.example` with the partitions `home` and `work`, and crew's module is on with the host `host-a` and the drive `home` on `host-a`
- **THEN** the file is `nix/tests/files/hosted.toml`, byte for byte, on nix-darwin and on NixOS

#### Scenario: No control plane beside crew

- **WHEN** neither `accounts` nor `settings` sets anything, and crew's module is on with the host `host-a` and the drive `home` on `host-a`
- **THEN** the file is `nix/tests/files/empty.toml`, byte for byte, on nix-darwin and on NixOS

### Requirement: The README writes no crew table beside crew's drives

The README's install with nix SHALL set an account's `control_plane = "crew"` beside `services.crew` and write no `control_plane.crew`. Its words SHALL say the module writes `[control_plane.crew]` from the drives of `services.boomdrive.accounts` that crew's settings set up, whose `machine` is `services.crew.host` or that name none, under an account that names its `state_repository`, and that a table written out wins.

#### Scenario: The README's crew table

- **WHEN** the README's install with nix is read
- **THEN** a nix block in it sets `control_plane = "crew"` in an account, no nix block in it names `control_plane.crew` or `partitions`, and its words name `services.crew.host` and say a table written out wins

### Requirement: Each repository is named once, under its drive and its owner

`services.boomdrive.accounts.<account>.drives.<drive>.repositories.<owner>` SHALL list the names of the owner's repositories the drive keeps. The module SHALL write the drive's `repositories` in the runner's file as their addresses, `<owner>/<name>`, owner by owner in the order of the owners' names, each owner's names in the order given. An owner and a name that make no address of a GitHub repository SHALL fail evaluation, naming the address.

#### Scenario: Owners turned into addresses

- **WHEN** the drive `home` of the account `own` keeps the owner `example`'s `beta` and `alpha`, and the owner `agentplot`'s `flume`
- **THEN** the file's `[accounts.own.drives.home]` holds `repositories = ["agentplot/flume", "example/beta", "example/alpha"]`

#### Scenario: An address of no repository

- **WHEN** the drive `home` of the account `own` keeps the owner `example/inner`'s `alpha`
- **THEN** evaluation fails, naming `example/inner/alpha`

### Requirement: Each drive of this host gives Flume its stream

With `services.boomdrive.enable`, each drive of this host SHALL give Flume's `settings.streams.<stream>`, `<stream>` being its `stream.name`, the drive's name by default: `agents`, its `stream.agents`, from 1, 4 by default; `priority`, its `stream.priority`, unset by default; and each label's `owed`, its `stream.labels.<label>.owed`, `operation` 1 and `planning` 2 by default, each kept where the drive sets another label. It SHALL give no other key of a stream.

#### Scenario: A drive's stream by default

- **WHEN** the drive `home` of the account `own` keeps the owner `agentplot`'s `flume` and sets no key of its stream
- **THEN** Flume's `settings.streams.home` gives `agents` 4, `labels.operation.owed` 1 and `labels.planning.owed` 2, and no `priority`, on nix-darwin and on NixOS

#### Scenario: A drive that writes only what it changes

- **WHEN** the drive `home` sets `stream.priority = 11`, `stream.labels.planning.owed = 1` and `stream.labels.review.owed = 1`
- **THEN** Flume's `settings.streams.home` gives `agents` 4, `priority` 11, and the labels owed `operation` 1, `planning` 1 and `review` 1

#### Scenario: A stream named other than its drive

- **WHEN** the drive `home` keeps the owner `agentplot`'s `flume` and sets `stream.name = "garden"`
- **THEN** Flume's `settings.streams` names `garden` and no `home`, and Flume's `settings.repos."agentplot/flume".stream` is `garden`

#### Scenario: A stream of no agents

- **WHEN** the drive `home` sets `stream.agents = 0`
- **THEN** evaluation fails at the drive's `stream.agents`, on nix-darwin and on NixOS

### Requirement: A drive's stream is Flume's alone, and only with the runner

The module SHALL give Flume nothing of a drive where `services.boomdrive.enable` is false, and a drive's stream SHALL change nothing of the runner's file.

#### Scenario: With the runner off

- **WHEN** `accounts` names the drive `home` keeping the owner `agentplot`'s `flume`, and `services.boomdrive.enable` is false
- **THEN** Flume's `settings` holds no stream and no repository's table

#### Scenario: A drive's stream changes nothing of the runner's

- **WHEN** two configurations differ only in the drive `home`'s `stream.agents`
- **THEN** their runner's files are the same text, and on nix-darwin their agents' plists are the same, byte for byte

### Requirement: Each repository is given its drive's stream in Flume's settings

With `services.boomdrive.enable`, for each drive of this host, the module SHALL give Flume's `settings.repos."<owner>/<name>".stream` the drive's stream, for each address the drive keeps. It SHALL name each repository by its address and never by a folder, and SHALL give no other key of a repository's table.

#### Scenario: Each address given its drive's stream

- **WHEN** the account `own`'s drive `home` keeps the owner `agentplot`'s `flume` and `sluice`, and the account `work`'s drive `garden` keeps the owner `example`'s `alpha`
- **THEN** Flume's `settings.repos` names exactly `agentplot/flume` and `agentplot/sluice`, each with the stream `home`, and `example/alpha`, with the stream `garden`, on nix-darwin and on NixOS

### Requirement: A drive of another machine gives Flume nothing

A drive's `machine` SHALL name the host its work runs on, as crew's drives name a host. A drive whose `machine` is unset or is `services.crew.host` is a drive of this host. A drive whose `machine` names another host SHALL give Flume no stream and no repository's table, and its repositories SHALL still be written in the runner's file.

#### Scenario: A drive of another machine

- **WHEN** `services.crew.host` is `host-a`, and the drive `garden` of the account `work` sets `machine = "host-b"` and keeps the owner `example`'s `alpha`
- **THEN** Flume's `settings` names no stream `garden` and no `example/alpha`, and the runner's file's `[accounts.work.drives.garden]` holds `repositories = ["example/alpha"]`

#### Scenario: A drive of this machine

- **WHEN** `services.crew.host` is `host-a`, and the drive `garden` sets `machine = "host-a"` and keeps the owner `example`'s `alpha`
- **THEN** Flume's `settings.streams` names `garden`, and `settings.repos."example/alpha".stream` is `garden`

### Requirement: A drive that names a machine needs crew's host

Evaluation SHALL fail where a drive names a `machine` and `services.crew.host` is not set, naming `services.crew.host` and the drive.

#### Scenario: No host to compare with

- **WHEN** the drive `garden` of the account `work` sets `machine = "host-b"`, and `services.crew.host` is not set
- **THEN** evaluation fails, naming `services.crew.host` and `accounts.work.drives.garden.machine`

### Requirement: A host's own Flume settings win over the module's

The module SHALL give each stream's keys and each repository's `stream` to Flume's options at their default priority, so a value a host sets in `services.flume.settings` wins, and a key of a stream the module does not give, set there, is kept beside the module's.

#### Scenario: A host's own room and rule

- **WHEN** the drive `home` keeps the owner `agentplot`'s `flume` and sets no key of its stream, and the host sets `services.flume.settings.streams.home.agents = 6`, `services.flume.settings.streams.home.labels.operation.reserved = 1` and `services.flume.settings.repos."agentplot/flume".stream = "other"`
- **THEN** Flume's `settings.streams.home` gives `agents` 6, the labels owed `operation` 1 and `planning` 2, and `labels.operation.reserved` 1, `settings.repos."agentplot/flume".stream` is `other`, and the system fails no assertion

### Requirement: A drive, a repository and a stream are each given once

Evaluation SHALL fail where one drive's name is given under two accounts, where one address is kept by two drives or twice by one, or where one stream is given by two drives, each failure naming what is given twice.

#### Scenario: A drive's name under two accounts

- **WHEN** the accounts `own` and `work` each name the drive `home`
- **THEN** evaluation fails, naming `home`, `own` and `work`

#### Scenario: A repository in two drives

- **WHEN** the drives `home` and `garden` each keep the owner `agentplot`'s `flume`
- **THEN** evaluation fails, naming `agentplot/flume`, `home` and `garden`

#### Scenario: One stream for two drives

- **WHEN** the drive `garden` sets `stream.name = "home"` beside the drive `home`
- **THEN** evaluation fails, naming the stream `home` and the drives `home` and `garden`

### Requirement: The README names each drive's repositories by owner

The README's install with nix SHALL name `services.boomdrive.accounts`, each drive's repositories by owner and its stream's keys, and Flume's own `services.flume.settings.streams` for any other key of a stream, and SHALL name no `settings.accounts`.

#### Scenario: The README's accounts

- **WHEN** the README's install with nix is read
- **THEN** it names `services.boomdrive.accounts` and `services.flume.settings.streams`, and no `settings.accounts`

### Requirement: The modules install herdr, Ghostty and the launcher, each replaceable or dropped

`services.boomdrive.herdr.enable`, `services.boomdrive.ghostty.enable` and `services.boomdrive.launcher.enable` SHALL each be `services.boomdrive.enable` by default, a host's own value winning. Where one is on, with the runner or without, the modules SHALL put its `package` in the system profile: the set's for the host's system by default, a host's own installed as given, and none for `null`. Where it is off, they SHALL install none of it.

#### Scenario: The way in with the runner

- **WHEN** a system turns on `services.boomdrive`, names none of the three and has no drive
- **THEN** the system profile holds the set's `herdr`, `ghostty` and `boomdrive-launcher`, on nix-darwin and on NixOS

#### Scenario: A host's own herdr

- **WHEN** `services.boomdrive.herdr.package` is a package of the host's own
- **THEN** the system profile holds it and not the set's herdr, and the activation links the plugins with it, on nix-darwin and on NixOS

#### Scenario: No Ghostty of the set's

- **WHEN** `services.boomdrive.ghostty.package` is `null`
- **THEN** the system profile holds no Ghostty of the set's, and `services.flume.settings.host.terminal_app` is still `ghostty`, on nix-darwin and on NixOS

#### Scenario: A host's own launcher

- **WHEN** `services.boomdrive.launcher.package` is a package of the host's own, and the host has the drives `garden` and `home`
- **THEN** the system profile holds that package as given, on nix-darwin and on NixOS

#### Scenario: Not without the runner

- **WHEN** a system imports the platform's module, leaves `services.boomdrive` off and turns on none of the three
- **THEN** its system profile holds none of the set's `herdr`, `ghostty` and `boomdrive-launcher`, on nix-darwin and on NixOS

#### Scenario: The way in without the runner

- **WHEN** a system leaves `services.boomdrive` off and turns on `services.boomdrive.herdr.enable`, `services.boomdrive.ghostty.enable` and `services.boomdrive.launcher.enable`
- **THEN** its system profile holds the set's `herdr`, `ghostty` and `boomdrive-launcher`, on nix-darwin and on NixOS

#### Scenario: Ghostty turned off with the runner

- **WHEN** a system turns on `services.boomdrive` and sets `services.boomdrive.ghostty.enable = false`
- **THEN** its system profile holds no Ghostty of the set's and holds the set's `herdr` and `boomdrive-launcher`, on nix-darwin and on NixOS

### Requirement: The modules link the set's herdr plugins with herdr's own command

Wherever `services.boomdrive.herdr.enable` is on, with the runner or without, each activation SHALL run, as the set's user, the installed herdr's own `herdr plugin link <plugin>` for each package of `services.boomdrive.herdr.plugins`, in order, with no `HERDR_*` variable of the caller's. The modules SHALL write no file of herdr's. With herdr off, no herdr package or no plugin, none SHALL be linked.

#### Scenario: The plugins linked on nix-darwin

- **WHEN** a nix-darwin system whose primary user is `alice` turns on `services.boomdrive`
- **THEN** its activation runs, as `alice`, the step that links the set's `flume-herdr-plugin`, `sluice-herdr-plugin` and `timber-herdr-plugin` with the set's herdr

#### Scenario: The plugins linked on NixOS

- **WHEN** a NixOS system turns on `services.boomdrive` for `alice`
- **THEN** `alice`'s user activation runs the step that links the set's `flume-herdr-plugin`, `sluice-herdr-plugin` and `timber-herdr-plugin` with the set's herdr, and another user's runs none

#### Scenario: The companions' plugins with crew

- **WHEN** a system turns on `services.boomdrive` and `services.crew` and names no plugin
- **THEN** its activation links the set's `flume-herdr-plugin`, `sluice-herdr-plugin`, `timber-herdr-plugin`, `pendingyou-herdr-plugin` and `plannotator-herdr-plugin`, in that order, on nix-darwin and on NixOS

#### Scenario: Each plugin linked

- **WHEN** the activation's plugin step runs with herdr and two plugins, in a shell whose `HERDR_SOCKET_PATH` and `HERDR_ENV` are set
- **THEN** herdr is run as `herdr plugin link <plugin>` for each plugin, in order, with neither variable set, and the step exits 0

#### Scenario: No herdr of the set's

- **WHEN** `services.boomdrive.herdr.package` is `null`, or `services.boomdrive.herdr.plugins` is `[ ]`
- **THEN** the activation links no plugin, on nix-darwin and on NixOS

#### Scenario: herdr turned off

- **WHEN** a system turns on `services.boomdrive` and sets `services.boomdrive.herdr.enable = false`
- **THEN** its activation links no plugin, and its system profile holds no herdr of the set's, on nix-darwin and on NixOS

### Requirement: A plugin herdr refuses to link stops nothing else

A link herdr refuses SHALL be said in one line naming the plugin and herdr's words, and SHALL stop no other plugin's link and nothing else of the activation.

#### Scenario: A link herdr refuses

- **WHEN** herdr refuses the first plugin's link, saying `manifest not found`
- **THEN** one line names that plugin and `manifest not found`, the second plugin is still linked, and the step exits 0

### Requirement: The modules name herdr and Ghostty Flume's terminal and window

Where `services.boomdrive.herdr.enable` is on, the modules SHALL set `services.flume.settings.host.multiplexer` to `herdr` by default, and where `services.boomdrive.ghostty.enable` is on, `services.flume.settings.host.terminal_app` to `ghostty` by default, a host's own value winning each time, with the runner or without, and whether or not the host keeps the set's herdr and Ghostty. Where the host's `services.flume.settings.host` gives `terminal`, they SHALL set no `multiplexer`.

#### Scenario: Flume's terminal and window

- **WHEN** a system turns on `services.boomdrive` and names no key of Flume's `host`
- **THEN** `services.flume.settings.host` gives `multiplexer` `herdr` and `terminal_app` `ghostty`, on nix-darwin and on NixOS

#### Scenario: A host's own window

- **WHEN** a system turns on `services.boomdrive` and sets `services.flume.settings.host.terminal_app = "terminal"`
- **THEN** `services.flume.settings.host` gives `terminal_app` `terminal` and `multiplexer` `herdr`

#### Scenario: The word of before

- **WHEN** a system turns on `services.boomdrive` and sets `services.flume.settings.host.terminal = "herdr"`
- **THEN** `services.flume.settings.host` gives `terminal` `herdr` and no `multiplexer`

#### Scenario: Flume's terminal without the runner

- **WHEN** a system leaves `services.boomdrive` off and turns on Flume's module and `services.boomdrive.herdr.enable`, and not Ghostty's
- **THEN** `services.flume.settings.host` gives `multiplexer` `herdr` and leaves `terminal_app` unset, on nix-darwin and on NixOS

### Requirement: The modules install portless, replaceable or dropped

`services.boomdrive.portless.enable` SHALL be `services.boomdrive.enable` by default, a host's own value winning. Where it is on, with the runner or without, the modules SHALL put `services.boomdrive.portless.package` in the system profile: the set's portless for the host's system by default, a host's own replacing it, and none for `null`. Where it is off, the modules SHALL install no portless.

#### Scenario: portless with the runner

- **WHEN** a system turns on `services.boomdrive` and names no portless
- **THEN** the system profile holds the set's `portless`, on nix-darwin and on NixOS

#### Scenario: A host's own portless

- **WHEN** `services.boomdrive.portless.package` is a package of the host's own
- **THEN** the system profile holds it and not the set's portless, on nix-darwin and on NixOS

#### Scenario: No portless of the set's

- **WHEN** `services.boomdrive.portless.package` is `null`
- **THEN** the system evaluates, and its profile holds no portless of the set's, on nix-darwin and on NixOS

#### Scenario: No portless without the runner

- **WHEN** a system imports the platform's module, leaves `services.boomdrive` off and does not turn portless on
- **THEN** its system profile holds no portless of the set's, on nix-darwin and on NixOS

#### Scenario: portless without the runner

- **WHEN** a system leaves `services.boomdrive` off and turns on `services.boomdrive.portless.enable`
- **THEN** its system profile holds the set's `portless`, on nix-darwin and on NixOS

### Requirement: portless's proxy and its trust are the person's

The modules SHALL start no proxy of portless's. No launchd daemon or agent, systemd unit or activation step of theirs SHALL run portless. They SHALL write no file of portless's and trust no certificate authority. The README's install with nix SHALL say that portless's proxy is started by its first `portless run` at a terminal or by `portless service install`, and that `portless trust` is the person's.

#### Scenario: No proxy of the modules'

- **WHEN** a system turns on `services.boomdrive` and names no portless
- **THEN** no launchd daemon or agent, no systemd unit and no activation step of the system names the set's portless, on nix-darwin and on NixOS

#### Scenario: The README's proxy

- **WHEN** the README's install with nix is read
- **THEN** it names `portless service install` and `portless trust`

### Requirement: The modules install worktrunk, replaceable or dropped

`services.boomdrive.worktrunk.enable` SHALL be `services.boomdrive.enable` by default, a host's own value winning. Where it is on, with the runner or without, the modules SHALL put `services.boomdrive.worktrunk.package` in the system profile: the set's `worktrunk` for the host's system by default, a host's own replacing it, and none for `null`. Where it is off, the modules SHALL install no worktrunk. The modules SHALL write no file of worktrunk's.

#### Scenario: worktrunk with the runner

- **WHEN** a system turns on `services.boomdrive` and names no worktrunk
- **THEN** the system profile holds the set's `worktrunk`, on nix-darwin and on NixOS

#### Scenario: A host's own worktrunk

- **WHEN** `services.boomdrive.worktrunk.package` is a package of the host's own
- **THEN** the system profile holds it and not the set's worktrunk, on nix-darwin and on NixOS

#### Scenario: No worktrunk of the set's

- **WHEN** `services.boomdrive.worktrunk.package` is `null`
- **THEN** the system evaluates and its profile holds no worktrunk of the set's, on nix-darwin and on NixOS

#### Scenario: No worktrunk without the runner

- **WHEN** a system imports the platform's module, leaves `services.boomdrive` off and does not turn worktrunk on
- **THEN** its system profile holds no worktrunk of the set's, on nix-darwin and on NixOS

#### Scenario: worktrunk without the runner

- **WHEN** a system leaves `services.boomdrive` off and turns on `services.boomdrive.worktrunk.enable`
- **THEN** its system profile holds the set's `worktrunk`, on nix-darwin and on NixOS

### Requirement: The launcher has an entry for each drive of this host

With `services.boomdrive.enable`, the launcher the modules make SHALL be the set's `boomdrive-launcher` made, by its override, for one entry for each drive of this host, in the order of the drives' names, each entry's `drive` the drive's name. A drive of this host is one whose `machine` is unset or is `services.crew.host`. A drive of another machine SHALL have no entry. With no drive of this host, or without the runner, it SHALL be the set's own `boomdrive-launcher`.

#### Scenario: Each drive of this host in the launcher

- **WHEN** the account `own` has the drive `home` and the account `work` the drive `garden`, each keeping one repository and naming no machine
- **THEN** the installed launcher is made for `garden` with the session `garden`, then `home` with the session `home`, on nix-darwin and on NixOS

#### Scenario: A drive of another machine has no entry

- **WHEN** `services.crew.host` is `host-a`, the drive `garden` sets `machine = "host-b"`, and the drive `home` names no machine
- **THEN** the installed launcher is made for `home` alone, on nix-darwin and on NixOS

#### Scenario: No drive, the set's launcher

- **WHEN** a system turns on `services.boomdrive` with no account
- **THEN** the installed launcher is the set's `boomdrive-launcher`'s store path, on nix-darwin and on NixOS

#### Scenario: No entries without the runner

- **WHEN** a system leaves `services.boomdrive` off, turns on `services.boomdrive.launcher.enable`, and has the account `own` with the drive `home` keeping one repository and naming no machine
- **THEN** the installed launcher is the set's `boomdrive-launcher`'s store path, on nix-darwin and on NixOS

### Requirement: A drive's entry opens its stream's own session

An entry's `session` SHALL be the drive's stream's own session as Flume names it: `services.flume.settings.streams.<stream>.session` where that is set, and the drive's stream's name otherwise (Flume's statements 107 and 186).

#### Scenario: A stream's own session named

- **WHEN** the drive `home` keeps one repository and `services.flume.settings.streams.home.session` is `house`
- **THEN** the installed launcher's entry `home` has the session `house`, on nix-darwin and on NixOS

### Requirement: The README says the launcher opens each drive

The README's install with nix SHALL say that the launcher the modules install is a menu-bar app on macOS and a desktop entry on Linux, holding an entry for each drive of the host and `Default stream`.

#### Scenario: The README's launcher

- **WHEN** the README's install with nix is read
- **THEN** it names `menu bar`, `each drive` and `Default stream`

### Requirement: The modules name the runner's data folder by the runner's own rule

Each module SHALL declare `services.boomdrive.dataDir`, whether or not the runner is enabled, as the runner's data folder by the runner's own rule. That is `$XDG_DATA_HOME/boomdrive` where the runner's job gives an absolute `XDG_DATA_HOME`, else `~/.local/share/boomdrive` under the runner's user's home: the primary user's on nix-darwin, `services.boomdrive.user`'s on NixOS. It SHALL never name the folder of before the rename (record 0035).

#### Scenario: The data folder on nix-darwin

- **WHEN** the module is enabled for the primary user `alice`, whose home is `/Users/alice`, and the job is given no `XDG_DATA_HOME`
- **THEN** `services.boomdrive.dataDir` is `/Users/alice/.local/share/boomdrive`

#### Scenario: The data folder on NixOS

- **WHEN** the module is enabled for the user `alice`, whose home is `/home/alice`, and the job is given no `XDG_DATA_HOME`
- **THEN** `services.boomdrive.dataDir` is `/home/alice/.local/share/boomdrive`

#### Scenario: The data folder of another user on NixOS

- **WHEN** the module is enabled for the user `bob`, whose home is `/home/bob`
- **THEN** `services.boomdrive.dataDir` is `/home/bob/.local/share/boomdrive`

#### Scenario: The data folder with the runner not enabled

- **WHEN** the nix-darwin module is imported for the primary user `alice` and `services.boomdrive.enable` is not set
- **THEN** `services.boomdrive.dataDir` is `/Users/alice/.local/share/boomdrive`

#### Scenario: The runner's own rule

- **WHEN** the module's rule and the runner's `data_dir` are given one `HOME` and one `XDG_DATA_HOME`, the latter unset, absolute, absolute ending in `/`, empty or relative
- **THEN** each gives the same folder

### Requirement: The data folder follows the job's own XDG_DATA_HOME

The `XDG_DATA_HOME` the data folder follows SHALL be the one the job's declaration gives: the agent's `EnvironmentVariables` on nix-darwin and the unit's `environment` on NixOS. An empty or relative one SHALL be taken as unset, as the runner takes it.

#### Scenario: A job given its own XDG_DATA_HOME

- **WHEN** the host gives the runner's job `XDG_DATA_HOME` `/srv/data`, on nix-darwin in `launchd.user.agents.boomdrive.serviceConfig.EnvironmentVariables` and on NixOS in `systemd.user.services.boomdrive.environment`
- **THEN** `services.boomdrive.dataDir` is `/srv/data/boomdrive` on either platform, and the nix-darwin agent's `HOME` and `PATH` are the module's

#### Scenario: An XDG_DATA_HOME the runner takes as unset

- **WHEN** the host gives the runner's job `XDG_DATA_HOME` `data`, or an empty one
- **THEN** `services.boomdrive.dataDir` is `~/.local/share/boomdrive` under the user's home, on either platform

### Requirement: No host sets the runner's data folder

`services.boomdrive.dataDir` SHALL be read-only, so evaluation of it fails where a host sets it, at any priority.

#### Scenario: A host that sets the data folder

- **WHEN** a host sets `services.boomdrive.dataDir = "/srv/boomdrive"`
- **THEN** evaluation of the option fails, on either platform, as nixpkgs fails a read-only option set beside its value

### Requirement: The README names the runner's data folder

The README's **Installing with nix** SHALL name `services.boomdrive.dataDir` and what it holds. It SHALL say the option is read-only and is read wherever a host names the folder, a clone's folder in it being read from `services.boomdrive.cloneDirs`. It SHALL say a host gives the job its own `XDG_DATA_HOME`, since one the job takes from elsewhere is not seen.

#### Scenario: The README's data folder

- **WHEN** the README's **Installing with nix** is read
- **THEN** it names `services.boomdrive.dataDir` and says it is read-only

### Requirement: The modules state each kept repository's clone folder by the runner's own rule

Each module SHALL declare `services.boomdrive.cloneDirs`, whether or not the runner is enabled. It SHALL hold one entry for each address of every drive of every account in `services.boomdrive.accounts`, a drive of another machine's among them, and no other. Each entry SHALL be keyed by its address as written, `<owner>/<name>`, and its value SHALL be the runner's clone folder of it by the runner's own rule, `<services.boomdrive.dataDir>/repositories/<owner>/<name>`.

#### Scenario: Each kept repository's clone folder on nix-darwin

- **WHEN** the module is enabled for the primary user `alice`, whose home is `/Users/alice`, and the account `own`'s drive `home` keeps the owner `agentplot`'s `flume` and `sluice`
- **THEN** `services.boomdrive.cloneDirs` is `agentplot/flume` at `/Users/alice/.local/share/boomdrive/repositories/agentplot/flume` and `agentplot/sluice` at `/Users/alice/.local/share/boomdrive/repositories/agentplot/sluice`, and nothing else

#### Scenario: Each kept repository's clone folder on NixOS

- **WHEN** the module is enabled for the user `alice`, whose home is `/home/alice`, and the account `own`'s drive `home` keeps the owner `agentplot`'s `flume` and `sluice`
- **THEN** `services.boomdrive.cloneDirs` is `agentplot/flume` at `/home/alice/.local/share/boomdrive/repositories/agentplot/flume` and `agentplot/sluice` at `/home/alice/.local/share/boomdrive/repositories/agentplot/sluice`, and nothing else

#### Scenario: The clone folder of another machine's drive

- **WHEN** crew's host is `host-a`, and the account `work`'s drive `garden`, on the machine `host-b`, keeps the owner `example`'s `alpha`
- **THEN** `services.boomdrive.cloneDirs` gives `example/alpha` its folder under `services.boomdrive.dataDir`, on either platform

#### Scenario: The clone folders follow the data folder

- **WHEN** the host gives the runner's job `XDG_DATA_HOME` `/srv/data`, and the drive `home` keeps `agentplot/flume`
- **THEN** `services.boomdrive.cloneDirs` gives `agentplot/flume` at `/srv/data/boomdrive/repositories/agentplot/flume`, on either platform

#### Scenario: No repository kept

- **WHEN** `services.boomdrive.accounts` names no repository
- **THEN** `services.boomdrive.cloneDirs` is empty, on either platform

#### Scenario: The clone folders with the runner not enabled

- **WHEN** the nix-darwin module is imported for the primary user `alice`, the drive `home` keeps `agentplot/flume`, and `services.boomdrive.enable` is not set
- **THEN** `services.boomdrive.cloneDirs` gives `agentplot/flume` at `/Users/alice/.local/share/boomdrive/repositories/agentplot/flume`

#### Scenario: The runner's own clone rule

- **WHEN** the module's rule and the runner's `clone::container` are given one data folder and one address, its owner and name each as written
- **THEN** each gives the same folder

### Requirement: No host sets a clone's folder

`services.boomdrive.cloneDirs` SHALL be read-only, so evaluation of it fails where a host sets it, or an entry of it, at any priority.

#### Scenario: A host that sets a clone's folder

- **WHEN** a host sets `services.boomdrive.cloneDirs."agentplot/flume" = "/srv/flume"`
- **THEN** evaluation of the option fails, on either platform, as nixpkgs fails a read-only option set beside its value

### Requirement: The README names each kept repository's clone folder

The README's **Installing with nix** SHALL name `services.boomdrive.cloneDirs`, what it holds and how each entry is keyed. It SHALL say the option is read-only and is read wherever a host names a clone's folder, and that it holds only the repositories `services.boomdrive.accounts` names.

#### Scenario: The README's clone folders

- **WHEN** the README's **Installing with nix** is read
- **THEN** it names `services.boomdrive.cloneDirs`

### Requirement: With the runner and crew's module on, the modules give crew each kept repository's folders

With `services.boomdrive.enable` and `services.crew.enable`, each module SHALL give `services.crew.settings.repositories` one entry for each address of `services.boomdrive.cloneDirs`, and no other. Each entry's `dir` SHALL be that address's folder in `services.boomdrive.cloneDirs`, and its `checkout` SHALL be the runner's view of the address.

#### Scenario: crew's kept repositories on nix-darwin

- **WHEN** the module is enabled for the primary user `alice`, whose home is `/Users/alice`, crew's module is on with its host and partitions, and the account `own`'s drive `home` keeps the owner `agentplot`'s `flume` and `sluice`
- **THEN** `services.crew.settings.repositories` gives `agentplot/flume` the `dir` `/Users/alice/.local/share/boomdrive/repositories/agentplot/flume` and the `checkout` `/Users/alice/Code/agentplot/flume`, gives `agentplot/sluice` the same under its own name, and gives nothing else

#### Scenario: crew's kept repositories on NixOS

- **WHEN** the module is enabled for the user `alice`, whose home is `/home/alice`, crew's module is on with its host and partitions, and the account `own`'s drive `home` keeps the owner `agentplot`'s `flume` and `sluice`
- **THEN** `services.crew.settings.repositories` gives `agentplot/flume` the `dir` `/home/alice/.local/share/boomdrive/repositories/agentplot/flume` and the `checkout` `/home/alice/Code/agentplot/flume`, gives `agentplot/sluice` the same under its own name, and gives nothing else

#### Scenario: crew's kept repository of another machine's drive

- **WHEN** crew's module is on with the host `host-a`, and the account `work`'s drive `garden`, on the machine `host-b`, keeps the owner `example`'s `alpha`
- **THEN** `services.crew.settings.repositories` gives `example/alpha` the `dir` `services.boomdrive.cloneDirs` gives it and the `checkout` `Code/example/alpha` under the user's home, on either platform

#### Scenario: crew's checkouts under the host's repository root

- **WHEN** crew's module is on, the drive `home` keeps `agentplot/flume`, and `services.boomdrive.settings.repository_root` is `~/src`, and again `/srv/code`
- **THEN** `services.crew.settings.repositories` gives `agentplot/flume` the `checkout` `src/agentplot/flume` under the user's home in the first, and `/srv/code/agentplot/flume` in the second, on either platform

### Requirement: crew's checkout is the runner's view by the runner's own rule

The view the modules give crew SHALL be the runner's by the runner's own rule, `<repository_root>/<owner>/<name>`. Its root SHALL be `services.boomdrive.settings.repository_root`, or `~/Code` where that is unset, and `~/` SHALL be the home of the runner's user.

#### Scenario: The runner's own view rule

- **WHEN** the module's view rule and the runner's `config::view_path` are given one home, one address and one `repository_root`, the root unset, beginning with `~/`, `~/` alone, absolute, or absolute ending in `/`
- **THEN** each gives the same folder, as text

#### Scenario: A repository root the runner refuses

- **WHEN** the module's view rule and the runner's reading of its file are given a `repository_root` that is neither absolute nor begins with `~/`, such as `src` or `$HOME/Code`
- **THEN** the rule's evaluation fails and the runner refuses the file

### Requirement: Without the runner, crew's module or a kept repository, the modules give crew's kept repositories nothing

The modules SHALL give `services.crew.settings.repositories` nothing where `services.boomdrive.enable` or `services.crew.enable` is not set, or where `services.boomdrive.cloneDirs` names no address, so the host's own value stands, and crew's file names none where the host names none.

#### Scenario: crew's module off

- **WHEN** the module is enabled, the drive `home` keeps `agentplot/flume` and `agentplot/sluice`, and crew's module is not turned on
- **THEN** `services.crew.settings.repositories` is `null`, on either platform

#### Scenario: The runner not enabled

- **WHEN** the platform's module is imported with crew's module on and the drive `home`, and `services.boomdrive.enable` is not set
- **THEN** `services.crew.settings.repositories` is `null`, on either platform

#### Scenario: No repository kept beside crew

- **WHEN** the module is enabled, crew's module is on, and `services.boomdrive.accounts` names no repository
- **THEN** `services.crew.settings.repositories` is `null`, on either platform

### Requirement: No host writes a kept repository's folders

The modules SHALL give each entry of crew's kept repositories at their own priority, so evaluation of `services.crew.settings.repositories` fails where a host gives an address of `services.boomdrive.cloneDirs` another `dir` or another `checkout`. A host's own entry for an address `services.boomdrive.cloneDirs` does not name SHALL stand beside the modules' entries.

#### Scenario: A host that gives a kept repository another folder

- **WHEN** crew's module is on, the drive `home` keeps `agentplot/flume`, and a host gives `services.crew.settings.repositories."agentplot/flume".dir = "/srv/flume"`, and again `.checkout = "/srv/flume"`
- **THEN** evaluation of `services.crew.settings.repositories` fails in each, on either platform

#### Scenario: A host's own kept repository

- **WHEN** crew's module is on, the drive `home` keeps `agentplot/flume` and `agentplot/sluice`, and a host gives `services.crew.settings.repositories."example/own"` the `dir` `/srv/own` and the `checkout` `/srv/own/main`
- **THEN** `services.crew.settings.repositories` gives `example/own` as the host gave it, beside `agentplot/flume` and `agentplot/sluice` as the module gives them, on either platform

### Requirement: The README names crew's kept repositories

The README's **Installing with nix** SHALL say that, with the runner and crew's module on, the module gives `services.crew.settings.repositories` each address of `services.boomdrive.cloneDirs`, its `dir` the clone's folder and its `checkout` the runner's view. It SHALL say a host writes none, an entry it gives another folder failing evaluation, and that a repository of the host's own that the runner does not keep stays the host's to name.

#### Scenario: The README's kept repositories

- **WHEN** the README's **Installing with nix** is read
- **THEN** it names `services.crew.settings.repositories`

### Requirement: With crew on, the modules declare crew's source to Flume

Where `services.crew.enable` is true, whether or not `services.boomdrive.enable` is, the modules SHALL give Flume's module the source `crew`, `services.flume.sources.crew`, with `kinds_dir` set to `~/.local/share/flume/kinds/crew` and `roles` set to `~/.local/state/crew/flume/roles.toml`, and no other key (record 0034, point 2; crew record 0057, point 1).

#### Scenario: crew's source with crew on

- **WHEN** a system turns on `services.boomdrive` and crew, with its host and drives, and sets no option of `services.flume.sources`
- **THEN** `services.flume.sources.crew` is exactly `kinds_dir = "~/.local/share/flume/kinds/crew"` and `roles = "~/.local/state/crew/flume/roles.toml"`, Flume's activation links a source rendered as `flume-source-crew.toml`, and the system fails no assertion, on nix-darwin and on NixOS

#### Scenario: crew's source without the runner

- **WHEN** a system imports the platform's `default` module, leaves `services.boomdrive.enable` unset, and turns on crew with its host and drives
- **THEN** `services.flume.sources.crew` names the same `kinds_dir` and `roles`, on nix-darwin and on NixOS

### Requirement: With crew off, no source of crew's

Where `services.crew.enable` is false, the modules SHALL give Flume's module no source of crew's.

#### Scenario: No source of crew's with crew off

- **WHEN** a system turns on `services.boomdrive` and leaves crew off
- **THEN** `services.flume.sources` holds no `crew`, and Flume's activation links no `flume-source-crew.toml`, on nix-darwin and on NixOS

### Requirement: crew's source names what the set's crew writes

The `roles` and `kinds_dir` the modules give crew's source SHALL be the roles file and the kinds folder the set's crew writes, each under the home of the user it runs as, written under `~`.

#### Scenario: The paths the set's crew writes

- **WHEN** crew's `plugin/lib/source.py`, at the crew the lock names, is read for its `ROLES_FILE` and `KINDS_DIR`, each `Path.home() / "<path>"`
- **THEN** the source's `roles` is `~/` followed by `ROLES_FILE`'s path, and its `kinds_dir` is `~/` followed by `KINDS_DIR`'s

### Requirement: A host's own value in crew's source wins

The modules SHALL give each key of crew's source at the options' default priority, so a value a host sets in `services.flume.sources.crew` wins over the module's, and the key it does not set keeps the module's.

#### Scenario: A host's own kinds folder for crew

- **WHEN** a system turns on `services.boomdrive` and crew, with its host and drives, and sets `services.flume.sources.crew.kinds_dir = "/srv/kinds/crew"`
- **THEN** the source's `kinds_dir` is `/srv/kinds/crew`, its `roles` is `~/.local/state/crew/flume/roles.toml`, and the system fails no assertion, on nix-darwin and on NixOS

### Requirement: The README names crew's source

The README's **Installing with nix** SHALL say that, with crew's module on, the module declares crew's source to Flume, `services.flume.sources.crew`, naming the roles file crew writes and its kinds folder, and that a host writes no file for it. No nix block in it SHALL set `services.flume.sources`.

#### Scenario: The README's words on crew's source

- **WHEN** the README's **Installing with nix** is read
- **THEN** it says `services.flume.sources.crew`, `~/.local/state/crew/flume/roles.toml` and `~/.local/share/flume/kinds/crew`, and no nix block in it sets `services.flume.sources`

### Requirement: The App's key is named by a path outside the store

`services.boomdrive.settings.forge` SHALL be declared, unset by default: its `app_id` a positive integer and its `key_file` a string, so a Nix path value fails the option's type and a key is never copied into the store. Evaluation SHALL fail, naming `services.boomdrive.settings.forge.key_file` and the Nix store, where `key_file` begins with the store directory. Set, it SHALL be rendered as the file's `[forge]`, which the runner reads (record 0007 as amended on 2026-11-11; core.46).

#### Scenario: The App named

- **WHEN** `settings.forge` is `{ app_id = 1; key_file = "~/.config/boomdrive/app.pem"; }`
- **THEN** the file holds `[forge]` with `app_id = 1` and that `key_file`, and the runner reads the App `1` from it

#### Scenario: A key file in the store

- **WHEN** `settings.forge.key_file` is `"/nix/store/abc-app.pem"`
- **THEN** evaluation fails, naming `services.boomdrive.settings.forge.key_file` and the Nix store

#### Scenario: A key given as a Nix path

- **WHEN** `settings.forge.key_file` is a Nix path value
- **THEN** evaluation fails on the option's type

### Requirement: A host on the set loads crew's teams file at version 6, by crew's names

Where crew's module is on, the set's crew SHALL render crew's teams file at version 6, by crew's names: each drive's `runs`, each main-level role `"standing"` or `"on-demand"`; its `review`'s `after_changes` and `after_hours`; and `hosts`, each with its `ssh` name and `kind`. A drive naming `flume`, or `review`'s `every` or `hours`, SHALL fail evaluation (crew record 0064 as amended on 2026-11-09).

#### Scenario: A host on the set's crew

- **WHEN** crew's module is on with the host `host-a`; the drive `home`, whose `machine` is `host-a` and `state` `example/state`, whose `runs` names `design`, `planner` and `operator` `"standing"` and `reviewer` and `ops` `"on-demand"`, and whose `review` is `after_changes = 5` and `after_hours = 4`; and the hosts `host-a`, `ssh = "host-a"` and `kind = "darwin"`, and `host-b`, `ssh = "host-b"` and `kind = "nixos"`
- **THEN** the system fails no assertion, and crew's teams file's `version` is 6, on nix-darwin and on NixOS

#### Scenario: crew's old way of running

- **WHEN** crew's module is on with the host `host-a` and the drive `home`, which names `flume`, each of its five roles `false`, in place of `runs`
- **THEN** evaluation fails, on nix-darwin and on NixOS

#### Scenario: crew's old batch names

- **WHEN** crew's module is on with the host `host-a` and the drive `home`, whose `review` is `every = 5` and `hours = 4`
- **THEN** evaluation fails, on nix-darwin and on NixOS

### Requirement: The modules write none of crew's hosts, runs or review

The modules SHALL write no key of crew's `hosts`, and none of a drive's `runs` or `review`. Each is the host's own, written in `services.crew.settings` (core.57; record 0036, point 4).

#### Scenario: crew's keys stay the host's

- **WHEN** a system turns on `services.boomdrive` and crew's module with the host `host-a`, the drive `home` and the hosts `host-a` and `host-b`, as "A host on the set's crew" writes them
- **THEN** crew's `hosts`, and the drive `home`'s `runs` and `review`, are exactly those written, on nix-darwin and on NixOS

### Requirement: The README writes crew's settings by crew's names

The README's install with nix SHALL write `services.crew.settings` by crew's names: `drives`, keyed by label, each drive's `runs` and its `review`'s `after_changes` and `after_hours`, and `hosts`, each with its `ssh` name and its `kind`. No nix block of it SHALL name crew's `partitions`, a drive's `flume`, or `review`'s `every` or `hours`.

#### Scenario: The README's crew settings

- **WHEN** the README's install with nix is read
- **THEN** a nix block in it that names `services.crew` names `drives`, `runs`, `after_changes`, `after_hours`, `hosts`, `ssh` and `kind`, and no nix block in it names `partitions`, a key `flume`, `every =` or `hours =`

### Requirement: The modules install crew's companions, each turned on by itself, replaceable or dropped

`services.boomdrive.pendingyou.enable`, `services.boomdrive.plannotator.enable` and `services.boomdrive.plannotator-tui.enable` SHALL each be on by default where `services.boomdrive.enable` and `services.crew.enable` both are, a host's own value winning. Where one is on, runner or not, the modules SHALL put its `package` in the system profile, and `pendingyou-signin` beside a Pending You: the set's by default, a host's own as given, none for `null`. Off, they SHALL install none of it.

#### Scenario: The companions with the runner and crew

- **WHEN** a system turns on `services.boomdrive` and `services.crew` and names none of the three
- **THEN** the system profile holds the set's `pendingyou`, `plannotator` and `plannotator-tui`, and `pendingyou-signin`, on nix-darwin and on NixOS

#### Scenario: A host's own Plannotator

- **WHEN** `services.boomdrive.plannotator.package` is a package of the host's own
- **THEN** the system profile holds it and not the set's Plannotator, on nix-darwin and on NixOS

#### Scenario: No Pending You of the set's

- **WHEN** `services.boomdrive.pendingyou.package` is `null`
- **THEN** the system evaluates, its profile holds no Pending You and no `pendingyou-signin`, and its activation writes no folder of Pending You's, on nix-darwin and on NixOS

#### Scenario: No companions without crew

- **WHEN** a system turns on `services.boomdrive` and leaves `services.crew` off
- **THEN** its profile holds none of the set's `pendingyou`, `plannotator` and `plannotator-tui`, its activation writes no folder of Pending You's, and its plugins' default is Flume's, sluice's and timber's alone, on nix-darwin and on NixOS

#### Scenario: No companions without the runner

- **WHEN** a system imports the platform's module, turns on `services.crew`, leaves `services.boomdrive` off and turns on no companion
- **THEN** its profile holds none of the set's `pendingyou`, `plannotator` and `plannotator-tui`, on nix-darwin and on NixOS

#### Scenario: A companion turned on without the runner

- **WHEN** a system leaves `services.boomdrive` and `services.crew` off and turns on `services.boomdrive.pendingyou.enable`
- **THEN** its profile holds the set's `pendingyou` and `pendingyou-signin`, and neither the set's `plannotator` nor its `plannotator-tui`, on nix-darwin and on NixOS

### Requirement: Each activation writes Pending You's folder before it links the plugins

Wherever `services.boomdrive.pendingyou.enable` is on and its package is not `null`, with the runner or without, each activation SHALL run, as the set's user, the step that writes Pending You's folder, `<home>/.config/pendingyou`, before the step that links the plugins.

#### Scenario: The folder written on nix-darwin

- **WHEN** a nix-darwin system whose primary user is `alice`, at `/Users/alice`, turns on `services.boomdrive` and `services.crew`
- **THEN** its activation runs, as `alice`, the step that writes the folder's four files and its wake mod into `/Users/alice/.config/pendingyou`, before the step that links the plugins

#### Scenario: The folder written on NixOS

- **WHEN** a NixOS system turns on `services.boomdrive` and `services.crew` for `alice`
- **THEN** `alice`'s user activation runs the step that writes the folder into her home's `.config/pendingyou`, before the plugins' step, and another user's runs none

#### Scenario: The folder written without the runner

- **WHEN** a system leaves `services.boomdrive` and `services.crew` off and turns on `services.boomdrive.pendingyou.enable`, with the primary user `alice` on nix-darwin and `services.boomdrive.user = "alice"` on NixOS
- **THEN** its activation runs, as `alice`, the step that writes the folder into `alice`'s home's `.config/pendingyou`, and on NixOS another user's runs none

### Requirement: Pending You's folder holds its launchers, its manifest and its wake mod

The folder SHALL hold four files and the wake mod: `bin/pendingyou-hook` and `bin/pendingyou-mcp-headers`, each exporting `PENDINGYOU_CONFIG_DIR` as the folder and running the given Pending You; `claude-code.json`, Pending You's manifest, naming the origin `https://www.pendingyou.com` and the folder's helper; `signin/.claude.json`, naming the MCP server `pendingyou` with that helper; and `mod`, the given Pending You's wake mod, copied whole, as Pending You's `init` copies it into the folder.

#### Scenario: The launchers run the given Pending You

- **WHEN** `services.boomdrive.pendingyou.package` is a package of the host's own
- **THEN** both launchers run that package's `pendingyou`, and both export the folder as `PENDINGYOU_CONFIG_DIR`

#### Scenario: The wake mod in the folder

- **WHEN** the folder is read
- **THEN** its `mod` is the given Pending You's `mod`, copied whole

#### Scenario: A crew session's stop check

- **WHEN** the folder's `pendingyou-hook` is read
- **THEN** for `stopcheck` with `CREW_AGENT` set it runs `pendingyou` with its arguments, sends its standard output to `/dev/null` and exits 0, and for every other call it `exec`s `pendingyou` with its arguments

### Requirement: The folder's step writes only what differs

The step SHALL write each file of the folder's source whole, with the source's mode made writable by its owner, 0755 where the source runs and 0644 where it does not, by a temporary file renamed over its path, only where no regular file there has the same bytes and mode, and SHALL replace a link standing at its path. It SHALL make the folder with mode 0700 where it is missing, and say one line for each file it wrote and nothing where none differed.

#### Scenario: A fresh home

- **WHEN** the step runs in a home with no `.config/pendingyou`
- **THEN** the folder is made with mode 0700, holds the four files and the wake mod's as regular files, the launcher and the helper 0755 and the rest 0644, and one line names each

#### Scenario: Nothing differs

- **WHEN** the step runs again with the same source
- **THEN** no file is written and nothing is said

### Requirement: The folder's step writes the wake mod's modules before its hooks

The step SHALL write the wake mod's `hooks/wake.js`, `hooks/register.js` and `hooks/hooks.json` before the folder's other files, in that order, as Pending You's `init` does, so a session that reloads the mod finds the modules its hooks name.

#### Scenario: The wake mod's order

- **WHEN** the step writes the wake mod into a fresh home
- **THEN** it writes `mod/hooks/wake.js`, `mod/hooks/register.js` and `mod/hooks/hooks.json` first, in that order

### Requirement: The folder's step touches nothing else of the folder and stops nothing

The step SHALL read, write and remove nothing under the folder but the source's files. A file it cannot write SHALL be said in one line naming it, and the step SHALL exit 0.

#### Scenario: The command line's own files

- **WHEN** the folder holds a sign-in, a key and a `permission-cards/` folder of the command line's
- **THEN** the step leaves each as it was

#### Scenario: A link where a launcher goes

- **WHEN** `bin/pendingyou-hook` is a link into a store
- **THEN** the step replaces it with a regular file holding the source's bytes

#### Scenario: A file it cannot write

- **WHEN** the folder's `bin` cannot be written
- **THEN** one line names the file not written, and the step exits 0

### Requirement: The modules write no file of Claude Code's but its managed telemetry and transcripts documents

No activation step, launchd job or systemd unit of the modules SHALL write a file of Claude Code's, whatever the host turns on, but the managed telemetry document in Claude Code's managed-settings folder where the host names a collector, and the managed transcripts document there wherever Flume is on. None SHALL run `claude` but `activate.sh claude`, which runs only the `claude plugin` and `claude mcp add-json` commands its requirements name.

#### Scenario: No Claude Code of the modules'

- **WHEN** a system turns on `services.boomdrive` and `services.crew`, with a collector named and with none
- **THEN** no activation step, launchd job or systemd unit of the system runs `claude` or names `.claude` or `CLAUDE_CONFIG_DIR` but `activate.sh claude`'s step, which is run once, on nix-darwin and on NixOS

#### Scenario: The step's commands

- **WHEN** `activate.sh claude` is read
- **THEN** the only `claude` commands it runs are `plugin marketplace add`, `plugin list`, `plugin install`, `plugin update`, `plugin uninstall` and `mcp add-json --scope user pendingyou`

### Requirement: One sign-in command signs Claude Code's connection and herdr's in

`pendingyou-signin` SHALL export `PENDINGYOU_CONFIG_DIR` as `$HOME/.config/pendingyou`, run the given Pending You's `pendingyou login --app claude-code` with its arguments and `CLAUDE_CONFIG_DIR` the folder's `signin`, then run `pendingyou app login herdr` with its arguments but `--force`. No step of the modules SHALL run it.

#### Scenario: The sign-in's two commands

- **WHEN** `pendingyou-signin`'s script is read
- **THEN** given `--force` it runs `pendingyou login --app claude-code --force` with `CLAUDE_CONFIG_DIR` the folder's `signin`, then `pendingyou app login herdr` with no `--force`

### Requirement: The README names the companions and the Claude Code homes their plugins are installed into

The README's install with nix SHALL name Pending You, Plannotator, plannotator-tui and their herdr plugins, which come with the runner where crew's module is on, and `pendingyou-signin`, the person's one sign-in. It SHALL say that each switch installs the set's marketplace's plugins, with Pending You's server, into every Claude Code home of Flume's accounts and the default home by Claude Code's own commands, and that the login environment loads the wake mod.

#### Scenario: The README's companions

- **WHEN** the README's install with nix is read
- **THEN** it names `pendingyou-signin`, `boomdrive-claude-plugins`, `~/.config/pendingyou`, `CLAUDE_CODE_PLUGIN_DIRS` and the Claude Code commands each switch runs in each home

#### Scenario: What the README says stays

- **WHEN** the README's install with nix is read
- **THEN** it says the modules write `~/.config/pendingyou` and leave its sign-ins, key and state the command line's, that each switch changes nothing else in a Claude Code home, and that a home's own install of one of these plugins from another marketplace stays until the person removes it

### Requirement: Where the host names a collector, the modules write Claude Code's managed telemetry document

With `services.boomdrive.enable` on and `services.boomdrive.claude-code.telemetry.collector` set, the modules SHALL write `10-boomdrive-telemetry.json`, whole, as a regular file of mode 0644, into Claude Code's managed-settings folder: `/Library/Application Support/ClaudeCode/managed-settings.d` on nix-darwin and `/etc/claude-code/managed-settings.d` on NixOS. They SHALL write no other file of Claude Code's managed settings but the managed transcripts document.

#### Scenario: The document on NixOS

- **WHEN** a NixOS system turns on `services.boomdrive` and names the collector `http://localhost:4318`
- **THEN** `/etc` holds `claude-code/managed-settings.d/10-boomdrive-telemetry.json`, mode `0644`, its text the document, and no other entry under `claude-code` but `claude-code/managed-settings.d/10-boomdrive-transcripts.json`

#### Scenario: The document on nix-darwin

- **WHEN** a nix-darwin system turns on `services.boomdrive` and names the collector `http://localhost:4318`
- **THEN** its activation runs, as root, the step that writes the document to `/Library/Application Support/ClaudeCode/managed-settings.d/10-boomdrive-telemetry.json`, and no step writes `managed-settings.json`

### Requirement: Every session on the host reads the document, whatever its home

Each managed document's path SHALL be the platform's managed-settings folder alone, in no Claude Code home, so every Claude Code session on the host reads it, whatever its account and configuration home.

#### Scenario: In no home

- **WHEN** a system names a collector, with crew's module on
- **THEN** the telemetry document's path and the transcripts document's are each in the platform's managed-settings folder, and none names a home, `.claude` or `CLAUDE_CONFIG_DIR`, on nix-darwin and on NixOS

### Requirement: The managed telemetry document holds the telemetry keys alone

The document SHALL hold `env` and no other key, each key of its `env` one of Claude Code's telemetry keys and each value a string.

#### Scenario: The telemetry keys alone

- **WHEN** a system names a collector and turns on metrics, logs and traces
- **THEN** the document's keys are `env` alone, with string values, and each key of its `env` is one of `CLAUDE_CODE_ENABLE_TELEMETRY`, `CLAUDE_CODE_ENHANCED_TELEMETRY_BETA`, `ENABLE_BETA_TRACING_DETAILED`, `OTEL_METRICS_EXPORTER`, `OTEL_LOGS_EXPORTER`, `OTEL_TRACES_EXPORTER`, `OTEL_EXPORTER_OTLP_METRICS_ENDPOINT`, `OTEL_EXPORTER_OTLP_LOGS_ENDPOINT`, `OTEL_EXPORTER_OTLP_TRACES_ENDPOINT`, `OTEL_EXPORTER_OTLP_METRICS_PROTOCOL`, `OTEL_EXPORTER_OTLP_LOGS_PROTOCOL`, `OTEL_EXPORTER_OTLP_TRACES_PROTOCOL`, `OTEL_METRICS_INCLUDE_SESSION_ID`, `OTEL_METRICS_INCLUDE_ACCOUNT_UUID`, `OTEL_METRICS_INCLUDE_REPOSITORY`, `OTEL_LOG_USER_PROMPTS`, `OTEL_LOG_ASSISTANT_RESPONSES`, `OTEL_LOG_TOOL_DETAILS`, `OTEL_LOG_TOOL_CONTENT` and `OTEL_LOG_RAW_API_BODIES`, on nix-darwin and on NixOS

### Requirement: Each signal is exported as the host names it

`services.boomdrive.claude-code.telemetry.metrics`, `logs` and `traces` SHALL each say whether that signal is exported, `true`, `true` and `false` by default. The document SHALL set `CLAUDE_CODE_ENABLE_TELEMETRY` to `"1"`, each signal's exporter to `"otlp"` where it is on and `"none"` where it is off, and `CLAUDE_CODE_ENHANCED_TELEMETRY_BETA` to `"1"` with traces on and not at all with traces off.

#### Scenario: Metrics and logs by default

- **WHEN** a system names a collector and names no signal
- **THEN** the document's `OTEL_METRICS_EXPORTER` and `OTEL_LOGS_EXPORTER` are `otlp`, its `OTEL_TRACES_EXPORTER` is `none`, and it has no `CLAUDE_CODE_ENHANCED_TELEMETRY_BETA`

#### Scenario: Traces named

- **WHEN** a system names a collector and turns `traces` on and `logs` off
- **THEN** the document's `OTEL_TRACES_EXPORTER` is `otlp`, its `CLAUDE_CODE_ENHANCED_TELEMETRY_BETA` is `1`, and its `OTEL_LOGS_EXPORTER` is `none`

### Requirement: Each signal on goes to the collector by its own endpoint alone

For each signal on, the document SHALL set that signal's endpoint to the collector's address, any trailing `/` dropped, followed by `/v1/<signal>`, and its protocol to `"http/protobuf"`. For a signal off it SHALL set neither. It SHALL set no general endpoint, protocol or header, no headers helper, no detailed tracing endpoint and no resource attributes.

#### Scenario: Each signal's endpoint

- **WHEN** a system names the collector `http://127.0.0.1:4318/` and turns `traces` on and `logs` off
- **THEN** the document's metrics endpoint is `http://127.0.0.1:4318/v1/metrics` and its traces endpoint `http://127.0.0.1:4318/v1/traces`, each protocol `http/protobuf`, and it has no logs endpoint or logs protocol

#### Scenario: No general endpoint

- **WHEN** a system names a collector and turns on every signal
- **THEN** the document holds no `OTEL_EXPORTER_OTLP_ENDPOINT`, `OTEL_EXPORTER_OTLP_PROTOCOL`, key ending in `HEADERS`, `otelHeadersHelper`, `BETA_TRACING_ENDPOINT` or `OTEL_RESOURCE_ATTRIBUTES`

### Requirement: The collector is on the host

`services.boomdrive.claude-code.telemetry.collector` SHALL be `null` or an `http://` address whose host is `localhost`, `127.0.0.1` or `[::1]`, with a port and at most a path, and no user, query or fragment; any other value SHALL fail evaluation, naming the option. A collector named with every signal off SHALL fail evaluation, naming `metrics`, `logs` and `traces`.

#### Scenario: A collector off the host

- **WHEN** a system names the collector `http://collector.example.com:4318`, or `https://localhost:4318`
- **THEN** evaluation fails, naming `services.boomdrive.claude-code.telemetry.collector`

#### Scenario: A collector with no signal

- **WHEN** a system names a collector and turns `metrics`, `logs` and `traces` off
- **THEN** evaluation fails, naming `metrics`, `logs` and `traces`

### Requirement: No session's words leave in what it exports

The document SHALL set each of `OTEL_LOG_USER_PROMPTS`, `OTEL_LOG_ASSISTANT_RESPONSES`, `OTEL_LOG_TOOL_DETAILS`, `OTEL_LOG_TOOL_CONTENT`, `OTEL_LOG_RAW_API_BODIES` and `ENABLE_BETA_TRACING_DETAILED` to `"0"`, whatever the host turns on.

#### Scenario: The content settings off

- **WHEN** a system names a collector and turns on every signal
- **THEN** each of the six keys is `0` in the document, on nix-darwin and on NixOS

### Requirement: Each session carries its account and repository

The document SHALL set each of `OTEL_METRICS_INCLUDE_SESSION_ID`, `OTEL_METRICS_INCLUDE_ACCOUNT_UUID` and `OTEL_METRICS_INCLUDE_REPOSITORY` to `"1"`, so each session's metrics and events carry Claude Code's own session, account and repository attributes.

#### Scenario: The account and repository attributes on

- **WHEN** a system names a collector
- **THEN** each of the three keys is `1` in the document, on nix-darwin and on NixOS

### Requirement: With no collector, or without the runner, the set writes no managed telemetry document

Where `services.boomdrive.claude-code.telemetry.collector` is `null`, or `services.boomdrive.enable` is off, the modules SHALL write no managed telemetry document. On NixOS they SHALL declare no `/etc` entry for it. On nix-darwin each activation of a system that imports the module SHALL remove `10-boomdrive-telemetry.json` from Claude Code's managed-settings folder where it stands, and nothing else there.

#### Scenario: No collector on NixOS

- **WHEN** a NixOS system turns on `services.boomdrive` and names no collector
- **THEN** `/etc` holds no `claude-code/managed-settings.d/10-boomdrive-telemetry.json`

#### Scenario: No collector on nix-darwin

- **WHEN** a nix-darwin system turns on `services.boomdrive` and names no collector
- **THEN** its activation runs, as root, the step that removes `/Library/Application Support/ClaudeCode/managed-settings.d/10-boomdrive-telemetry.json`, and no step writes the telemetry document

#### Scenario: Not without the runner

- **WHEN** a system names a collector and leaves `services.boomdrive.enable` off
- **THEN** NixOS's `/etc` holds no `claude-code/managed-settings.d/10-boomdrive-telemetry.json`, and nix-darwin's activation runs the step that removes the telemetry document

### Requirement: The managed step writes the document whole, and nothing else

`activate.sh managed <path> <source>` SHALL write `<source>` to `<path>` whole, as a regular file of mode 0644, by a temporary file beside it renamed over the path, only where no regular file there has the same bytes and mode, replacing a link there. It SHALL make the path's folder, mode 0755, where it is missing, and say one line naming the path where it wrote it. A write that fails SHALL say one line naming the path, and the step SHALL exit 0.

#### Scenario: A fresh host

- **WHEN** the step runs with a source and a path whose folder is missing
- **THEN** the folder is made with mode 0755, the path holds the source's bytes as a regular file of mode 0644, one line names the path, and the step exits 0

#### Scenario: Nothing differs

- **WHEN** the step runs with a source and the path already holds its bytes with mode 0644
- **THEN** nothing is written, nothing is said, and the step exits 0

#### Scenario: A link where the document goes

- **WHEN** the step runs with a source and a link stands at the path
- **THEN** the path holds the source's bytes as a regular file of mode 0644, and the link's target is unchanged

#### Scenario: A folder it cannot write

- **WHEN** the step runs with a source and the path's folder cannot be written
- **THEN** one line names the path not written, and the step exits 0

### Requirement: The managed step removes the document alone

`activate.sh managed <path>` SHALL remove the file or link at `<path>` where one stands, saying one line naming it, and say nothing where none stands. It SHALL read, write and remove nothing else in the folder, and exit 0.

#### Scenario: The document removed

- **WHEN** the step runs with no source, the path holds a file, and the folder holds another document
- **THEN** the path holds nothing, the other document is unchanged, one line names the path, and the step exits 0

#### Scenario: Nothing to remove

- **WHEN** the step runs with no source and nothing stands at the path
- **THEN** nothing is changed, nothing is said, and the step exits 0

### Requirement: The README names the sessions' telemetry

The README's install with nix SHALL name `services.boomdrive.claude-code.telemetry` and its `collector`, `metrics`, `logs` and `traces`, the document's name and its two folders, and that every Claude Code session on the host exports to the collector alone, whatever its home. It SHALL say that nothing is written without a collector or the runner, and that traces are Claude Code's beta, off unless named.

#### Scenario: The README's telemetry

- **WHEN** the README's install with nix is read
- **THEN** a nix block names `services.boomdrive.claude-code.telemetry` with a `collector`, and its words name `metrics`, `logs`, `traces`, `10-boomdrive-telemetry.json`, `/Library/Application Support/ClaudeCode/managed-settings.d` and `/etc/claude-code/managed-settings.d`, and say that traces are off unless named

### Requirement: The modules install timber, replaceable or dropped

With `services.boomdrive.enable`, timber's own module, which the Boomdrive module turns on, SHALL put `services.timber.package` in the system profile, whether or not crew is on: the set's `timber` by default, a host's own where given, none for `null`. A host's `services.timber.enable = false` SHALL install no timber of the set's and link no file of timber's. Without the runner, timber's module SHALL be off until the host turns it on. The Boomdrive module SHALL write no file of timber's.

#### Scenario: timber with the runner

- **WHEN** a system turns on `services.boomdrive` and names no timber
- **THEN** `services.timber.enable` is true and the system profile holds the set's `timber`, on nix-darwin and on NixOS

#### Scenario: A host's own timber

- **WHEN** `services.timber.package` is a package of the host's own
- **THEN** the system profile holds it and not the set's timber, and timber's activation links the same file it links with the set's, on nix-darwin and on NixOS

#### Scenario: No timber of the set's

- **WHEN** `services.timber.package` is `null`
- **THEN** the system evaluates, its profile holds no timber of the set's, and timber's file is still linked, on nix-darwin and on NixOS

#### Scenario: A host that keeps its own timber file

- **WHEN** a system turns on `services.boomdrive` and sets `services.timber.enable = false`
- **THEN** it evaluates, its activation links no file of timber's, and its system profile holds no timber of the set's, on nix-darwin and on NixOS

#### Scenario: No timber without the runner

- **WHEN** a system imports the platform's module and leaves `services.boomdrive` off
- **THEN** `services.timber.enable` is false and its system profile holds no timber of the set's, on nix-darwin and on NixOS

#### Scenario: timber turned on without the runner

- **WHEN** a system leaves `services.boomdrive` off and turns on timber's module, naming no package, with its user `alice` on NixOS
- **THEN** its system profile holds the set's `timber`, on nix-darwin and on NixOS

### Requirement: timber's serving process is timber's own

The modules SHALL start no `timber serve`. No launchd daemon or agent, systemd unit or activation step of theirs SHALL run the set's timber. The README's install with nix SHALL name the set's timber, its herdr plugin and `timber serve`, and say that timber's pane or command starts it where none answers, or a host runs it as a service of its own.

#### Scenario: No serving process of the modules'

- **WHEN** a system turns on `services.boomdrive` and names no timber
- **THEN** no launchd daemon or agent, no systemd unit and no activation step of the system names the set's timber, on nix-darwin and on NixOS

#### Scenario: The README's timber

- **WHEN** the README's install with nix is read
- **THEN** it names `github:boomdrivedev/boomdrive#timber`, `timber-herdr-plugin` and `timber serve`

### Requirement: On nix-darwin the agent runs the signed copy of its own package

The nix-darwin module's agent SHALL run the runner by `/Library/Application Support/Boomdrive/boomdrive` where `boomdrive.source` beside it names `<package>/bin/boomdrive`, and by `<package>/bin/boomdrive` where it does not, so it never runs a copy of another build.

#### Scenario: The agent runs the copy of its own package

- **WHEN** the module is enabled
- **THEN** the agent's line compares `/Library/Application Support/Boomdrive/boomdrive.source` with the package's `bin/boomdrive`, `exec`s `/Library/Application Support/Boomdrive/boomdrive run --config` with the file where they are one, and `exec`s the package's `bin/boomdrive run --config` with the file where they are not

### Requirement: On nix-darwin the runner keeps one code identity across builds

With `services.boomdrive.enable`, each activation SHALL, as root and before nix-darwin loads its agents, keep a copy of `<package>/bin/boomdrive` at `/Library/Application Support/Boomdrive/boomdrive`, signed with the host's code-signing identity under the identifier `boomdrive`, and name its program in `boomdrive.source` beside it. It SHALL make a copy only where none is there, or where it was made from another program or is not signed with the identity.

#### Scenario: The step runs before the agents load

- **WHEN** the module is enabled
- **THEN** `system.activationScripts.extraActivation.text` runs `activate.sh sign` with `/Library/Keychains/System.keychain`, `/Library/Application Support/Boomdrive` and the package's `bin/boomdrive`, its failure stopping nothing, and `postActivation.text` runs no `sign`

#### Scenario: A new build

- **WHEN** the step runs for a program other than the one `boomdrive.source` names
- **THEN** it copies the program, signs the copy by the identity's SHA-1 with `--identifier boomdrive`, `--timestamp=none` and the keychain, removes `boomdrive.source`, puts the copy at `boomdrive` by a rename, then writes the program's path to `boomdrive.source`, and says one line naming the program

#### Scenario: The same build

- **WHEN** the step runs for the program `boomdrive.source` names, and the copy is signed with the identity
- **THEN** it signs nothing, changes no file and says nothing

#### Scenario: A copy signed with another identity

- **WHEN** the step runs for the program `boomdrive.source` names, and the copy is not signed with the identity
- **THEN** it signs a new copy, as for a new build

### Requirement: No step signs without the runner

Where a nix-darwin system imports the module and `services.boomdrive.enable` is off, its activation SHALL run no `activate.sh sign`.

#### Scenario: No signing without the runner

- **WHEN** a nix-darwin system imports the module and leaves `services.boomdrive.enable` off
- **THEN** neither `extraActivation.text` nor `postActivation.text` runs `activate.sh sign`

### Requirement: The copy's source never names a program the copy was not made from

The step SHALL remove `boomdrive.source` before it replaces the copy, and SHALL write it only once the copy is in place, so an agent never runs a copy made from a program other than its package's.

#### Scenario: A copy not put in place

- **WHEN** the signed copy's rename to `boomdrive` fails
- **THEN** `boomdrive` is as it was, `boomdrive.source` is not there, no other file is left in the folder, and the step says one line with the rename's words and exits 1

### Requirement: A copy that cannot be signed stops nothing

Where the copy cannot be made, signed or put in place, the step SHALL leave `boomdrive` as it was and no other file in the folder, SHALL say one line with the words of what failed, and SHALL exit 1, and the activation SHALL go on. Where the copy cannot be made or signed, it SHALL leave `boomdrive.source` as it was.

#### Scenario: A signing refused

- **WHEN** `codesign` refuses to sign the copy
- **THEN** `boomdrive` and `boomdrive.source` are as they were, no other file is left in the folder, and the step says one line with `codesign`'s words and exits 1

### Requirement: The host makes its code-signing identity once and keeps it in the System keychain

The identity SHALL be a self-signed certificate for code signing named `Boomdrive runner` with its key, kept in `/Library/Keychains/System.keychain` and made by the step where that keychain holds none. Its key SHALL be imported non-extractable and usable by `codesign` alone, and SHALL be in no file once imported.

#### Scenario: No identity yet

- **WHEN** the step runs and the keychain holds no identity for code signing named `Boomdrive runner`
- **THEN** it makes a key and a self-signed certificate for code signing with that name in a folder of its own, imports the key into the keychain with `-x` and `-T /usr/bin/codesign` and the certificate after it, removes that folder, says one line naming the identity's SHA-1, and signs the copy with it

#### Scenario: No key in a file

- **WHEN** the step has made the identity
- **THEN** no file the step made holds the key or the certificate

#### Scenario: An identity that cannot be made

- **WHEN** the keychain refuses the key's import
- **THEN** the step signs nothing, removes the folder it made, says one line with the keychain's words, and exits 1

#### Scenario: Two identities of the name

- **WHEN** the keychain holds two identities for code signing named `Boomdrive runner`
- **THEN** the step signs nothing, says one line naming the SHA-1 of each, and exits 1

### Requirement: Only root writes the signed copy's folder

The step SHALL sign into its folder only where the folder is owned by the user the step runs as, root under nix-darwin, and is writable by no other user; otherwise it SHALL make no identity, sign nothing and write nothing there.

#### Scenario: A folder another user can write

- **WHEN** the folder is writable by its group or by others, or is owned by another user
- **THEN** the step makes no identity, signs nothing, writes nothing in the folder, says one line naming the folder, and exits 1

### Requirement: The README says the runner's grant is asked once

The README's install with nix SHALL say that on nix-darwin each switch signs a copy of the runner at `/Library/Application Support/Boomdrive/boomdrive` with an identity the host makes once, `Boomdrive runner`, kept in its System keychain, that the agent runs that copy, and that macOS asks once for what the runner reads, a later build asking nothing again. It SHALL say that where the copy cannot be signed the agent runs the package's own runner and the switch says why.

#### Scenario: The README's signed runner

- **WHEN** the README's install with nix is read
- **THEN** its words name `/Library/Application Support/Boomdrive/boomdrive`, `Boomdrive runner` and the System keychain, and say that macOS asks once and a later build asks nothing again, and that an unsigned copy leaves the agent running the package's own runner

### Requirement: Wherever the set installs Flume, the modules write Claude Code's managed transcripts document

With `services.flume.enable` on, in a system that imports the set's modules, the modules SHALL write `10-boomdrive-transcripts.json`, whole, as a regular file of mode 0644, into Claude Code's managed-settings folder beside the telemetry document: `/Library/Application Support/ClaudeCode/managed-settings.d` on nix-darwin and `/etc/claude-code/managed-settings.d` on NixOS. They SHALL write it whether or not `services.boomdrive.enable` is on and whether or not a collector is named.

#### Scenario: The transcripts document on NixOS

- **WHEN** a NixOS system turns on `services.boomdrive`, Flume on by default, and names no collector
- **THEN** `/etc` holds `claude-code/managed-settings.d/10-boomdrive-transcripts.json`, mode `0644`, its text the document

#### Scenario: The transcripts document on nix-darwin

- **WHEN** a nix-darwin system turns on `services.boomdrive`, Flume on by default, and names no collector
- **THEN** its activation runs once, as root and before every step of the runner's user, the step that writes the document to `/Library/Application Support/ClaudeCode/managed-settings.d/10-boomdrive-transcripts.json`

#### Scenario: Flume without the runner

- **WHEN** a system imports the set's modules, turns `services.flume` on and leaves `services.boomdrive.enable` off
- **THEN** NixOS's `/etc` holds `claude-code/managed-settings.d/10-boomdrive-transcripts.json`, and nix-darwin's activation runs the step that writes the document

### Requirement: The managed transcripts document holds the span alone

The document SHALL hold `cleanupPeriodDays` and no other key, its value a JSON number: `services.boomdrive.claude-code.cleanupPeriodDays`, `365` by default.

#### Scenario: A year by default

- **WHEN** a system turns on `services.boomdrive` and names no span
- **THEN** the document is `{"cleanupPeriodDays":365}`, on nix-darwin and on NixOS

#### Scenario: A span named

- **WHEN** a system turns on `services.boomdrive` and names `services.boomdrive.claude-code.cleanupPeriodDays = 90`
- **THEN** the document is `{"cleanupPeriodDays":90}`, on nix-darwin and on NixOS

#### Scenario: The span alone

- **WHEN** a system turns on `services.boomdrive` and names a collector with every signal on
- **THEN** the transcripts document's keys are `cleanupPeriodDays` alone, a number, and the telemetry document holds no `cleanupPeriodDays`, on nix-darwin and on NixOS

### Requirement: The span is a whole number of days, one or more

`services.boomdrive.claude-code.cleanupPeriodDays` SHALL be a whole number of one or more; any other value SHALL fail evaluation, naming the option.

#### Scenario: A span below one day

- **WHEN** a system names `services.boomdrive.claude-code.cleanupPeriodDays` as `0`, or as `-1`
- **THEN** evaluation fails, naming `services.boomdrive.claude-code.cleanupPeriodDays`, on nix-darwin and on NixOS

### Requirement: Without Flume, the set writes no managed transcripts document

Where `services.flume.enable` is off, the modules SHALL write no managed transcripts document. On NixOS they SHALL declare no `/etc` entry for it. On nix-darwin each activation of a system that imports the module SHALL remove `10-boomdrive-transcripts.json` from Claude Code's managed-settings folder where it stands, and nothing else there.

#### Scenario: No Flume on NixOS

- **WHEN** a NixOS system turns on `services.boomdrive` and turns `services.flume` off
- **THEN** `/etc` holds no `claude-code/managed-settings.d/10-boomdrive-transcripts.json`

#### Scenario: No Flume on nix-darwin

- **WHEN** a nix-darwin system turns on `services.boomdrive` and turns `services.flume` off
- **THEN** its activation runs once, as root, the step that removes `/Library/Application Support/ClaudeCode/managed-settings.d/10-boomdrive-transcripts.json`, and no step writes it

### Requirement: The README names the transcripts' span

The README's install with nix SHALL name `services.boomdrive.claude-code.cleanupPeriodDays` and its default of 365 days, the document's name and its two folders, and that it is written wherever Flume is on. It SHALL say that every Claude Code session on the host keeps its transcript that long, whatever its home, that a host's own document named after the set's sets the key over it, and that a shorter span, or turning Flume off, deletes the older transcripts at the next session's start.

#### Scenario: The README's transcripts

- **WHEN** the README's install with nix is read
- **THEN** a nix block names `services.boomdrive.claude-code.cleanupPeriodDays`, and its words name `365`, `10-boomdrive-transcripts.json`, `/Library/Application Support/ClaudeCode/managed-settings.d` and `/etc/claude-code/managed-settings.d`, and say that the document comes wherever Flume is on

### Requirement: Each account names its crew state repository

`services.boomdrive.accounts.<account>.state_repository` SHALL be declared, unset by default: the account's crew state repository, an address `<owner>/<name>`. A value that is no address of a GitHub repository SHALL fail the option's type. It SHALL be no key of the runner's file (core.5; record 0028).

#### Scenario: A state repository of no address

- **WHEN** `accounts.own.state_repository = "example"` is set
- **THEN** evaluation of `services.boomdrive.accounts` fails

### Requirement: With crew's module on, the modules give each drive crew's settings set up its machine and its account's state repository

Where `services.crew.enable` is true, whether or not `services.boomdrive.enable` is, the modules SHALL give each drive the host's crew settings set up, `services.crew.settings.drives.<drive>`, that an account naming its `state_repository` names: its `machine`, the drive's, or `services.crew.host` where the drive names none; and its `state`, the account's `state_repository`. They SHALL add no drive to crew's settings, and give no other key (record 0032 as amended on 2026-11-18).

#### Scenario: Each drive's machine and state repository, given to crew

- **WHEN** crew's module is on with the host `host-a`, the hosts `host-a` and `host-b`, and crew's own keys for the drives `garden`, `home`, `away` and `field`, and `accounts` names the account `own`, naming the state repository `example/state`, with the drives `garden`, whose `machine` is `host-a`, and `home`, naming none, and the account `work`, naming `example/work`, with the drives `away`, whose `machine` is `host-b`, and `field`, naming none
- **THEN** crew's drives `garden` and `home` each have the `machine` `host-a` and the `state` `example/state`, `away` the `machine` `host-b` and the `state` `example/work`, and `field` the `machine` `host-a` and the `state` `example/work`; crew's teams file evaluates; the system fails no assertion; and the modules' definitions of crew's drive `home`'s `machine` and `state` are placed at `services.boomdrive.accounts`, on nix-darwin and on NixOS

#### Scenario: Given without the runner

- **WHEN** a system imports the platform's `default` module, leaves `services.boomdrive.enable` unset, and turns on crew and names the accounts as "Each drive's machine and state repository, given to crew" does
- **THEN** crew's drives have the same `machine` and `state`, on nix-darwin and on NixOS

#### Scenario: An account naming no state repository gives crew nothing

- **WHEN** crew's module is on with the host `host-a` and the drive `home`, whose `machine` `host-a` and `state` `example/state` crew's settings write, and `accounts` names the account `own`, naming no state repository, whose drive `home` keeps the owner `agentplot`'s `flume`
- **THEN** crew's drive `home` has the `machine` `host-a` and the `state` `example/state`, crew's teams file evaluates, and the system fails no assertion, on nix-darwin and on NixOS

#### Scenario: A drive crew's settings do not configure

- **WHEN** `accounts` names the accounts of "Each drive's machine and state repository, given to crew", and crew's module is on with the host `host-a`, the hosts `host-a` and `host-b`, and crew's own keys for the drive `home` alone
- **THEN** crew's drives are `home` alone, with the `machine` `host-a` and the `state` `example/state`; crew's teams file evaluates; and the system fails no assertion, on nix-darwin and on NixOS

### Requirement: A host writes neither a drive's machine nor its state in crew's settings

The modules SHALL give each drive's `machine` and `state` at the options' own priority, in definitions placed at `services.boomdrive.accounts`. So evaluation of crew's settings SHALL fail where a host also writes the `machine` or the `state` of a drive the modules give, and crew's failure names `services.boomdrive.accounts` among the places that write it (record 0032).

#### Scenario: A machine written twice

- **WHEN** `accounts` and crew's settings are those of "Each drive's machine and state repository, given to crew", and crew's settings also give the drive `home` the `machine` `host-a`
- **THEN** evaluation of crew's settings fails, and the modules' definition of crew's drive `home`'s `machine` is placed at `services.boomdrive.accounts`, on nix-darwin and on NixOS

#### Scenario: A state written twice

- **WHEN** `accounts` and crew's settings are those of "Each drive's machine and state repository, given to crew", and crew's settings also give the drive `home` the `state` `example/state`
- **THEN** evaluation of crew's settings fails, and the modules' definition of crew's drive `home`'s `state` is placed at `services.boomdrive.accounts`, on nix-darwin and on NixOS

### Requirement: Under crew, the runner's crew table is written from the accounts' drives on this host

Where an account names crew, crew's module is on and the host writes no `settings.control_plane.crew`, the modules SHALL write it from the accounts: `host` as `services.crew.host`, and a partition for each drive of this host that crew's settings set up, under an account naming crew and its `state_repository`, holding the drive's name as `label` and that `state_repository` alone, accounts and drives in the order of their names (records 0023 and 0032).

#### Scenario: The accounts' drives on this host

- **WHEN** `accounts` names the account `own`, naming the state repository `example/state` and `control_plane = "crew"`, whose drive `home` keeps the owner `agentplot`'s `flume` and `sluice`, and `settings` names `repository_root = "~/Code"`, `fetch_interval = "2m"` and `code_workspaces = true` with no `control_plane.crew`, and crew's module is on with the host `host-a` and crew's own keys for the drive `home`
- **THEN** the file is `nix/tests/files/crew.toml`, byte for byte, on nix-darwin and on NixOS

#### Scenario: The accounts' drives in their order

- **WHEN** each account names `control_plane = "crew"`, `settings` names no `control_plane.crew`, and crew's module and the accounts are those of "Each drive's machine and state repository, given to crew"
- **THEN** `settings.control_plane.crew` is the host `host-a` with the partitions `garden` at `example/state`, `home` at `example/state` and `field` at `example/work`, in that order, each holding `label` and `state_repository` alone, on nix-darwin and on NixOS

#### Scenario: Only the drives crew's settings set up

- **WHEN** `settings` names no `control_plane.crew`, `accounts` names the accounts of "Each drive's machine and state repository, given to crew", each naming `control_plane = "crew"`, and crew's module is on with the host `host-a`, the hosts `host-a` and `host-b`, and crew's own keys for the drive `home` alone
- **THEN** `settings.control_plane.crew` is the host `host-a` with the one partition `home` at `example/state`, and the system fails no assertion, on nix-darwin and on NixOS

### Requirement: Under crew, a host the runner cannot serve from its accounts fails evaluation

With `services.boomdrive.enable` and an account naming `control_plane = "crew"`, evaluation SHALL fail where `settings.control_plane.crew` is written neither by the host nor by the modules, naming it and `services.crew`; and where the modules would write the table and it holds no drive, naming `services.crew.host`, its value, and each `machine` the accounts' drives that crew's settings set up name.

#### Scenario: Under crew with neither

- **WHEN** an account names `control_plane = "crew"`, `settings` names no `control_plane.crew`, and crew's module is off
- **THEN** evaluation fails, naming `settings.control_plane.crew` and `services.crew`, on nix-darwin and on NixOS

#### Scenario: No drive of the accounts on this host

- **WHEN** an account names `control_plane = "crew"`, `settings` names no `control_plane.crew`, `accounts` names the one account `work`, naming the state repository `example/away`, whose one drive `away` names the `machine` `host-b`, and crew's module is on with the host `host-a` and crew's own keys for the drive `away`
- **THEN** evaluation fails, naming `services.crew.host`, `host-a` and `host-b`, on nix-darwin and on NixOS

#### Scenario: No drive crew runs on this host

- **WHEN** an account names `control_plane = "crew"`, `settings` names no `control_plane.crew`, `accounts` names the account `work` of "No drive of the accounts on this host" and the account `own`, naming the state repository `example/state`, whose drive `home`, naming no machine, keeps the owner `agentplot`'s `flume`, and crew's module is on with the host `host-a` and crew's own keys for the drive `away` alone
- **THEN** evaluation fails, naming `services.crew.host`, `host-a` and `host-b`, on nix-darwin and on NixOS

### Requirement: Under crew, each account with a drive crew's settings set up names its state repository

With `services.boomdrive.enable` and crew's module on, evaluation SHALL fail where an account that names `control_plane = "crew"` and no `state_repository` holds a drive crew's settings set up, its words naming `services.boomdrive.accounts.<account>.state_repository` for each such account. An account none of whose drives crew's settings set up SHALL need none (records 0028 and 0032 as amended on 2026-11-18; core.19).

#### Scenario: An account under crew with no state repository

- **WHEN** `settings` names no `control_plane.crew`, `accounts` names the account `own`, naming `control_plane = "crew"` and no state repository, whose drive `home` keeps the owner `agentplot`'s `flume` and `sluice`, and crew's module is on with the host `host-a` and the drive `home`, whose `machine` `host-a` and `state` `example/state` crew's settings write
- **THEN** evaluation fails, naming `services.boomdrive.accounts.own.state_repository`, on nix-darwin and on NixOS

#### Scenario: An account whose drives crew's settings do not set up

- **WHEN** `settings` names no `control_plane.crew`, `accounts` names the account `own`, naming the state repository `example/state` and `control_plane = "crew"`, whose drive `home` keeps the owner `agentplot`'s `flume`, and the account `work`, naming `control_plane = "crew"` and no state repository, whose drive `field` keeps the owner `agentplot`'s `sluice`, and crew's module is on with the host `host-a`, the hosts `host-a` and `host-b`, and crew's own keys for the drive `home` alone
- **THEN** the system fails no assertion, crew's drives are `home` alone, `settings.control_plane.crew` is the host `host-a` with the one partition `home` at `example/state`, and Flume is given the streams `home` and `field`, on nix-darwin and on NixOS

### Requirement: Under crew, each drive of crew's is a drive of the accounts

With `services.boomdrive.enable`, an account naming `control_plane = "crew"` and crew's module on, evaluation SHALL fail where `services.crew.settings.drives` names a drive that no account of `services.boomdrive.accounts` names, its words naming each such drive and `services.boomdrive.accounts` (record 0032).

#### Scenario: A drive of crew's no account names

- **WHEN** `settings` names no `control_plane.crew`, `accounts` names the account `own`, naming the state repository `example/state` and `control_plane = "crew"`, whose drive `home` keeps the owner `agentplot`'s `flume` and `sluice`, and crew's module is on with the host `host-a`, crew's own keys for the drive `home`, and the drive `stray`, whose `machine` `host-a` and `state` `example/state` crew's settings write
- **THEN** evaluation fails, naming `stray` and `services.boomdrive.accounts`, on nix-darwin and on NixOS

### Requirement: The README names each drive's machine and its account's state repository once

The README's install with nix SHALL write each account's `state_repository` in `services.boomdrive.accounts`, and neither `state` nor `machine` in `services.crew.settings`. Its words SHALL say that, with crew's module on, the module gives each drive crew's settings set up its `machine` and its account's `state_repository`, and nothing of another drive, that an account needs one only for such a drive, and that a host writing either in crew's settings fails evaluation.

#### Scenario: The README's machine and state

- **WHEN** the README's install with nix is read
- **THEN** the nix block in it that names `services.crew` names `state_repository = "example/state"` before `services.crew = {`, and neither `state =` nor `machine =` after it, and its words name `services.boomdrive.accounts.<account>.state_repository`

### Requirement: The Boomdrive module's own timber option is gone

The modules SHALL hold no `services.boomdrive.timber.package`, since timber's own module installs timber: setting it SHALL fail evaluation, naming `services.timber.package` and `services.timber.enable`.

#### Scenario: The timber option is gone

- **WHEN** a system turns on `services.boomdrive` and sets `services.boomdrive.timber.package`
- **THEN** evaluation fails, naming `services.timber.package` and `services.timber.enable`, on nix-darwin and on NixOS

### Requirement: With the runner on and a collector named, the modules turn Flume's and sluice's telemetry on to it

With `services.boomdrive.enable` on and `services.boomdrive.claude-code.telemetry.collector` set, the modules SHALL give `services.flume.settings.telemetry` and `services.sluice.settings.telemetry` each `send = true` and `collector`, the host's collector with one trailing `/` dropped. Each key SHALL be given apart at the modules' default priority, and the modules SHALL give no other key of either tool's `telemetry`.

#### Scenario: The host's collector reaches Flume and sluice

- **WHEN** a system turns on `services.boomdrive` and names the collector `http://localhost:4318`
- **THEN** Flume's `settings.telemetry` and sluice's, each less its `null` keys, are each `{ send = true; collector = "http://localhost:4318"; }`, and the system fails no assertion, on nix-darwin and on NixOS

#### Scenario: A collector's trailing slash

- **WHEN** a system turns on `services.boomdrive` and names the collector `http://127.0.0.1:4318/`
- **THEN** Flume's and sluice's `settings.telemetry.collector` are each `http://127.0.0.1:4318`, on nix-darwin and on NixOS

### Requirement: Each tool keeps which of its signals it sends

The modules SHALL give neither Flume's nor sluice's `telemetry` its `traces`, `metrics`, `logs`, `service` or `attributes`, nor sluice's its `logs_tail_bytes`, whatever `services.boomdrive.claude-code.telemetry`'s `metrics`, `logs` and `traces` say. A key a host sets in a tool's own `telemetry` SHALL be kept beside the modules' keys, and a host's `send` there SHALL win.

#### Scenario: Each tool keeps its signals

- **WHEN** a system turns on `services.boomdrive`, names a collector with `traces` on and `logs` off, and sets `services.flume.settings.telemetry.traces = false` and `services.sluice.settings.telemetry.logs = "tail"`
- **THEN** Flume's `settings.telemetry`, less its `null` keys, is `send`, `collector` and `traces = false` alone, and sluice's is `send`, `collector` and `logs = "tail"` alone, on nix-darwin and on NixOS

#### Scenario: A host turns a tool's sending off

- **WHEN** a system turns on `services.boomdrive`, names a collector, and sets `services.sluice.settings.telemetry.send = false`
- **THEN** sluice's `settings.telemetry.send` is false, its `collector` is still the host's, Flume's `send` is true, and the system fails no assertion, on nix-darwin and on NixOS

### Requirement: No tool of the set sends to a collector other than the host's

Where the modules give the tools' telemetry, evaluation SHALL fail unless Flume's and sluice's `settings.telemetry.collector`, each with one trailing `/` dropped, is the host's collector with one trailing `/` dropped, whatever priority the host gives it. The failure SHALL name the tool's option and `services.boomdrive.claude-code.telemetry.collector`.

#### Scenario: The same collector named again

- **WHEN** a system turns on `services.boomdrive`, names the collector `http://localhost:4318`, and sets `services.flume.settings.telemetry.collector = "http://localhost:4318/"`
- **THEN** the system fails no assertion, on nix-darwin and on NixOS

#### Scenario: A collector apart from the host's

- **WHEN** a system turns on `services.boomdrive`, names the collector `http://localhost:4318`, and sets `services.flume.settings.telemetry.collector = "http://localhost:4317"`, and again with `services.sluice.settings.telemetry.collector` so set
- **THEN** evaluation fails, naming the tool's option and `services.boomdrive.claude-code.telemetry.collector`, on nix-darwin and on NixOS

#### Scenario: A forced collector apart from the host's

- **WHEN** a system turns on `services.boomdrive`, names the collector `http://localhost:4318`, and sets `services.sluice.settings.telemetry.collector = lib.mkForce "http://localhost:4317"`
- **THEN** evaluation fails, naming `services.sluice.settings.telemetry.collector` and `services.boomdrive.claude-code.telemetry.collector`, on nix-darwin and on NixOS

### Requirement: With no collector, or without the runner, the modules give no tool's telemetry

Where `services.boomdrive.claude-code.telemetry.collector` is `null`, or `services.boomdrive.enable` is off, the modules SHALL give no key of Flume's or sluice's `settings.telemetry`.

#### Scenario: No tool's telemetry without a collector

- **WHEN** a system turns on `services.boomdrive` and names no collector
- **THEN** Flume's and sluice's `settings.telemetry` are each `null`, on nix-darwin and on NixOS

#### Scenario: No tool's telemetry without the runner

- **WHEN** a system imports the set's modules, turns `services.flume` and `services.sluice` on, names a collector, and leaves `services.boomdrive.enable` off
- **THEN** Flume's and sluice's `settings.telemetry` are each `null`, on nix-darwin and on NixOS

### Requirement: The README says the collector is Flume's and sluice's too

The README's **Installing with nix** SHALL say that the collector the host names is Flume's and sluice's too, each turned on to send to it through `services.flume.settings.telemetry` and `services.sluice.settings.telemetry`. It SHALL say that which of its signals each tool sends stays that tool's own setting, that `send = false` there turns that tool's telemetry off, and that a tool's `collector` other than the host's fails evaluation.

#### Scenario: The README's collector

- **WHEN** the README's **Installing with nix** is read
- **THEN** it names `services.flume.settings.telemetry`, `services.sluice.settings.telemetry` and `send = false`, and says that a tool's collector other than the host's fails evaluation

### Requirement: A Mac's /bin/sh reads every script the modules and packages give it

Every script under `nix/modules` and `nix/packages`, which a Mac runs by its `/bin/sh`, `activate.sh`, which the nix-darwin module's activation runs as `/bin/sh activate.sh`, and `launcher.sh`, the launcher's script, run by its `#!/bin/sh`, SHALL be one macOS's `/bin/sh`, bash 3.2.57 in POSIX mode, reads. `nix:mac-sh` SHALL read each with that bash, as the tree pins it, on every host that runs it, and SHALL fail for a script it cannot read, naming the script and bash's words.

#### Scenario: Each script read by macOS's /bin/sh

- **WHEN** `nix:mac-sh` reads each script under `nix/modules` and `nix/packages` with bash 3.2.57 in POSIX mode and `-n`
- **THEN** each is read, none is run, and the task passes

#### Scenario: A script macOS's /bin/sh cannot read

- **WHEN** a script under `nix/modules` holds a `case` whose pattern's bare `)` stands inside `$( )`, as `activate.sh` did at `23e41810`
- **THEN** `nix:mac-sh` fails, naming the script and the line bash 3.2.57 names

### Requirement: Without the runner, the modules install only the tools the host turns on

A system that imports the platform's module and leaves `services.boomdrive` off SHALL get from the set only the tools it turns on, each by its own module's `enable` or by the Boomdrive module's switch for it, each as its `package`, and their herdr plugins. With none turned on, its system profile SHALL hold no package of the set's, and its activation SHALL run no step of the set's as a user.

#### Scenario: Nothing turned on

- **WHEN** a system imports the platform's module, leaves `services.boomdrive` off and turns on no tool, on nix-darwin with no primary user and on NixOS with no `services.boomdrive.user`
- **THEN** it evaluates, failing no assertion, its system profile holds no package of the set's, and its activation runs no step of the set's as a user, on nix-darwin and on NixOS

#### Scenario: Only the tools turned on

- **WHEN** a system leaves `services.boomdrive` off and turns on Flume's module and `services.boomdrive.herdr.enable`, with `services.boomdrive.user = "alice"` on NixOS
- **THEN** its system profile holds the set's `flume` and `herdr` and no other package of the set's, and its activation links the set's `flume-herdr-plugin` alone, on nix-darwin and on NixOS

#### Scenario: Every tool turned on without the runner

- **WHEN** a system leaves `services.boomdrive` off and turns on Flume's, sluice's, crew's, timber's and boom's modules and every switch of the Boomdrive module's, naming no package, with `services.boomdrive.user = "alice"` on NixOS
- **THEN** its system profile holds the set's `flume`, `sluice`, `crew`, `timber`, `boom`, `herdr`, `rex`, `ghostty`, `boomdrive-launcher`, `portless`, `worktrunk`, `pendingyou`, `plannotator` and `plannotator-tui`, each by the store path the set gives, and no `boomdrive`, on nix-darwin and on NixOS

### Requirement: herdr's plugins by default are those of the tools the set installs

`services.boomdrive.herdr.plugins` SHALL by default hold, in this order, the set's Flume, sluice and timber plugins, Pending You for Herdr and Annotate, each only where the set installs its tool: Flume's, sluice's or timber's module on, or `services.boomdrive.pendingyou.enable` or `services.boomdrive.plannotator-tui.enable` on, with that tool's package the set's own. A host's own list SHALL be linked as given.

#### Scenario: The runner's plugins

- **WHEN** a system turns on `services.boomdrive`, leaves crew off and names no package and no plugin
- **THEN** `services.boomdrive.herdr.plugins` is the set's `flume-herdr-plugin`, `sluice-herdr-plugin` and `timber-herdr-plugin`, on nix-darwin and on NixOS

#### Scenario: A host's own Flume

- **WHEN** a system turns on `services.boomdrive`, gives `services.flume.package` a package of the host's own and names no plugin
- **THEN** `services.boomdrive.herdr.plugins` is the set's `sluice-herdr-plugin` and `timber-herdr-plugin`, on nix-darwin and on NixOS

#### Scenario: Flume's module off

- **WHEN** a system turns on `services.boomdrive`, sets `services.flume.enable = false` and names no plugin
- **THEN** `services.boomdrive.herdr.plugins` is the set's `sluice-herdr-plugin` and `timber-herdr-plugin`, on nix-darwin and on NixOS

#### Scenario: The plugins of the tools turned on without the runner

- **WHEN** a system leaves `services.boomdrive` off and turns on sluice's module and `services.boomdrive.plannotator-tui.enable`, naming no plugin
- **THEN** `services.boomdrive.herdr.plugins` is the set's `sluice-herdr-plugin` and `plannotator-herdr-plugin`, on nix-darwin and on NixOS

#### Scenario: A host's own list

- **WHEN** a system turns on `services.boomdrive` and sets `services.boomdrive.herdr.plugins` to the set's `timber-herdr-plugin` alone, with `services.timber.package` a package of the host's own
- **THEN** its activation links the set's `timber-herdr-plugin` alone, on nix-darwin and on NixOS

### Requirement: The set's user links the plugins and writes Pending You's folder, with the runner or without

The steps that link herdr's plugins and write Pending You's folder SHALL run as the set's user: on nix-darwin `system.primaryUser`, under their home, and on NixOS `services.boomdrive.user`, in that user's activation alone. Without the runner, no other step of the set's SHALL run as that user, and no agent or unit SHALL be declared and no user linger. Where such a step runs and no user is named, evaluation SHALL fail, naming the option to set.

#### Scenario: The plugins linked without the runner on nix-darwin

- **WHEN** a nix-darwin system whose primary user is `alice`, at `/Users/alice`, leaves `services.boomdrive` off and turns on Flume's module and `services.boomdrive.herdr.enable`
- **THEN** its activation runs, as `alice` under `/Users/alice`, the step that links the set's `flume-herdr-plugin` with the set's herdr, runs no link of the runner's file, and declares no agent `boomdrive`

#### Scenario: The plugins linked without the runner on NixOS

- **WHEN** a NixOS system leaves `services.boomdrive` off, sets `services.boomdrive.user = "alice"`, and turns on Flume's module, with its user `alice`, and `services.boomdrive.herdr.enable`
- **THEN** `alice`'s user activation runs the step that links the set's `flume-herdr-plugin` with the set's herdr and no `keep`, another user's runs none, no user unit `boomdrive` is declared, and `alice` does not linger

#### Scenario: No primary user on nix-darwin

- **WHEN** a nix-darwin system with no primary user leaves `services.boomdrive` off and turns on Flume's module and `services.boomdrive.herdr.enable`
- **THEN** evaluation fails, naming `services.boomdrive.herdr.enable`

#### Scenario: No user on NixOS

- **WHEN** a NixOS system leaves `services.boomdrive` off, names no `services.boomdrive.user`, and turns on `services.boomdrive.herdr.enable` and Flume's module, with its user `alice`
- **THEN** evaluation fails, naming `services.boomdrive.user`

### Requirement: A label's `reserve` fails evaluation, naming `owed`

Evaluation SHALL fail where a drive's label sets `reserve`, Flume's word before `owed` (Flume record 0063), whether or not the runner is enabled, naming each such option and `owed`, and the module SHALL give Flume nothing of that label.

#### Scenario: A label's old word

- **WHEN** the drive `home` of the account `own` sets `stream.labels.review.reserve = 1`, with the runner enabled and again with it not enabled
- **THEN** evaluation fails, naming `accounts.own.drives.home.stream.labels.review.reserve` and saying to set `owed` in its place, on nix-darwin and on NixOS

### Requirement: With the runner and Flume, each activation installs the set's plugins into every Claude Code home of Flume's accounts

Where `services.boomdrive.enable` is on and `services.flume.enable` is on with a package, each activation SHALL run `activate.sh claude` once, as the runner's user, with `HOME` that user's home and `PATH` the service's profiles' folders, then `$HOME/.local/bin`, after Flume's own step, Pending You's folder and herdr's links. It SHALL be given the host's `flume`, a `jq`, the set's marketplace, Pending You's server's file or `-`, and the plugins to install, then `--` and those to remove.

#### Scenario: The step on nix-darwin

- **WHEN** a nix-darwin system whose primary user is `alice`, at `/Users/alice`, turns on `services.boomdrive` and `services.crew`
- **THEN** its activation runs, as `alice` with `HOME` `/Users/alice`, `activate.sh claude` with the set's Flume, `jq`, the set's marketplace and Pending You's server's file, after Flume's link of its file, Pending You's folder and herdr's links, each once

#### Scenario: The step on NixOS

- **WHEN** a NixOS system turns on `services.boomdrive` and `services.crew` for `alice`
- **THEN** `alice`'s user activation runs `activate.sh claude` after Pending You's folder and herdr's links and before `keep`, the runner's user activation depends on Flume's, and another user's runs no such step

#### Scenario: No step without the runner

- **WHEN** a system imports the platform's module, turns on `services.flume` and leaves `services.boomdrive` off
- **THEN** its activation runs no `activate.sh claude`, on nix-darwin and on NixOS

#### Scenario: No step without Flume's package

- **WHEN** a system turns on `services.boomdrive` and sets `services.flume.package` to `null`
- **THEN** its activation runs no `activate.sh claude`, on nix-darwin and on NixOS

### Requirement: The plugins installed are those of the tools the host installs

The step SHALL be given to install each plugin whose tool the host installs with a package: `flume` by Flume's module, `sluice` and `sluice-board` by sluice's, `crew` by crew's, `timber` by timber's, and `worktrunk`, `pendingyou` and `plannotator` by `services.boomdrive.worktrunk.enable`, `services.boomdrive.pendingyou.enable` and `services.boomdrive.plannotator.enable`. It SHALL be given to remove every other plugin the set's marketplace lists.

#### Scenario: Every plugin with the runner and crew

- **WHEN** a system turns on `services.boomdrive` and `services.crew` and sets no package `null`
- **THEN** the step installs `flume`, `sluice`, `sluice-board`, `crew`, `timber`, `worktrunk`, `pendingyou` and `plannotator`, and removes none, on nix-darwin and on NixOS

#### Scenario: No companions' plugins without crew

- **WHEN** a system turns on `services.boomdrive` and leaves `services.crew` off
- **THEN** the step installs `flume`, `sluice`, `sluice-board`, `timber` and `worktrunk`, removes `crew`, `pendingyou` and `plannotator`, and is given no server, on nix-darwin and on NixOS

#### Scenario: A tool turned off

- **WHEN** a system with the runner and crew sets `services.timber.enable` to `false`
- **THEN** the step removes `timber` and installs the other seven

### Requirement: The homes are each Claude Code account's home Flume's status gives, and the default home

The step SHALL read the homes from `<flume> --json status`: the `home` of each account of `.status.host.pools[].accounts[]` whose `program` is `claude` and which gives one, and Claude Code's default home, with `CLAUDE_CONFIG_DIR` unset. It SHALL install into each home once, the default home first, then the others in the order status gives them. It SHALL skip an account of another program. Where Flume's status cannot be read, it SHALL say so in one line and install into the default home alone.

#### Scenario: Two accounts and the default home

- **WHEN** status gives two `claude` accounts with homes `/scratch/a` and `/scratch/b`
- **THEN** the step runs Claude Code's commands with `CLAUDE_CONFIG_DIR` unset, then `/scratch/a`, then `/scratch/b`

#### Scenario: An account with no home

- **WHEN** status gives one `claude` account with no home and one with `/scratch/a`
- **THEN** the step installs into the default home once and into `/scratch/a`

#### Scenario: Two accounts sharing one home

- **WHEN** two `claude` accounts give the same home `/scratch/a`
- **THEN** the step installs into `/scratch/a` once

#### Scenario: An account of another program

- **WHEN** status gives an account whose `program` is not `claude`, with a home
- **THEN** the step runs no command in that home

#### Scenario: Flume's status cannot be read

- **WHEN** Flume exits other than 0
- **THEN** one line says Flume's status could not be read, and the step installs into the default home alone

### Requirement: In each home the step runs only Claude Code's own commands, for the set's marketplace

In each home, with `CLAUDE_CONFIG_DIR` set to it or unset for the default, the step SHALL run `claude plugin marketplace add <marketplace> --json` and `claude plugin list --json`. Then, each naming `<plugin>@boomdrive` with `--json`, it SHALL `install` each plugin to install the list lacks, `update --scope user` each it holds at another version than the marketplace's, and `uninstall` each to remove it holds. It runs no other `claude` command but Pending You's server's.

#### Scenario: A fresh home

- **WHEN** the step runs in a home whose list holds no plugin of `boomdrive`, with `flume` and `timber` to install
- **THEN** it runs the marketplace's add, the list, then the install of `flume@boomdrive` and of `timber@boomdrive`, and no update or uninstall

#### Scenario: Nothing differs

- **WHEN** the home's list holds `flume@boomdrive` and `timber@boomdrive`, each at the marketplace's version
- **THEN** it runs the marketplace's add and the list, and nothing else

#### Scenario: A new build of a plugin

- **WHEN** the home's list holds `timber@boomdrive` at `0.6.0` and the marketplace lists `timber` at `0.7.0`
- **THEN** it runs `claude plugin update timber@boomdrive --scope user --json`, and no install of it

#### Scenario: A plugin to remove

- **WHEN** `pendingyou` is to be removed and the home's list holds `pendingyou@boomdrive`
- **THEN** it runs `claude plugin uninstall pendingyou@boomdrive --json`, and no uninstall where the list does not hold it

#### Scenario: The home's own plugins

- **WHEN** the home's list holds `plannotator@plannotator` and `foo@other`
- **THEN** the step names neither in any command

### Requirement: Pending You's server is added where a home names none

Where the step is given Pending You's server's file, it SHALL run `claude mcp add-json --scope user pendingyou <json>` in each home whose own `.claude.json`, `$CLAUDE_CONFIG_DIR/.claude.json` or else `$HOME/.claude.json`, names no `mcpServers.pendingyou`. The JSON SHALL be the server Pending You's folder's `signin/.claude.json` names. The step SHALL never remove or rewrite a server.

#### Scenario: A home with no server

- **WHEN** the step is given the server and the home's `.claude.json` names no `pendingyou`
- **THEN** it runs `claude mcp add-json --scope user pendingyou` with the folder's server, after the plugins' commands

#### Scenario: A home that names one

- **WHEN** the home's `.claude.json` names `mcpServers.pendingyou`
- **THEN** it runs no `claude mcp` command there

#### Scenario: No server given

- **WHEN** the step is given `-` and the home's `.claude.json` names `pendingyou`
- **THEN** it runs no `claude mcp` command, and the server stays

#### Scenario: The server's file

- **WHEN** a system turns on `services.boomdrive` and `services.crew` for `alice`, at `/Users/alice`
- **THEN** the step's server file names `https://www.pendingyou.com/mcp` and the helper `/Users/alice/.config/pendingyou/bin/pendingyou-mcp-headers`, on nix-darwin and on NixOS

### Requirement: The step stops nothing

The step SHALL exit 0. Where it finds no `claude` on its `PATH`, it SHALL say so in one line and run nothing. Each command Claude Code refuses or fails SHALL be one line naming the home, the command and Claude Code's words, and the step SHALL go on with the next command. It SHALL say nothing where every command held.

#### Scenario: No Claude Code

- **WHEN** no `claude` is on the step's `PATH`
- **THEN** one line says so, no Flume or Claude Code command runs, and it exits 0

#### Scenario: A command refused

- **WHEN** Claude Code refuses `claude plugin install timber@boomdrive --json` in `/scratch/a` with the words `no such plugin`
- **THEN** one line names `/scratch/a`, the command and `no such plugin`, the step runs the commands after it, and exits 0

#### Scenario: Every command held

- **WHEN** every command answers ok
- **THEN** the step says nothing

### Requirement: Where Pending You's folder is written, the login environment puts its wake mod on CLAUDE_CODE_PLUGIN_DIRS

Where the modules write Pending You's folder, `environment.extraInit` SHALL hold the lines of `nix/modules/plugin-dirs.sh`, on nix-darwin and on NixOS. For a user whose `$HOME/.config/pendingyou/mod` is a folder, they SHALL put that folder on `CLAUDE_CODE_PLUGIN_DIRS`, ahead of the paths already there and once, and export it. For a user with no such folder, they SHALL leave the environment as it is. Where the folder is not written, `extraInit` SHALL hold none of them.

#### Scenario: A fresh environment

- **WHEN** the lines run with the folder there and `CLAUDE_CODE_PLUGIN_DIRS` unset
- **THEN** `CLAUDE_CODE_PLUGIN_DIRS` is `$HOME/.config/pendingyou/mod` and is exported

#### Scenario: A person's own value

- **WHEN** they run with `CLAUDE_CODE_PLUGIN_DIRS` `/scratch/own`
- **THEN** it is `$HOME/.config/pendingyou/mod:/scratch/own`

#### Scenario: Run twice

- **WHEN** they run again in the environment they made
- **THEN** `CLAUDE_CODE_PLUGIN_DIRS` is unchanged

#### Scenario: No folder

- **WHEN** they run in a home with no `.config/pendingyou/mod`
- **THEN** `CLAUDE_CODE_PLUGIN_DIRS` is as it was

#### Scenario: The lines with the folder

- **WHEN** a system turns on `services.boomdrive` and `services.crew`
- **THEN** its `environment.extraInit` holds the lines, on nix-darwin and on NixOS

#### Scenario: No lines without the folder

- **WHEN** a system turns on `services.boomdrive` and leaves `services.crew` off, or sets `services.boomdrive.pendingyou.package` to `null`
- **THEN** its `environment.extraInit` holds none of the lines

### Requirement: The modules install Rex, replaceable or dropped

`services.boomdrive.rex.enable` SHALL be `services.boomdrive.enable` by default, a host's own value winning. Where it is on, with the runner or without, the modules SHALL put `services.boomdrive.rex.package` in the system profile: the set's `rex` for the host's system by default, a host's own replacing it, and none for `null`. Where it is off, they SHALL install no Rex. They SHALL name Rex in no setting of Flume's, and no step, unit, daemon or agent of theirs SHALL run Rex.

#### Scenario: Rex with the runner

- **WHEN** a system turns on `services.boomdrive` and names no Rex
- **THEN** the system profile holds the set's `rex`, and Flume's `host.multiplexer` is still `herdr`, on nix-darwin and on NixOS

#### Scenario: A host's own Rex

- **WHEN** `services.boomdrive.rex.package` is a package of the host's own
- **THEN** the system profile holds it and not the set's Rex, on nix-darwin and on NixOS

#### Scenario: No Rex of the set's

- **WHEN** `services.boomdrive.rex.package` is `null`
- **THEN** the system evaluates and its profile holds no Rex of the set's, on nix-darwin and on NixOS

#### Scenario: No Rex without the runner

- **WHEN** a system imports the platform's module, leaves `services.boomdrive` off and does not turn Rex on
- **THEN** its system profile holds no Rex of the set's, on nix-darwin and on NixOS

#### Scenario: Rex without the runner

- **WHEN** a system leaves `services.boomdrive` off and turns on `services.boomdrive.rex.enable`
- **THEN** its system profile holds the set's `rex`, on nix-darwin and on NixOS

#### Scenario: No Rex server of the modules'

- **WHEN** a system turns on `services.boomdrive` and names no Rex
- **THEN** no launchd daemon or agent, no systemd unit and no activation step of the system names the set's Rex, on nix-darwin and on NixOS

### Requirement: The modules install millpond by its own switch, replaceable or dropped

Wherever `services.boomdrive.millpond.enable` is on, by default where `services.boomdrive.enable` is, with the runner or without, the modules SHALL install `services.boomdrive.millpond.package`, the set's millpond by default, in the system profile. A host's own package SHALL replace it, and `null`, or the switch off, SHALL install none, write no millpond configuration and name no inbox to the runner (record 0033; record 0023 as amended on 2026-11-18; core.63).

#### Scenario: The set's millpond

- **WHEN** a system turns on `services.boomdrive` and names no millpond
- **THEN** the set's millpond is in its system packages, on nix-darwin and on NixOS

#### Scenario: No millpond

- **WHEN** a system sets `services.boomdrive.millpond.package = null` and names inboxes
- **THEN** no millpond is installed, no configuration of millpond's is rendered, and the runner's file names no `inboxes`

#### Scenario: millpond without the runner

- **WHEN** a system leaves `services.boomdrive` off and names inboxes, first leaving `services.boomdrive.millpond.enable` as it is, then turning it on, with `services.boomdrive.user = "alice"` on NixOS
- **THEN** the first installs no millpond and renders no configuration of millpond's; the second installs the set's millpond, renders its configuration and links it as the set's user, failing no assertion, on nix-darwin and on NixOS

#### Scenario: millpond's switch off with the runner

- **WHEN** a system turns on `services.boomdrive`, sets `services.boomdrive.millpond.enable = false` and names inboxes
- **THEN** no millpond is installed, and no configuration of millpond's is rendered or linked

### Requirement: The modules write millpond's host configuration and the runner's inboxes from one place

With millpond's switch on and its package, and `services.boomdrive.millpond.settings.inbox` naming any inbox, the modules SHALL render millpond's host configuration from `services.boomdrive.millpond.settings` at evaluation, each key as millpond names it, link it at each activation at `~/.config/millpond/config.toml`, and give the runner's file `inboxes`, the inboxes' names in order, a host's own `inboxes` winning. With no inbox, they SHALL render and link nothing of millpond's (record 0033).

#### Scenario: Two inboxes

- **WHEN** a system names the inboxes `home`, of `boomdrivedev/strategy`, and `work`, of `/Users/alice/Code/work` on the branch `signals`, with the host `deneb` and a secrets folder
- **THEN** millpond's configuration renders the host, the secrets folder and both inboxes, `home` on the branch `inbox`; the activation links it at millpond's own path; and the runner's file says `inboxes = ["home", "work"]`, on nix-darwin and on NixOS

#### Scenario: No inbox

- **WHEN** a system turns on the runner and names no inbox
- **THEN** no configuration of millpond's is rendered or linked, and the runner's file names no `inboxes`

### Requirement: An inbox named twice or secrets in the store fail evaluation

An inbox `services.boomdrive.millpond.settings.inbox` names more than once, or a `secrets` folder in the Nix store, SHALL fail evaluation, naming it (record 0033; core.4).

#### Scenario: An inbox named twice

- **WHEN** a system names the inbox `home` twice
- **THEN** its evaluation fails, saying an inbox is named more than once

### Requirement: Each account's control plane is written into its account

`services.boomdrive.accounts.<account>.control_plane` SHALL be `null`, `"crew"` or `"hosted"`, `null` where unset, and SHALL be written as the account's `control_plane` where it is not `null`. `settings.control_plane.type` SHALL fail evaluation, naming `services.boomdrive.accounts.<account>.control_plane` (record 0054).

#### Scenario: An account's plane written

- **WHEN** the account `own` names `control_plane = "crew"` and the account `cloud` names `control_plane = "hosted"`
- **THEN** the file's `[accounts.own]` says `control_plane = "crew"` and its `[accounts.cloud]` says `control_plane = "hosted"`, on nix-darwin and on NixOS

#### Scenario: A type of before

- **WHEN** `settings` names `control_plane.type = "crew"`
- **THEN** evaluation fails, naming `services.boomdrive.accounts.<account>.control_plane`, on nix-darwin and on NixOS

### Requirement: Flume's resident runs with the runner

Where the modules install Flume's package with the runner, Flume's own module SHALL run `flume host`, Flume's resident, as the user's service: the launchd agent `flume-host` on nix-darwin and the user unit `flume-host` on NixOS. The Boomdrive module SHALL declare no service of Flume's of its own, and SHALL run no settle (core.13, core.46; `one-resident-per-tool`).

#### Scenario: Flume's resident on nix-darwin

- **WHEN** a nix-darwin system turns on `services.boomdrive` and sets no option of Flume's
- **THEN** its launchd user agent `flume-host` runs the set's Flume's `flume host`, and no job of the system runs `flume settle`

#### Scenario: Flume's resident on NixOS

- **WHEN** a NixOS system turns on `services.boomdrive` and sets no option of Flume's
- **THEN** its systemd user service `flume-host` runs the set's Flume's `flume host`, and no unit of the system runs `flume settle`

### Requirement: The modules install boom by its own switch, replaceable or dropped

boom's own module SHALL install boom and load its plugin only where the host sets `services.boom.enable`, with the runner or without. The runner's switch SHALL NOT turn it on. The modules SHALL set `services.boom.package` and `services.boom.plugin` to the set's `boom` and `boom-claude-plugin` by default, a host's own value winning and `null` installing none. The Boomdrive module SHALL write no file of boom's.

#### Scenario: No boom with the runner alone

- **WHEN** a system turns on `services.boomdrive` and sets no option of boom's
- **THEN** `services.boom.enable` is false, its system profile holds no set's `boom` and no `share/boom`, and its `environment.extraInit` names no folder of boom's, on nix-darwin and on NixOS

#### Scenario: boom's package and plugin are the set's

- **WHEN** a system imports the platform's module and names no package or plugin of boom's, with the runner and again without it
- **THEN** `services.boom.package` is the set's `boom` and `services.boom.plugin` the set's `boom-claude-plugin`, each by the store path the set gives, on nix-darwin and on NixOS

#### Scenario: boom turned on with the runner

- **WHEN** a system turns on `services.boomdrive` and `services.boom`
- **THEN** it fails no assertion, its system profile holds the set's `boom` and the set's `boom-claude-plugin` at `share/boom/claude-code`, and its `environment.extraInit` puts `/run/current-system/sw/share/boom/claude-code` on `CLAUDE_CODE_PLUGIN_DIRS`, on nix-darwin and on NixOS

#### Scenario: boom turned on without the runner

- **WHEN** a system leaves `services.boomdrive` off and turns on `services.boom` alone, on nix-darwin with no primary user and on NixOS with no `services.boomdrive.user`
- **THEN** it fails no assertion, its system profile holds the set's `boom` and its plugin's link and no other package of the set's, and its activation runs no step of the set's as a user, on nix-darwin and on NixOS

#### Scenario: A host's own boom

- **WHEN** a system turns on `services.boom` and gives `services.boom.package` and `services.boom.plugin` a boom and a plugin of the host's own, of one version
- **THEN** its system profile holds them and neither the set's `boom` nor the set's `boom-claude-plugin`, on nix-darwin and on NixOS

#### Scenario: No boom of the set's

- **WHEN** a system turns on `services.boom` and sets `services.boom.package` to `null`
- **THEN** it evaluates, its system profile holds no `boom`, and it still holds the set's `boom-claude-plugin` at `share/boom/claude-code`, on nix-darwin and on NixOS

#### Scenario: No plugin of boom's

- **WHEN** a system turns on `services.boom` and sets `services.boom.plugin` to `null`
- **THEN** its system profile holds the set's `boom` and no `share/boom`, and its `environment.extraInit` names no folder of boom's, on nix-darwin and on NixOS

### Requirement: The Claude Code step leaves boom's plugin to boom's module

Where the runner and Flume are on, the activation's Claude Code step SHALL be given no plugin of boom's to install or to remove, whether `services.boom.enable` is on or off. boom's own module alone SHALL load boom's plugin, so Claude Code loads it once in each session.

#### Scenario: boom turned on with the runner and crew

- **WHEN** a system turns on `services.boomdrive`, `services.crew` and `services.boom`, and sets no package `null`
- **THEN** the step installs `flume`, `sluice`, `sluice-board`, `crew`, `timber`, `worktrunk`, `pendingyou` and `plannotator`, removes none, and names no plugin of boom's, on nix-darwin and on NixOS

### Requirement: The runner's switch keeps sluice's daemon running

With `services.boomdrive.enable`, the modules SHALL set `services.sluice.daemon.enable` true by default, a host's own value winning, so sluice's own module keeps `sluice daemon` running for the user who runs sluice (Boom: `the-service-manager-starts-each-resident`). Without the runner, they SHALL leave it to the host.

#### Scenario: sluice's daemon kept with the runner

- **WHEN** a system turns on `services.boomdrive` and sets no option of sluice's
- **THEN** `services.sluice.daemon.enable` is true, sluice's settings say `[daemon] managed = true`, nix-darwin's system declares the launchd user agent `sluice`, whose program runs `sluice daemon`, and NixOS's the systemd user service `sluice` for `alice`, who lingers

#### Scenario: A host that keeps sluice's daemon off

- **WHEN** a system turns on `services.boomdrive` and sets `services.sluice.daemon.enable = false`
- **THEN** `services.sluice.daemon.enable` is false, sluice's module is on, and the system declares no service of sluice's daemon, on nix-darwin and on NixOS

#### Scenario: sluice's daemon without the runner

- **WHEN** a system leaves `services.boomdrive` off and turns on sluice's module, naming no option of its daemon
- **THEN** `services.sluice.daemon.enable` is false and the system declares no service of sluice's daemon, on nix-darwin and on NixOS

### Requirement: The runner's switch keeps the host's check caches

`services.boomdrive.caches.enable` SHALL be true by default where `services.boomdrive.enable` is on and sluice's module is on with a package, a host's own value winning. Without the runner, or without sluice's module or its package, it SHALL be false by default (Boom: `a-places-checks-share-the-hosts-caches-with-the-merge-queue`).

#### Scenario: The caches kept with the runner

- **WHEN** a system turns on `services.boomdrive` and sets no option of `services.boomdrive.caches`
- **THEN** `services.boomdrive.caches.enable` is true, on nix-darwin and on NixOS

#### Scenario: A host that keeps its caches its own

- **WHEN** a system turns on `services.boomdrive` and sets `services.boomdrive.caches.enable = false`
- **THEN** `services.boomdrive.caches.enable` is false, on nix-darwin and on NixOS

#### Scenario: No caches without the runner or sluice

- **WHEN** a system leaves `services.boomdrive` off and turns on sluice's module, or turns on `services.boomdrive` and sets `services.sluice.package = null`
- **THEN** `services.boomdrive.caches.enable` is false, on nix-darwin and on NixOS

### Requirement: The caches' folder is under the set's user's home

`services.boomdrive.caches.dir` SHALL be `<home>/Library/Caches/boomdrive` on nix-darwin and `<home>/.cache/boomdrive` on NixOS by default, `<home>` the set's user's home. The compiler cache SHALL be `<dir>/sccache`, the queue's server's socket `<dir>/sccache-queue.sock` and the places' server's socket `<dir>/sccache-places.sock`. A `dir` that is not absolute, or a socket's path longer than 103 bytes, SHALL fail evaluation, naming `services.boomdrive.caches.dir`.

#### Scenario: The folder on nix-darwin

- **WHEN** a nix-darwin system whose primary user is `alice`, at home in `/Users/alice`, turns on `services.boomdrive`
- **THEN** `services.boomdrive.caches.dir` is `/Users/alice/Library/Caches/boomdrive`

#### Scenario: The folder on NixOS

- **WHEN** a NixOS system whose `services.boomdrive.user` is `alice`, at home in `/home/alice`, turns on `services.boomdrive`
- **THEN** `services.boomdrive.caches.dir` is `/home/alice/.cache/boomdrive`

#### Scenario: A folder too deep for a socket

- **WHEN** a system turns the caches on with a `dir` whose places' socket path is 104 bytes or longer, or with the `dir` `caches/boomdrive`
- **THEN** evaluation fails, naming `services.boomdrive.caches.dir`, on nix-darwin and on NixOS

### Requirement: The service manager runs the queue's compiler cache server

With the caches on, the modules SHALL run the sccache of `services.boomdrive.caches.sccache.package`, the system's `pkgs.sccache` by default, as a server in the foreground of a job kept alive by the service manager, as the set's user: the launchd user agent `boomdrive-sccache-queue` on nix-darwin and the systemd user service `boomdrive-sccache-queue` on NixOS. The server SHALL read and write the compiler cache, on the queue's socket, and never stop for idling.

#### Scenario: The queue's server on nix-darwin

- **WHEN** a nix-darwin system turns the caches on
- **THEN** it declares the launchd user agent `boomdrive-sccache-queue`, kept alive and run at load, whose program runs the package's `sccache` with `SCCACHE_START_SERVER` and `SCCACHE_NO_DAEMON` `1`, `SCCACHE_DIR` the compiler cache, `SCCACHE_SERVER_UDS` the queue's socket, `SCCACHE_LOCAL_RW_MODE` `READ_WRITE`, `SCCACHE_CACHE_SIZE` `services.boomdrive.caches.sccache.size`, `20G` by default, and `SCCACHE_IDLE_TIMEOUT` `0`

#### Scenario: The queue's server on NixOS

- **WHEN** a NixOS system turns the caches on, its `services.boomdrive.user` `alice`
- **THEN** it declares the systemd user service `boomdrive-sccache-queue`, wanted by `default.target`, for `alice` alone, restarted always, with the same program and environment

### Requirement: The service manager runs the places' read-only compiler cache server

With the caches on, the modules SHALL run a second sccache server the same way, `boomdrive-sccache-places`, over the same compiler cache on the places' socket, which only reads the cache and writes nothing to it. Its size SHALL be twice `services.boomdrive.caches.sccache.size`, so its listing of the compiler cache removes no entry that the queue's server keeps.

#### Scenario: The places' server

- **WHEN** a system turns the caches on
- **THEN** it declares the launchd user agent `boomdrive-sccache-places` on nix-darwin and the systemd user service `boomdrive-sccache-places` on NixOS, each running the package's `sccache` with `SCCACHE_START_SERVER` and `SCCACHE_NO_DAEMON` `1`, `SCCACHE_DIR` the compiler cache, `SCCACHE_SERVER_UDS` the places' socket, `SCCACHE_LOCAL_RW_MODE` `READ_ONLY`, `SCCACHE_IDLE_TIMEOUT` `0` and `SCCACHE_CACHE_SIZE` `40G`, twice the default size

### Requirement: Every run of sluice writes the host's check caches

With the caches on, `services.sluice.settings.caches` SHALL hold the set's compiler cache entry and its moon cache entry beside each entry the host gives, so every run of sluice, a candidate's or a session's, reads and writes both caches.

#### Scenario: The compiler cache's entry

- **WHEN** a system turns the caches on
- **THEN** sluice's caches hold an entry whose `dir` is the compiler cache, whose `socket` is the queue's socket, and whose `env` is `RUSTC_WRAPPER`, the package's `sccache`, `SCCACHE_DIR`, the compiler cache, `SCCACHE_SERVER_UDS`, the queue's socket, and `SCCACHE_LOCAL_RW_MODE`, `READ_WRITE`, and no other key, on nix-darwin and on NixOS

#### Scenario: moon's cache's entry

- **WHEN** a system turns the caches on, the set's user's home `/home/alice`
- **THEN** sluice's caches hold an entry whose `dir` is `/home/alice/.moon/cache/shared`, with no `socket`, and whose `env` is `MOON_CACHE_SHARED_WORKTREE_CACHE`, `true`, and `MOON_CACHE`, `read-write`, and no other key

#### Scenario: A host's other caches beside the set's

- **WHEN** a system turns the caches on and gives sluice's caches an entry whose `dir` is `/home/alice/.cargo` and whose `env` is empty
- **THEN** sluice's caches hold that entry and both of the set's, on nix-darwin and on NixOS

### Requirement: A host's own entry for the set's caches fails evaluation

With the caches on, an entry of `services.sluice.settings.caches` other than the set's two whose `env` names `RUSTC_WRAPPER`, `SCCACHE_DIR`, `SCCACHE_SERVER_UDS`, `SCCACHE_LOCAL_RW_MODE`, `MOON_CACHE` or `MOON_CACHE_SHARED_WORKTREE_CACHE` SHALL fail evaluation, naming the variable and `services.boomdrive.caches.enable`.

#### Scenario: A host's own compiler cache

- **WHEN** a system turns the caches on and gives sluice's caches an entry whose `env` sets `RUSTC_WRAPPER`
- **THEN** evaluation fails, naming `RUSTC_WRAPPER` and `services.boomdrive.caches.enable`, on nix-darwin and on NixOS

#### Scenario: A host's own moon cache

- **WHEN** a system turns the caches on and gives sluice's caches an entry whose `env` sets `MOON_CACHE_SHARED_WORKTREE_CACHE`
- **THEN** evaluation fails, naming `MOON_CACHE_SHARED_WORKTREE_CACHE` and `services.boomdrive.caches.enable`

#### Scenario: The host's own caches with the switch off

- **WHEN** a system turns on `services.boomdrive`, sets `services.boomdrive.caches.enable = false`, and gives sluice's caches an entry whose `env` sets `RUSTC_WRAPPER`
- **THEN** the system evaluates, and sluice's caches hold that entry alone

### Requirement: Every login of the set's user reads the check caches and writes none

With the caches on, the modules SHALL put lines in `environment.extraInit` that, in a login shell whose `HOME` is the set's user's home, export `MOON_CACHE_SHARED_WORKTREE_CACHE=true` and `MOON_CACHE=read`, and, where the places' socket is a socket, `RUSTC_WRAPPER` the places' wrapper of the package's `sccache`, `SCCACHE_DIR` the compiler cache, `SCCACHE_SERVER_UDS` the places' socket and `SCCACHE_LOCAL_RW_MODE=READ_ONLY`. A shell of another `HOME` SHALL keep its environment.

#### Scenario: The lines in every login

- **WHEN** a system turns the caches on
- **THEN** its `environment.extraInit` holds the lines, with the set's user's home, rustc's wrapper `boomdrive-sccache-places`, the compiler cache and the places' socket, and the wrapper is a `/bin/sh` script that ends `exec <flock> -s -o <dir>/sccache-places.lock <the package's sccache> "$@"`, so it runs `sccache` holding the places' lock shared and closes the lock's descriptor in `sccache`, on nix-darwin and on NixOS

#### Scenario: The set's user, its places' server answering

- **WHEN** the lines run under `sh` with `HOME` the set's user's home and a socket at the places' socket's path
- **THEN** they export `MOON_CACHE_SHARED_WORKTREE_CACHE` `true`, `MOON_CACHE` `read`, `RUSTC_WRAPPER` rustc's wrapper, `SCCACHE_DIR`, `SCCACHE_SERVER_UDS` the places' socket and `SCCACHE_LOCAL_RW_MODE` `READ_ONLY`

#### Scenario: The set's user, no places' server

- **WHEN** the lines run under `sh` with `HOME` the set's user's home and nothing at the places' socket's path
- **THEN** they export `MOON_CACHE_SHARED_WORKTREE_CACHE` and `MOON_CACHE` alone, and leave `RUSTC_WRAPPER` and every `SCCACHE_` variable as they were

#### Scenario: Another user

- **WHEN** the lines run under `sh` with another `HOME`
- **THEN** they leave every variable as it was

### Requirement: With the caches off, the set keeps none of them

With `services.boomdrive.caches.enable` off, the modules SHALL declare no job of a compiler cache server or of the places' server's refresh, give sluice's caches no entry of their own, and put no line of the caches in `environment.extraInit`.

#### Scenario: The caches off

- **WHEN** a system turns on `services.boomdrive` and sets `services.boomdrive.caches.enable = false`
- **THEN** it declares no launchd user agent and no systemd user service named `boomdrive-sccache-queue`, `boomdrive-sccache-places` or `boomdrive-sccache-places-refresh`, and no systemd user timer named `boomdrive-sccache-places-refresh`, sluice's caches hold no entry of the set's, and its `environment.extraInit` names no `SCCACHE_` or `MOON_CACHE` variable, on nix-darwin and on NixOS

### Requirement: The README's example of the caches is a file a case evaluates

The README's **Installing with nix** SHALL show the caches' options by its own copy of `nix/tests/examples/caches.nix`, a host's configuration that keeps the set's caches with a larger compiler cache and keeps one cache of its own beside them, and a case SHALL evaluate that file on each platform.

#### Scenario: The example evaluates

- **WHEN** a system imports `nix/tests/examples/caches.nix` beside the set's modules, on nix-darwin and on NixOS
- **THEN** it evaluates with the caches on, the queue's server's `SCCACHE_CACHE_SIZE` the example's size, the places' server's twice it, and sluice's caches holding the example's own entry and both of the set's

### Requirement: A drive's cloud id is written to the runner's file where the host sets it

`services.boomdrive.accounts.<account>.drives.<drive>.cloud_id` SHALL be written as the drive's `cloud_id` in the runner's file where the host sets it, and SHALL be absent from the drive's table where it is unset. A `cloud_id` that is not a string, or is empty, SHALL fail evaluation (`a-launch-goes-to-the-cloud-drive-its-repositorys-drive-names`).

#### Scenario: A drive with its cloud id beside a drive with none

- **WHEN** `accounts` names the account `own`, whose drive `home` keeps the owner `agentplot`'s `flume` and sets `cloud_id = "drv-a"`, and whose drive `garden` keeps the owner `example`'s `crew` and sets no `cloud_id`
- **THEN** the file is `nix/tests/files/cloud.toml`, byte for byte: `[accounts.own.drives.home]` holds `cloud_id = "drv-a"` and its repositories, and `[accounts.own.drives.garden]` holds its repositories alone

#### Scenario: A cloud id of nothing

- **WHEN** the drive `home` of the account `own` sets `cloud_id = ""`
- **THEN** evaluation fails, and no file is rendered

#### Scenario: The runner reads the cloud id

- **WHEN** the runner reads `nix/tests/files/cloud.toml`
- **THEN** it reads it, refusing no key, with the drive `home` naming the cloud drive `drv-a` and the drive `garden` naming none

### Requirement: The places' server starts again when no compile runs through it

With the caches on, the modules SHALL run the places' server's refresh, `boomdrive-sccache-places-refresh`, every 300 seconds, never twice at once. Once no compile holds the places' lock, the refresh SHALL hold it exclusive while it stops the places' server with `--stop-server`, until a server answers on the places' socket again or a minute has passed. It SHALL stop no other server.

#### Scenario: The places' server's refresh

- **WHEN** a system turns the caches on
- **THEN** it declares, on nix-darwin, the launchd user agent `boomdrive-sccache-places-refresh`, started every 300 seconds, neither kept alive nor run at load, whose program waits for `/nix/store` and runs `nix/modules/caches-refresh.sh` by `/bin/sh` with flock, the package's `sccache`, socat, the places' lock and the places' socket; and, on NixOS, the systemd user service `boomdrive-sccache-places-refresh` of type `oneshot`, for the set's user alone, wanted by nothing, running the same, with the systemd user timer `boomdrive-sccache-places-refresh`, wanted by `timers.target`, for the set's user alone, every `300s`

#### Scenario: The refresh waits for each compile through the places' server

- **WHEN** the refresh runs while a compile holds the places' lock shared
- **THEN** it stops no server while the compile holds it, and once the compile lets it go, stops the server on the places' socket and tries the socket, holding the lock exclusive each time, and ends with the lock free

#### Scenario: The refresh holds the lock until a server answers again

- **WHEN** the refresh runs and a server answers on the places' socket only at its third try
- **THEN** it stops the server on the places' socket and tries the socket three times, holding the lock exclusive each time, and ends with the lock free

#### Scenario: The refresh with no places' server

- **WHEN** the refresh runs and no server answers its stop
- **THEN** it says that no server answers on the places' socket, tries no socket, and ends with the lock free
