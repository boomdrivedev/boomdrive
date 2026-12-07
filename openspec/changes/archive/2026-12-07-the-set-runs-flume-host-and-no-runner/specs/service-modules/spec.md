## ADDED Requirements

### Requirement: The modules run no runner

The modules SHALL install no runner and declare no service, file or option of the runner's: no `services.boomdrive.package`, `accounts`, `settings`, `logFile`, `dataDir` or `cloneDirs`, no launchd agent or systemd user unit `boomdrive`, and no link at the runner's own path (a-host-has-no-runner). A host that sets one of those options SHALL fail evaluation, since the option does not exist.

#### Scenario: The set's switch alone

- **WHEN** a system turns on `services.boomdrive` and sets no other option
- **THEN** its system profile holds no `boomdrive`, it declares no launchd user agent and no systemd user service `boomdrive`, and no activation step links `~/.config/boomdrive/config.toml`, on nix-darwin and on NixOS

#### Scenario: An option of the runner's

- **WHEN** a system turns on `services.boomdrive` and sets `services.boomdrive.accounts`, and again `services.boomdrive.settings`
- **THEN** evaluation fails, naming that option, on nix-darwin and on NixOS

### Requirement: The modules install nothing of crew's

The modules SHALL import no module of crew's, install no crew, Pending You, Plannotator, plannotator-tui or portless, and declare no source of crew's to Flume (a-host-that-runs-crew-takes-the-boomdrive-crew-flake). Their own options SHALL hold no switch of crew's companions or of portless, so a host that sets one fails evaluation.

#### Scenario: Every switch on

- **WHEN** a system turns on `services.boomdrive` and every switch of the Boomdrive module's
- **THEN** it declares no `services.crew`, its system profile holds no `crew`, `pendingyou`, `pendingyou-signin`, `plannotator`, `plannotator-tui` or `portless`, and `services.flume.sources` names no `crew`, on nix-darwin and on NixOS

#### Scenario: A companion's switch

- **WHEN** a system sets `services.boomdrive.pendingyou.enable`, and again `services.boomdrive.portless.enable`
- **THEN** evaluation fails, naming that option, on nix-darwin and on NixOS

### Requirement: On NixOS the set's user lingers with the set's switch

With `services.boomdrive.enable`, the NixOS module SHALL make `services.boomdrive.user` linger, so that user's manager starts at boot and runs the user units of `flume host` and of sluice's daemon with no login. Without the set's switch, the Boomdrive module SHALL make no user linger.

#### Scenario: The set's user lingers

- **WHEN** a NixOS system turns on `services.boomdrive` for `alice`
- **THEN** `users.users.alice.linger` is true, and the system declares the user services `flume-host` and `sluice`

#### Scenario: No lingering without the set's switch

- **WHEN** a NixOS system leaves `services.boomdrive` off, sets `services.boomdrive.user = "alice"`, and turns on Flume's module and `services.boomdrive.herdr.enable`
- **THEN** `users.users.alice.linger` is not true

### Requirement: The service manager ticks each inbox millpond's configuration names

With millpond's switch on, its package, and an inbox named, the modules SHALL declare one job of the set's user, `boomdrive-millpond-tick`, which the service manager starts every 60 seconds and never twice at once: a launchd user agent on nix-darwin, a oneshot user service with a user timer on NixOS. Each start SHALL run `millpond tick --inbox <name> --json` once for each inbox, in order (the-service-manager-ticks-millpond).

#### Scenario: The tick on nix-darwin

- **WHEN** a nix-darwin system turns on `services.boomdrive` and names the inboxes `home` and `work`
- **THEN** it declares the launchd user agent `boomdrive-millpond-tick`, started every 60 seconds, neither kept alive nor run at load, whose program waits for `/nix/store` and ticks `home`, then `work`, with the installed millpond

#### Scenario: The tick on NixOS

- **WHEN** a NixOS system turns on `services.boomdrive` for `alice` and names the inboxes `home` and `work`
- **THEN** it declares the systemd user service `boomdrive-millpond-tick` of type `oneshot`, for `alice` alone, ticking `home`, then `work`, and the user timer `boomdrive-millpond-tick`, wanted by `timers.target`, for `alice` alone, every `60s`

#### Scenario: No inbox, no tick

- **WHEN** a system turns on `services.boomdrive` and names no inbox, or sets `services.boomdrive.millpond.enable = false` and names inboxes
- **THEN** it declares no job `boomdrive-millpond-tick`, on nix-darwin and on NixOS

### Requirement: A tick refused stops no other tick

Each tick that millpond refuses, or that gives no answer, SHALL be said in one line naming the inbox and millpond's words, and SHALL stop no tick after it. The job SHALL exit 0. It SHALL read nothing of a tick's answer but its exit.

#### Scenario: The first inbox's tick refused

- **WHEN** the job runs for the inboxes `home` and `work`, and millpond exits 1 for `home`, saying `no such inbox`
- **THEN** one line names `home` and `no such inbox`, `work` is ticked after it, and the job exits 0

#### Scenario: Every tick held

- **WHEN** millpond exits 0 for each inbox
- **THEN** the job says nothing and exits 0

### Requirement: The launcher is the set's own

With `services.boomdrive.launcher.enable` on and its package not given, the modules SHALL install the set's own `boomdrive-launcher`, with the one entry `Default stream`. They SHALL make no entry of their own. A host SHALL make its own entries by the launcher's override, given as `services.boomdrive.launcher.package`.

#### Scenario: The set's launcher

- **WHEN** a system turns on `services.boomdrive` and names no launcher
- **THEN** the installed launcher is the set's `boomdrive-launcher`'s store path, on nix-darwin and on NixOS

#### Scenario: A host's own entries

- **WHEN** `services.boomdrive.launcher.package` is the set's launcher made by its override for the entry `home`
- **THEN** the system profile holds that package as given, on nix-darwin and on NixOS

### Requirement: Each tool's package is the set's unless the host gives one of its own

The modules SHALL set `services.flume.package`, `services.sluice.package` and `services.timber.package` to the set's package of that tool for the host's system by default, whether or not the set's switch is on. A host's own value SHALL win, and SHALL change nothing of the tool's file.

#### Scenario: The set's packages

- **WHEN** a system turns on `services.boomdrive`, naming no tool's package
- **THEN** the system profile holds the set's `flume`, `sluice` and `timber`, and no `boomdrive`, on nix-darwin and on NixOS

#### Scenario: A host's own Flume

- **WHEN** `services.flume.package` is a package of the host's own
- **THEN** the system profile holds it and not the set's Flume, and Flume's activation links the same file it links with the set's

#### Scenario: No sluice of the set's

- **WHEN** `services.sluice.package` is `null`
- **THEN** the system profile holds no sluice of the set's, and sluice's file is still linked

### Requirement: The modules link the set's herdr plugins by herdr's own command

Wherever `services.boomdrive.herdr.enable` is on, with the set's switch or without, each activation SHALL run, as the set's user, the installed herdr's own `herdr plugin link <plugin>` for each package of `services.boomdrive.herdr.plugins`, in order, with no `HERDR_*` variable of the caller's. The modules SHALL write no file of herdr's. With herdr off, no herdr package or no plugin, none SHALL be linked.

#### Scenario: The plugins linked on nix-darwin

- **WHEN** a nix-darwin system whose primary user is `alice` turns on `services.boomdrive`
- **THEN** its activation runs, as `alice`, the step that links the set's `flume-herdr-plugin`, `sluice-herdr-plugin` and `timber-herdr-plugin` with the set's herdr

#### Scenario: The plugins linked on NixOS

- **WHEN** a NixOS system turns on `services.boomdrive` for `alice`
- **THEN** `alice`'s user activation runs the step that links the set's `flume-herdr-plugin`, `sluice-herdr-plugin` and `timber-herdr-plugin` with the set's herdr, and another user's runs none

#### Scenario: Each plugin linked

- **WHEN** the activation's plugin step runs with herdr and two plugins, in a shell whose `HERDR_SOCKET_PATH` and `HERDR_ENV` are set
- **THEN** herdr is run as `herdr plugin link <plugin>` for each plugin, in order, with neither variable set, and the step exits 0

#### Scenario: No herdr of the set's

- **WHEN** `services.boomdrive.herdr.package` is `null`, or `services.boomdrive.herdr.plugins` is `[ ]`
- **THEN** the activation links no plugin, on nix-darwin and on NixOS

#### Scenario: herdr turned off

- **WHEN** a system turns on `services.boomdrive` and sets `services.boomdrive.herdr.enable = false`
- **THEN** its activation links no plugin, and its system profile holds no herdr of the set's, on nix-darwin and on NixOS

### Requirement: No step signs without flume host's agent

Where a nix-darwin system imports the module and Flume's module declares no agent `flume-host`, with Flume off or its package `null`, its activation SHALL run no `activate.sh sign`.

#### Scenario: No signing without Flume

- **WHEN** a nix-darwin system imports the module and leaves Flume off, and again turns on `services.boomdrive` with `services.flume.package = null`
- **THEN** neither `extraActivation.text` nor `postActivation.text` runs `activate.sh sign`

### Requirement: The README says flume host's grant is asked once

The README's install with nix SHALL say that on nix-darwin each switch signs a copy of flume at `/Library/Application Support/Boomdrive/flume` with an identity the host makes once, `Boomdrive runner`, kept in its System keychain, that `flume host`'s agent runs that copy, and that macOS asks once for what `flume host` reads, a later build asking nothing again. It SHALL say that where the copy cannot be signed the agent runs the package's own flume and the switch says why.

#### Scenario: The README's signed flume

- **WHEN** the README's install with nix is read
- **THEN** its words name `/Library/Application Support/Boomdrive/flume`, `Boomdrive runner` and the System keychain, and say that macOS asks once and a later build asks nothing again, and that an unsigned copy leaves the agent running the package's own flume

### Requirement: The plugins installed are those of the tools the set installs

The step SHALL be given to install each plugin whose tool the host installs with a package: `flume` by Flume's module, `sluice` and `sluice-board` by sluice's, `timber` by timber's, and `worktrunk` by `services.boomdrive.worktrunk.enable`. It SHALL be given to remove every other plugin the set's marketplace lists.

#### Scenario: Every plugin with the set's switch

- **WHEN** a system turns on `services.boomdrive` and sets no package `null`
- **THEN** the step installs `flume`, `sluice`, `sluice-board`, `timber` and `worktrunk`, and removes none, on nix-darwin and on NixOS

#### Scenario: A tool turned off

- **WHEN** a system with the set's switch sets `services.timber.enable` to `false`
- **THEN** the step removes `timber` and installs the other four

### Requirement: The Claude Code step never names boom's plugin

Where the set's switch and Flume are on, the activation's Claude Code step SHALL be given no plugin of boom's to install or to remove, whether `services.boom.enable` is on or off. boom's own module alone SHALL load boom's plugin, so Claude Code loads it once in each session.

#### Scenario: boom turned on with the set's switch

- **WHEN** a system turns on `services.boomdrive` and `services.boom`, and sets no package `null`
- **THEN** the step installs `flume`, `sluice`, `sluice-board`, `timber` and `worktrunk`, removes none, and names no plugin of boom's, on nix-darwin and on NixOS

## RENAMED Requirements

- FROM: `### Requirement: The Boomdrive module turns on Flume's, sluice's and timber's modules and leaves crew's to the host`
- TO: `### Requirement: The set's switch turns on Flume's, sluice's and timber's modules`

- FROM: `### Requirement: With no collector, or without the runner, the set writes no managed telemetry document`
- TO: `### Requirement: With no collector, or without the set's switch, the set writes no managed telemetry document`

- FROM: `### Requirement: With the runner on and a collector named, the modules turn Flume's and sluice's telemetry on to it`
- TO: `### Requirement: With the set's switch on and a collector named, the modules turn Flume's and sluice's telemetry on to it`

- FROM: `### Requirement: With no collector, or without the runner, the modules give no tool's telemetry`
- TO: `### Requirement: With no collector, or without the set's switch, the modules give no tool's telemetry`

- FROM: `### Requirement: Without the runner, the modules install only the tools the host turns on`
- TO: `### Requirement: Without the set's switch, the modules install only the tools the host turns on`

- FROM: `### Requirement: The set's user links the plugins and writes Pending You's folder, with the runner or without`
- TO: `### Requirement: The set's user links the plugins`

- FROM: `### Requirement: With the runner and Flume, each activation installs the set's plugins into every Claude Code home of Flume's accounts`
- TO: `### Requirement: With the set's switch and Flume, each activation installs the set's plugins into every Claude Code home of Flume's accounts`

- FROM: `### Requirement: Flume's resident runs with the runner`
- TO: `### Requirement: Flume's resident runs with the set's switch`

- FROM: `### Requirement: The runner's switch keeps sluice's daemon running`
- TO: `### Requirement: The set's switch keeps sluice's daemon running`

- FROM: `### Requirement: The runner's switch keeps the host's check caches`
- TO: `### Requirement: The set's switch keeps the host's check caches`

- FROM: `### Requirement: On nix-darwin the runner keeps one code identity across builds`
- TO: `### Requirement: On nix-darwin flume host keeps one code identity across builds`

- FROM: `### Requirement: The modules write millpond's host configuration and the runner's inboxes from one place`
- TO: `### Requirement: The modules write millpond's host configuration from one place`

## MODIFIED Requirements

### Requirement: The modules bring each tool's own module

`darwinModules.default` and `nixosModules.default`, each the same value as the platform's `boomdrive`, SHALL import the set's module and the modules of Flume, sluice, timber and boom, each as its tool's flake gives it at the release tag the lock names, and no module of crew's. Each option of each tool's `services.<tool>` SHALL be declared in that tool's input, and in no file of this tree (core.57).

#### Scenario: Each tool's options are its own flake's

- **WHEN** a system imports the platform's `default` module
- **THEN** every option of `services.flume`, `services.sluice`, `services.timber` and `services.boom` is declared in a file of that tool's input, none is declared again in a file of this tree, and the system declares no `services.crew`, on nix-darwin and on NixOS

### Requirement: The flake re-exports each tool's module

The flake SHALL give each of Flume's, sluice's, timber's and boom's modules, as that tool's flake gives it, as `darwinModules.<tool>` and `nixosModules.<tool>`, beside `boomdrive` and `default`.

#### Scenario: The tools' modules re-exported

- **WHEN** the flake's `darwinModules` and `nixosModules` are listed, and a system imports the platform's `sluice` module alone
- **THEN** each gives `boom`, `boomdrive`, `default`, `flume`, `sluice` and `timber`, and the system declares `services.sluice` from sluice's input and no `services.boomdrive`

### Requirement: The set's switch turns on Flume's, sluice's and timber's modules

With `services.boomdrive.enable`, the set's switch, the modules SHALL set `services.flume.enable`, `services.sluice.enable` and `services.timber.enable` true by default, a host's own value winning. On NixOS, wherever the host names `services.boomdrive.user`, with the set's switch or without, they SHALL set `services.flume.user`, `services.sluice.user` and `services.timber.user` to it by default, a host's own value winning.

#### Scenario: A host with the runner alone

- **WHEN** a system turns on `services.boomdrive` and sets no option of Flume's, sluice's or timber's
- **THEN** `services.flume.enable`, `services.sluice.enable` and `services.timber.enable` are true, and the system fails no assertion, on nix-darwin and on NixOS

#### Scenario: A host that keeps its own Flume file

- **WHEN** a system turns on `services.boomdrive` and sets `services.flume.enable = false`
- **THEN** its activation links no file of Flume's, and its system profile holds no Flume of the set's

#### Scenario: The tools' user on NixOS

- **WHEN** the NixOS module is enabled for `alice`, and again with `services.sluice.user = "bob"`
- **THEN** Flume's, sluice's and timber's `user` are `alice` in the first, and sluice's is `bob` in the second

#### Scenario: The tools' user without the runner

- **WHEN** a NixOS system leaves `services.boomdrive` off, sets `services.boomdrive.user = "alice"`, and turns on Flume's and sluice's modules, naming neither's user
- **THEN** Flume's and sluice's `user` are `alice`, and the system fails no assertion

### Requirement: The Boomdrive module writes no file of the other tools'

The modules' own activation SHALL link millpond's host configuration, link `services.boomdrive.herdr.plugins` by herdr's own `plugin link`, run `activate.sh claude` where the set's switch and Flume are on, and on nix-darwin sign Flume's copy and write or remove Claude Code's two managed documents, and do nothing else of a tool's. Each other tool's files, Flume's and sluice's `[telemetry]` among them, SHALL be written by its own module.

#### Scenario: The tools' activation is their own

- **WHEN** a system with `services.boomdrive` turned on is set beside one that imports Flume's, sluice's and timber's own modules alone, each turned on with the same settings, packages and user
- **THEN** on nix-darwin their activations are the same but for herdr's plugins' links, the signing of Flume's copy, `activate.sh claude` and the managed telemetry and transcripts documents' steps, each run once, and on NixOS their user activations are the same but for the set's own steps

#### Scenario: The tools' telemetry is their own

- **WHEN** a system with `services.boomdrive` turned on names the collector `http://localhost:4318`, and is set beside one that imports Flume's, sluice's and timber's own modules alone, as above, with Flume's and sluice's `settings.telemetry` each `{ send = true; collector = "http://localhost:4318"; }`
- **THEN** on nix-darwin their activations are the same but for what the scenario above leaves aside, and on NixOS their user activations' Flume and sluice snippets are each the same

### Requirement: The modules hold no option that installs a tool its own module installs

The modules SHALL hold no option of their own that installs a tool whose own module installs it: setting `services.boomdrive.tools` SHALL fail evaluation, naming `services.flume.package` and `services.sluice.package`. Their own options SHALL install herdr, Rex, Ghostty, worktrunk, millpond and the launcher. The README's install with nix SHALL name each option that installs a tool of the set, and the shell, and no `services.boomdrive.tools`.

#### Scenario: The tools option is gone

- **WHEN** a system sets `services.boomdrive.tools = [ ]`
- **THEN** evaluation fails, naming `services.flume.package` and `services.sluice.package`

#### Scenario: The README's words

- **WHEN** the README's install with nix is read
- **THEN** it names `services.flume.package`, `services.sluice.package`, `services.boomdrive.herdr.package`, `services.boomdrive.herdr.plugins`, `services.boomdrive.rex.package`, `services.boomdrive.ghostty.package`, `services.boomdrive.worktrunk.package`, `services.boomdrive.launcher.package` and `nix develop github:boomdrivedev/boomdrive`, and no `services.boomdrive.tools`, `services.crew.package` or `services.boomdrive.portless.package`

### Requirement: The modules install herdr, Ghostty and the launcher, each replaceable or dropped

`services.boomdrive.herdr.enable`, `services.boomdrive.ghostty.enable` and `services.boomdrive.launcher.enable` SHALL each be `services.boomdrive.enable` by default, a host's own value winning. Where one is on, with the set's switch or without, the modules SHALL put its `package` in the system profile: the set's for the host's system by default, a host's own installed as given, and none for `null`. Where it is off, they SHALL install none of it.

#### Scenario: The way in with the runner

- **WHEN** a system turns on `services.boomdrive` and names none of the three
- **THEN** the system profile holds the set's `herdr`, `ghostty` and `boomdrive-launcher`, on nix-darwin and on NixOS

#### Scenario: A host's own herdr

- **WHEN** `services.boomdrive.herdr.package` is a package of the host's own
- **THEN** the system profile holds it and not the set's herdr, and the activation links the plugins with it, on nix-darwin and on NixOS

#### Scenario: No Ghostty of the set's

- **WHEN** `services.boomdrive.ghostty.package` is `null`
- **THEN** the system profile holds no Ghostty of the set's, and `services.flume.settings.host.terminal_app` is still `ghostty`, on nix-darwin and on NixOS

#### Scenario: A host's own launcher

- **WHEN** `services.boomdrive.launcher.package` is a package of the host's own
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

### Requirement: The modules write no file of Claude Code's but its managed telemetry and transcripts documents

No activation step, launchd job or systemd unit of the modules SHALL write a file of Claude Code's, whatever the host turns on, but the managed telemetry document in Claude Code's managed-settings folder where the host names a collector, and the managed transcripts document there wherever Flume is on. None SHALL run `claude` but `activate.sh claude`, which runs only the `claude plugin` commands its requirements name.

#### Scenario: No Claude Code of the modules'

- **WHEN** a system turns on `services.boomdrive`, with a collector named and with none
- **THEN** no activation step, launchd job or systemd unit of the system runs `claude` or names `.claude` or `CLAUDE_CONFIG_DIR` but `activate.sh claude`'s step, which is run once, on nix-darwin and on NixOS

#### Scenario: The step's commands

- **WHEN** `activate.sh claude` is read
- **THEN** the only `claude` commands it runs are `plugin marketplace add`, `plugin list`, `plugin install`, `plugin update` and `plugin uninstall`

### Requirement: Every session on the host reads the document, whatever its home

Each managed document's path SHALL be the platform's managed-settings folder alone, in no Claude Code home, so every Claude Code session on the host reads it, whatever its account and configuration home.

#### Scenario: In no home

- **WHEN** a system turns on `services.boomdrive` and names a collector
- **THEN** the telemetry document's path and the transcripts document's are each in the platform's managed-settings folder, and none names a home, `.claude` or `CLAUDE_CONFIG_DIR`, on nix-darwin and on NixOS

### Requirement: The README names the sessions' telemetry

The README's install with nix SHALL name `services.boomdrive.claude-code.telemetry` and its `collector`, `metrics`, `logs` and `traces`, the document's name and its two folders, and that every Claude Code session on the host exports to the collector alone, whatever its home. It SHALL say that nothing is written without a collector or the set's switch, and that traces are Claude Code's beta, off unless named.

#### Scenario: The README's telemetry

- **WHEN** the README's install with nix is read
- **THEN** a nix block names `services.boomdrive.claude-code.telemetry` with a `collector`, and its words name `metrics`, `logs`, `traces`, `10-boomdrive-telemetry.json`, `/Library/Application Support/ClaudeCode/managed-settings.d` and `/etc/claude-code/managed-settings.d`, and say that traces are off unless named

### Requirement: The modules install timber, replaceable or dropped

With `services.boomdrive.enable`, timber's own module, which the set's switch turns on, SHALL put `services.timber.package` in the system profile: the set's `timber` by default, a host's own where given, none for `null`. A host's `services.timber.enable = false` SHALL install no timber of the set's and link no file of timber's. Without the set's switch, timber's module SHALL be off until the host turns it on. The Boomdrive module SHALL write no file of timber's.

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

### Requirement: On nix-darwin the agent runs the signed copy of its own package

Wherever Flume's module declares its agent `flume-host`, the nix-darwin module SHALL give that agent the line that runs `flume host` by `/Library/Application Support/Boomdrive/flume` where `flume.source` beside it names `<package>/bin/flume`, and by `<package>/bin/flume` where it does not, so it never runs a copy of another build (on-macos-flume-hosts-service-runs-a-signed-copy).

#### Scenario: The agent runs the copy of its own package

- **WHEN** a nix-darwin system turns on `services.boomdrive`
- **THEN** the agent `flume-host`'s line waits for `/nix/store`, compares `/Library/Application Support/Boomdrive/flume.source` with Flume's package's `bin/flume`, `exec`s `/Library/Application Support/Boomdrive/flume host` where they are one, and `exec`s the package's `bin/flume host` where they are not, and the agent's other keys are Flume's module's own

### Requirement: On nix-darwin flume host keeps one code identity across builds

Wherever Flume's module declares its agent `flume-host`, each activation SHALL, as root and before nix-darwin loads its agents, keep a copy of `<package>/bin/flume` at `/Library/Application Support/Boomdrive/flume`, signed with the host's code-signing identity under the identifier `flume`, and name its program in `flume.source` beside it. It SHALL make a copy only where none is there, or where it was made from another program or is not signed with the identity.

#### Scenario: The step runs before the agents load

- **WHEN** a nix-darwin system turns on `services.boomdrive`
- **THEN** `system.activationScripts.extraActivation.text` runs `activate.sh sign` with `/Library/Keychains/System.keychain`, `/Library/Application Support/Boomdrive` and Flume's package's `bin/flume`, its failure stopping nothing, and `postActivation.text` runs no `sign`

#### Scenario: A new build

- **WHEN** the step runs for a program other than the one `flume.source` names
- **THEN** it copies the program, signs the copy by the identity's SHA-1 with `--identifier flume`, `--timestamp=none` and the keychain, removes `flume.source`, puts the copy at `flume` by a rename, then writes the program's path to `flume.source`, and says one line naming the program

#### Scenario: The same build

- **WHEN** the step runs for the program `flume.source` names, and the copy is signed with the identity
- **THEN** it signs nothing, changes no file and says nothing

#### Scenario: A copy signed with another identity

- **WHEN** the step runs for the program `flume.source` names, and the copy is not signed with the identity
- **THEN** it signs a new copy, as for a new build

### Requirement: The copy's source never names a program the copy was not made from

The step SHALL remove `flume.source` before it replaces the copy, and SHALL write it only once the copy is in place, so an agent never runs a copy made from a program other than its package's.

#### Scenario: A copy not put in place

- **WHEN** the signed copy's rename to `flume` fails
- **THEN** `flume` is as it was, `flume.source` is not there, no other file is left in the folder, and the step says one line with the rename's words and exits 1

### Requirement: A copy that cannot be signed stops nothing

Where the copy cannot be made, signed or put in place, the step SHALL leave `flume` as it was and no other file in the folder, SHALL say one line with the words of what failed, and SHALL exit 1, and the activation SHALL go on. Where the copy cannot be made or signed, it SHALL leave `flume.source` as it was.

#### Scenario: A signing refused

- **WHEN** `codesign` refuses to sign the copy
- **THEN** `flume` and `flume.source` are as they were, no other file is left in the folder, and the step says one line with `codesign`'s words and exits 1

### Requirement: Without the set's switch, the modules install only the tools the host turns on

A system that imports the platform's module and leaves `services.boomdrive` off SHALL get from the set only the tools it turns on, each by its own module's `enable` or by the Boomdrive module's switch for it, each as its `package`, and their herdr plugins. With none turned on, its system profile SHALL hold no package of the set's, and its activation SHALL run no step of the set's as a user.

#### Scenario: Nothing turned on

- **WHEN** a system imports the platform's module, leaves `services.boomdrive` off and turns on no tool, on nix-darwin with no primary user and on NixOS with no `services.boomdrive.user`
- **THEN** it evaluates, failing no assertion, its system profile holds no package of the set's, and its activation runs no step of the set's as a user, on nix-darwin and on NixOS

#### Scenario: Only the tools turned on

- **WHEN** a system leaves `services.boomdrive` off and turns on Flume's module and `services.boomdrive.herdr.enable`, with `services.boomdrive.user = "alice"` on NixOS
- **THEN** its system profile holds the set's `flume` and `herdr` and no other package of the set's, and its activation links the set's `flume-herdr-plugin` alone, on nix-darwin and on NixOS

#### Scenario: Every tool turned on without the runner

- **WHEN** a system leaves `services.boomdrive` off and turns on Flume's, sluice's, timber's and boom's modules and every switch of the Boomdrive module's, naming no package, with `services.boomdrive.user = "alice"` on NixOS
- **THEN** its system profile holds the set's `flume`, `sluice`, `timber`, `boom`, `herdr`, `rex`, `ghostty`, `boomdrive-launcher` and `worktrunk`, each by the store path the set gives, and no `boomdrive`, on nix-darwin and on NixOS

### Requirement: herdr's plugins by default are those of the tools the set installs

`services.boomdrive.herdr.plugins` SHALL by default hold, in this order, the set's Flume, sluice and timber plugins, each only where the set installs its tool: Flume's, sluice's or timber's module on, with that tool's package the set's own. A host's own list SHALL be linked as given.

#### Scenario: The runner's plugins

- **WHEN** a system turns on `services.boomdrive` and names no package and no plugin
- **THEN** `services.boomdrive.herdr.plugins` is the set's `flume-herdr-plugin`, `sluice-herdr-plugin` and `timber-herdr-plugin`, on nix-darwin and on NixOS

#### Scenario: A host's own Flume

- **WHEN** a system turns on `services.boomdrive`, gives `services.flume.package` a package of the host's own and names no plugin
- **THEN** `services.boomdrive.herdr.plugins` is the set's `sluice-herdr-plugin` and `timber-herdr-plugin`, on nix-darwin and on NixOS

#### Scenario: Flume's module off

- **WHEN** a system turns on `services.boomdrive`, sets `services.flume.enable = false` and names no plugin
- **THEN** `services.boomdrive.herdr.plugins` is the set's `sluice-herdr-plugin` and `timber-herdr-plugin`, on nix-darwin and on NixOS

#### Scenario: The plugins of the tools turned on without the runner

- **WHEN** a system leaves `services.boomdrive` off and turns on sluice's module, naming no plugin
- **THEN** `services.boomdrive.herdr.plugins` is the set's `sluice-herdr-plugin` alone, on nix-darwin and on NixOS

#### Scenario: A host's own list

- **WHEN** a system turns on `services.boomdrive` and sets `services.boomdrive.herdr.plugins` to the set's `timber-herdr-plugin` alone, with `services.timber.package` a package of the host's own
- **THEN** its activation links the set's `timber-herdr-plugin` alone, on nix-darwin and on NixOS

### Requirement: The set's user links the plugins

The step that links herdr's plugins SHALL run as the set's user: on nix-darwin `system.primaryUser`, under their home, and on NixOS `services.boomdrive.user`, in that user's activation alone. Without the set's switch, no step of the set's but those of the tools the host turns on SHALL run as that user, and the set SHALL make no user linger. Where such a step runs and no user is named, evaluation SHALL fail, naming the option to set.

#### Scenario: The plugins linked without the runner on nix-darwin

- **WHEN** a nix-darwin system whose primary user is `alice`, at `/Users/alice`, leaves `services.boomdrive` off and turns on Flume's module and `services.boomdrive.herdr.enable`
- **THEN** its activation runs, as `alice` under `/Users/alice`, the step that links the set's `flume-herdr-plugin` with the set's herdr, and declares no agent `boomdrive`

#### Scenario: The plugins linked without the runner on NixOS

- **WHEN** a NixOS system leaves `services.boomdrive` off, sets `services.boomdrive.user = "alice"`, and turns on Flume's module, with its user `alice`, and `services.boomdrive.herdr.enable`
- **THEN** `alice`'s user activation runs the step that links the set's `flume-herdr-plugin` with the set's herdr, another user's runs none, no user unit `boomdrive` is declared, and `alice` does not linger

#### Scenario: No primary user on nix-darwin

- **WHEN** a nix-darwin system with no primary user leaves `services.boomdrive` off and turns on Flume's module and `services.boomdrive.herdr.enable`
- **THEN** evaluation fails, naming `services.boomdrive.herdr.enable`

#### Scenario: No user on NixOS

- **WHEN** a NixOS system leaves `services.boomdrive` off, names no `services.boomdrive.user`, and turns on `services.boomdrive.herdr.enable` and Flume's module, with its user `alice`
- **THEN** evaluation fails, naming `services.boomdrive.user`

### Requirement: With the set's switch and Flume, each activation installs the set's plugins into every Claude Code home of Flume's accounts

Where `services.boomdrive.enable` is on and `services.flume.enable` is on with a package, each activation SHALL run `activate.sh claude` once, as the set's user, with `HOME` that user's home and `PATH` the profiles' folders, then `$HOME/.local/bin`, after Flume's own step and herdr's links. It SHALL be given the host's `flume`, a `jq`, the set's marketplace, and the plugins to install, then `--` and those to remove.

#### Scenario: The step on nix-darwin

- **WHEN** a nix-darwin system whose primary user is `alice`, at `/Users/alice`, turns on `services.boomdrive`
- **THEN** its activation runs, as `alice` with `HOME` `/Users/alice`, `activate.sh claude` with the set's Flume, `jq` and the set's marketplace, after Flume's link of its file and herdr's links, each once

#### Scenario: The step on NixOS

- **WHEN** a NixOS system turns on `services.boomdrive` for `alice`
- **THEN** `alice`'s user activation runs `activate.sh claude` after herdr's links, the set's user activation depends on Flume's, and another user's runs no such step

#### Scenario: No step without the runner

- **WHEN** a system imports the platform's module, turns on `services.flume` and leaves `services.boomdrive` off
- **THEN** its activation runs no `activate.sh claude`, on nix-darwin and on NixOS

#### Scenario: No step without Flume's package

- **WHEN** a system turns on `services.boomdrive` and sets `services.flume.package` to `null`
- **THEN** its activation runs no `activate.sh claude`, on nix-darwin and on NixOS

### Requirement: In each home the step runs only Claude Code's own commands, for the set's marketplace

In each home, with `CLAUDE_CONFIG_DIR` set to it or unset for the default, the step SHALL run `claude plugin marketplace add <marketplace> --json` and `claude plugin list --json`. Then, each naming `<plugin>@boomdrive` with `--json`, it SHALL `install` each plugin to install the list lacks, `update --scope user` each it holds at another version than the marketplace's, and `uninstall` each to remove it holds. It runs no other `claude` command.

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

- **WHEN** `timber` is to be removed and the home's list holds `timber@boomdrive`
- **THEN** it runs `claude plugin uninstall timber@boomdrive --json`, and no uninstall where the list does not hold it

#### Scenario: The home's own plugins

- **WHEN** the home's list holds `plannotator@plannotator` and `foo@other`
- **THEN** the step names neither in any command

### Requirement: The modules install millpond by its own switch, replaceable or dropped

Wherever `services.boomdrive.millpond.enable` is on, by default where `services.boomdrive.enable` is, with the set's switch or without, the modules SHALL install `services.boomdrive.millpond.package`, the set's millpond by default, in the system profile. A host's own package SHALL replace it, and `null`, or the switch off, SHALL install none, write no millpond configuration and declare no tick of millpond's (record 0033; record 0023 as amended on 2026-11-18; core.63).

#### Scenario: The set's millpond

- **WHEN** a system turns on `services.boomdrive` and names no millpond
- **THEN** the set's millpond is in its system packages, on nix-darwin and on NixOS

#### Scenario: No millpond

- **WHEN** a system sets `services.boomdrive.millpond.package = null` and names inboxes
- **THEN** no millpond is installed, no configuration of millpond's is rendered, and no job `boomdrive-millpond-tick` is declared

#### Scenario: millpond without the runner

- **WHEN** a system leaves `services.boomdrive` off and names inboxes, first leaving `services.boomdrive.millpond.enable` as it is, then turning it on, with `services.boomdrive.user = "alice"` on NixOS
- **THEN** the first installs no millpond and renders no configuration of millpond's; the second installs the set's millpond, renders its configuration, links it as the set's user and declares the job `boomdrive-millpond-tick`, failing no assertion, on nix-darwin and on NixOS

#### Scenario: millpond's switch off with the runner

- **WHEN** a system turns on `services.boomdrive`, sets `services.boomdrive.millpond.enable = false` and names inboxes
- **THEN** no millpond is installed, no configuration of millpond's is rendered or linked, and no job `boomdrive-millpond-tick` is declared

### Requirement: The modules write millpond's host configuration from one place

With millpond's switch on and its package, and `services.boomdrive.millpond.settings.inbox` naming any inbox, the modules SHALL render millpond's host configuration from `services.boomdrive.millpond.settings` at evaluation, each key as millpond names it, and link it at each activation at `~/.config/millpond/config.toml`. With no inbox, they SHALL render and link nothing of millpond's (record 0033).

#### Scenario: Two inboxes

- **WHEN** a system names the inboxes `home`, of `boomdrivedev/strategy`, and `work`, of `/Users/alice/Code/work` on the branch `signals`, with the host `deneb` and a secrets folder
- **THEN** millpond's configuration renders the host, the secrets folder and both inboxes, `home` on the branch `inbox`, and the activation links it at millpond's own path, on nix-darwin and on NixOS

#### Scenario: No inbox

- **WHEN** a system turns on `services.boomdrive` and names no inbox
- **THEN** no configuration of millpond's is rendered or linked

### Requirement: Flume's resident runs with the set's switch

Where the modules install Flume's package with the set's switch, Flume's own module SHALL run `flume host`, Flume's resident, as the user's service: the launchd agent `flume-host` on nix-darwin and the user unit `flume-host` on NixOS. The Boomdrive module SHALL declare no service of Flume's of its own, give Flume's agent on nix-darwin only its line, and run no settle (core.13, core.46; `one-resident-per-tool`).

#### Scenario: Flume's resident on nix-darwin

- **WHEN** a nix-darwin system turns on `services.boomdrive` and sets no option of Flume's
- **THEN** its launchd user agent `flume-host` runs the set's Flume's `flume host`, by its signed copy where that copy is of the set's Flume, and no job of the system runs `flume settle`

#### Scenario: Flume's resident on NixOS

- **WHEN** a NixOS system turns on `services.boomdrive` and sets no option of Flume's
- **THEN** its systemd user service `flume-host` runs the set's Flume's `flume host`, and no unit of the system runs `flume settle`

### Requirement: The modules install boom by its own switch, replaceable or dropped

boom's own module SHALL install boom and load its plugin only where the host sets `services.boom.enable`, with the set's switch or without. The set's switch SHALL NOT turn it on. The modules SHALL set `services.boom.package` and `services.boom.plugin` to the set's `boom` and `boom-claude-plugin` by default, a host's own value winning and `null` installing none. The Boomdrive module SHALL write no file of boom's.

#### Scenario: No boom with the runner alone

- **WHEN** a system turns on `services.boomdrive` and sets no option of boom's
- **THEN** `services.boom.enable` is false, its system profile holds no set's `boom` and no `share/boom`, and its `environment.extraInit` names no folder of boom's, on nix-darwin and on NixOS

#### Scenario: boom's package and plugin are the set's

- **WHEN** a system imports the platform's module and names no package or plugin of boom's, with the set's switch and again without it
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

### Requirement: The set's switch keeps sluice's daemon running

With `services.boomdrive.enable`, the modules SHALL set `services.sluice.daemon.enable` true by default, a host's own value winning, so sluice's own module keeps `sluice daemon` running for the user who runs sluice (Boom: `the-service-manager-starts-each-resident`). Without the set's switch, they SHALL leave it to the host.

#### Scenario: sluice's daemon kept with the runner

- **WHEN** a system turns on `services.boomdrive` and sets no option of sluice's
- **THEN** `services.sluice.daemon.enable` is true, sluice's settings say `[daemon] managed = true`, nix-darwin's system declares the launchd user agent `sluice`, whose program runs `sluice daemon`, and NixOS's the systemd user service `sluice` for `alice`, who lingers

#### Scenario: A host that keeps sluice's daemon off

- **WHEN** a system turns on `services.boomdrive` and sets `services.sluice.daemon.enable = false`
- **THEN** `services.sluice.daemon.enable` is false, sluice's module is on, and the system declares no service of sluice's daemon, on nix-darwin and on NixOS

#### Scenario: sluice's daemon without the runner

- **WHEN** a system leaves `services.boomdrive` off and turns on sluice's module, naming no option of its daemon
- **THEN** `services.sluice.daemon.enable` is false and the system declares no service of sluice's daemon, on nix-darwin and on NixOS

### Requirement: The set's switch keeps the host's check caches

`services.boomdrive.caches.enable` SHALL be true by default where `services.boomdrive.enable` is on and sluice's module is on with a package, a host's own value winning. Without the set's switch, or without sluice's module or its package, it SHALL be false by default (Boom: `a-places-checks-share-the-hosts-caches-with-the-merge-queue`).

#### Scenario: The caches kept with the runner

- **WHEN** a system turns on `services.boomdrive` and sets no option of `services.boomdrive.caches`
- **THEN** `services.boomdrive.caches.enable` is true, on nix-darwin and on NixOS

#### Scenario: A host that keeps its caches its own

- **WHEN** a system turns on `services.boomdrive` and sets `services.boomdrive.caches.enable = false`
- **THEN** `services.boomdrive.caches.enable` is false, on nix-darwin and on NixOS

#### Scenario: No caches without the runner or sluice

- **WHEN** a system leaves `services.boomdrive` off and turns on sluice's module, or turns on `services.boomdrive` and sets `services.sluice.package = null`
- **THEN** `services.boomdrive.caches.enable` is false, on nix-darwin and on NixOS

## REMOVED Requirements

### Requirement: Each tool's package is the set's unless the host gives its own

**Reason**: The set holds no crew, whose package the rule named (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

**Migration**: Each tool's package is the set's unless the host gives one of its own.

### Requirement: The modules link the set's herdr plugins with herdr's own command

**Reason**: The set links no herdr plugin of crew's companions (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

**Migration**: The modules link the set's herdr plugins by herdr's own command.

### Requirement: No step signs without the runner

**Reason**: The step signs flume's copy for flume host's agent, not the runner's (on-macos-flume-hosts-service-runs-a-signed-copy).

**Migration**: No step signs without flume host's agent.

### Requirement: The README says the runner's grant is asked once

**Reason**: The signed copy is flume's, not the runner's (on-macos-flume-hosts-service-runs-a-signed-copy).

**Migration**: The README says flume host's grant is asked once.

### Requirement: The plugins installed are those of the tools the host installs

**Reason**: The set's marketplace lists no plugin of crew's or crew's companions (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

**Migration**: The plugins installed are those of the tools the set installs.

### Requirement: The Claude Code step leaves boom's plugin to boom's module

**Reason**: The rule's case named crew and its companions, which the set no longer holds (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

**Migration**: The Claude Code step never names boom's plugin.

### Requirement: No credential reaches the store

**Reason**: The rule guarded `services.boomdrive.settings`, the runner's file, which goes with the runner (a-host-has-no-runner).

**Migration**: None in the set. millpond's settings keep their own check of a secrets folder in the store.

### Requirement: On nix-darwin the runner is a launchd agent of the primary user's login

**Reason**: The set runs no runner (a-host-has-no-runner).

**Migration**: A host that runs the runner takes it from crew's flake, `boomdrive-crew` (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

### Requirement: On NixOS the runner is a systemd user unit of its user

**Reason**: The set runs no runner (a-host-has-no-runner).

**Migration**: A host that runs the runner takes it from crew's flake, `boomdrive-crew`. On NixOS the set's user lingers with the set's switch.

### Requirement: A changed file or package restarts the runner, and nothing else does

**Reason**: The set runs no runner (a-host-has-no-runner).

**Migration**: A host that runs the runner takes it from crew's flake, `boomdrive-crew`.

### Requirement: The file is at the runner's own path for commands run by hand

**Reason**: The set writes no file of the runner's (a-host-has-no-runner).

**Migration**: A host that runs the runner takes it from crew's flake, `boomdrive-crew`.

### Requirement: The runner finds its tools on the profiles' PATH

**Reason**: The set runs no runner (a-host-has-no-runner).

**Migration**: A host that runs the runner takes it from crew's flake, `boomdrive-crew`.

### Requirement: On nix-darwin the agent waits for the Nix store

**Reason**: The runner's agent goes with the runner (a-host-has-no-runner). Each job the set keeps waits for `/nix/store` by its own requirement.

**Migration**: A host that runs the runner takes it from crew's flake, `boomdrive-crew`.

### Requirement: The options are the runner's file, its accounts always written

**Reason**: `services.boomdrive.accounts` and `settings` were the runner's file, which goes with the runner (a-host-has-no-runner).

**Migration**: A host that runs the runner takes it from crew's flake, `boomdrive-crew`.

### Requirement: A flat list of before fails evaluation

**Reason**: The runner's `settings` and `accounts` go with the runner (a-host-has-no-runner).

**Migration**: None: setting either option fails evaluation, since it does not exist.

### Requirement: A crew table written out wins whole

**Reason**: The set writes no file of the runner's and holds no crew (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

**Migration**: crew's flake, `boomdrive-crew`, writes the runner's crew table.

### Requirement: No crew table beside another control plane

**Reason**: The set writes no file of the runner's and holds no crew (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

**Migration**: crew's flake, `boomdrive-crew`, writes the runner's crew table.

### Requirement: The README writes no crew table beside crew's drives

**Reason**: The set writes no crew table (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

**Migration**: crew's flake documents its own module.

### Requirement: Each repository is named once, under its drive and its owner

**Reason**: Each drive was the runner's, in `services.boomdrive.accounts`, which goes with the runner (a-host-has-no-runner).

**Migration**: A host names Flume's repositories in `services.flume.settings`, and a host that runs crew names its drives in crew's flake.

### Requirement: Each drive of this host gives Flume its stream

**Reason**: Each drive was the runner's, in `services.boomdrive.accounts`, which goes with the runner (a-host-has-no-runner).

**Migration**: A host names Flume's streams in `services.flume.settings.streams`.

### Requirement: A drive's stream is Flume's alone, and only with the runner

**Reason**: The set gives Flume no drive's stream (a-host-has-no-runner).

**Migration**: A host names Flume's streams in `services.flume.settings.streams`.

### Requirement: Each repository is given its drive's stream in Flume's settings

**Reason**: The set gives Flume no drive's stream (a-host-has-no-runner).

**Migration**: A host names each repository's stream in `services.flume.settings.repos`.

### Requirement: A drive of another machine gives Flume nothing

**Reason**: The set gives Flume no drive (a-host-has-no-runner).

**Migration**: A host names Flume's streams in `services.flume.settings.streams`.

### Requirement: A drive that names a machine needs crew's host

**Reason**: The set holds no drive and no crew (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

**Migration**: crew's flake, `boomdrive-crew`, names each drive's machine.

### Requirement: A host's own Flume settings win over the module's

**Reason**: The module gives Flume no stream and no repository's stream (a-host-has-no-runner).

**Migration**: A host names Flume's streams and repositories in `services.flume.settings`, which the set does not write.

### Requirement: A drive, a repository and a stream are each given once

**Reason**: The set holds no drive (a-host-has-no-runner).

**Migration**: A host names Flume's streams and repositories in `services.flume.settings`.

### Requirement: The README names each drive's repositories by owner

**Reason**: The set holds no drive (a-host-has-no-runner).

**Migration**: None in the set.

### Requirement: The modules install portless, replaceable or dropped

**Reason**: The set carries no portless (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

**Migration**: A host that runs crew takes portless from crew's flake, `boomdrive-crew`.

### Requirement: portless's proxy and its trust are the person's

**Reason**: The set carries no portless (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

**Migration**: A host that runs crew takes portless from crew's flake, `boomdrive-crew`.

### Requirement: The launcher has an entry for each drive of this host

**Reason**: The set holds no drive to make an entry for (a-host-has-no-runner).

**Migration**: The launcher is the set's own. A host makes its own entries by the launcher's override.

### Requirement: A drive's entry opens its stream's own session

**Reason**: The set makes no entry of a drive's (a-host-has-no-runner).

**Migration**: A host makes its own entries by the launcher's override, each naming its session.

### Requirement: The README says the launcher opens each drive

**Reason**: The set makes no entry of a drive's (a-host-has-no-runner).

**Migration**: None in the set.

### Requirement: The modules name the runner's data folder by the runner's own rule

**Reason**: The set runs no runner (a-host-has-no-runner).

**Migration**: A host that runs the runner takes it from crew's flake, `boomdrive-crew`.

### Requirement: The data folder follows the job's own XDG_DATA_HOME

**Reason**: The set runs no runner (a-host-has-no-runner).

**Migration**: A host that runs the runner takes it from crew's flake, `boomdrive-crew`.

### Requirement: No host sets the runner's data folder

**Reason**: The set runs no runner (a-host-has-no-runner).

**Migration**: A host that runs the runner takes it from crew's flake, `boomdrive-crew`.

### Requirement: The README names the runner's data folder

**Reason**: The set runs no runner (a-host-has-no-runner).

**Migration**: None in the set.

### Requirement: The modules state each kept repository's clone folder by the runner's own rule

**Reason**: The set runs no runner, which kept the clones (a-host-has-no-runner).

**Migration**: A host that runs the runner takes it from crew's flake, `boomdrive-crew`.

### Requirement: No host sets a clone's folder

**Reason**: The set runs no runner (a-host-has-no-runner).

**Migration**: A host that runs the runner takes it from crew's flake, `boomdrive-crew`.

### Requirement: The README names each kept repository's clone folder

**Reason**: The set runs no runner (a-host-has-no-runner).

**Migration**: None in the set.

### Requirement: With the runner and crew's module on, the modules give crew each kept repository's folders

**Reason**: The set runs no runner and holds no crew (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

**Migration**: crew's flake, `boomdrive-crew`, gives crew its kept repositories.

### Requirement: crew's checkout is the runner's view by the runner's own rule

**Reason**: The set runs no runner and holds no crew (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

**Migration**: crew's flake, `boomdrive-crew`, gives crew its kept repositories.

### Requirement: Without the runner, crew's module or a kept repository, the modules give crew's kept repositories nothing

**Reason**: The set holds no crew (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

**Migration**: crew's flake, `boomdrive-crew`, gives crew its kept repositories.

### Requirement: No host writes a kept repository's folders

**Reason**: The set holds no crew (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

**Migration**: crew's flake, `boomdrive-crew`, gives crew its kept repositories.

### Requirement: The README names crew's kept repositories

**Reason**: The set holds no crew (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

**Migration**: None in the set.

### Requirement: With crew on, the modules declare crew's source to Flume

**Reason**: The set holds no crew (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

**Migration**: crew's flake, `boomdrive-crew`, declares crew's source to Flume.

### Requirement: With crew off, no source of crew's

**Reason**: The set never declares crew's source (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

**Migration**: None: the set declares no source of crew's.

### Requirement: crew's source names what the set's crew writes

**Reason**: The set holds no crew (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

**Migration**: crew's flake, `boomdrive-crew`, declares crew's source to Flume.

### Requirement: A host's own value in crew's source wins

**Reason**: The set holds no crew (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

**Migration**: crew's flake, `boomdrive-crew`, declares crew's source to Flume.

### Requirement: The README names crew's source

**Reason**: The set holds no crew (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

**Migration**: None in the set.

### Requirement: The App's key is named by a path outside the store

**Reason**: `settings.forge` was the runner's, which goes with the runner (a-host-has-no-runner). A tool's forge token comes from the cloud (a-repositorys-forge-tokens-come-from-the-control-plane-of-its-account).

**Migration**: A host that runs the runner takes it from crew's flake, `boomdrive-crew`.

### Requirement: A host on the set loads crew's teams file at version 6, by crew's names

**Reason**: The set holds no crew (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

**Migration**: crew's flake, `boomdrive-crew`, writes crew's teams file.

### Requirement: The modules write none of crew's hosts, runs or review

**Reason**: The set holds no crew (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

**Migration**: crew's flake, `boomdrive-crew`, sets crew up.

### Requirement: The README writes crew's settings by crew's names

**Reason**: The set holds no crew (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

**Migration**: crew's flake documents its own module.

### Requirement: The modules install crew's companions, each turned on by itself, replaceable or dropped

**Reason**: The set holds none of crew's companions (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

**Migration**: crew's flake, `boomdrive-crew`, installs Pending You, Plannotator and plannotator-tui.

### Requirement: Each activation writes Pending You's folder before it links the plugins

**Reason**: The set holds no Pending You (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

**Migration**: crew's flake, `boomdrive-crew`, writes Pending You's folder.

### Requirement: Pending You's folder holds its launchers, its manifest and its wake mod

**Reason**: The set holds no Pending You (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

**Migration**: crew's flake, `boomdrive-crew`, writes Pending You's folder.

### Requirement: The folder's step writes only what differs

**Reason**: The set holds no Pending You (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

**Migration**: crew's flake, `boomdrive-crew`, writes Pending You's folder.

### Requirement: The folder's step writes the wake mod's modules before its hooks

**Reason**: The set holds no Pending You (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

**Migration**: crew's flake, `boomdrive-crew`, writes Pending You's folder.

### Requirement: The folder's step touches nothing else of the folder and stops nothing

**Reason**: The set holds no Pending You (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

**Migration**: crew's flake, `boomdrive-crew`, writes Pending You's folder.

### Requirement: One sign-in command signs Claude Code's connection and herdr's in

**Reason**: The set holds no Pending You (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

**Migration**: crew's flake, `boomdrive-crew`, installs `pendingyou-signin`.

### Requirement: The README names the companions and the Claude Code homes their plugins are installed into

**Reason**: The set holds none of crew's companions (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

**Migration**: crew's flake documents the companions.

### Requirement: Each account names its crew state repository

**Reason**: The set holds no accounts and no crew (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

**Migration**: crew's flake, `boomdrive-crew`, names the state repository.

### Requirement: With crew's module on, the modules give each drive crew's settings set up its machine and its account's state repository

**Reason**: The set holds no drive and no crew (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

**Migration**: crew's flake, `boomdrive-crew`, gives each drive its machine and state repository.

### Requirement: A host writes neither a drive's machine nor its state in crew's settings

**Reason**: The set holds no crew (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

**Migration**: crew's flake, `boomdrive-crew`, gives each drive its machine and state repository.

### Requirement: Under crew, the runner's crew table is written from the accounts' drives on this host

**Reason**: The set writes no file of the runner's and holds no crew (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

**Migration**: crew's flake, `boomdrive-crew`, writes the runner's crew table.

### Requirement: Under crew, a host the runner cannot serve from its accounts fails evaluation

**Reason**: The set holds no accounts and no crew (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

**Migration**: crew's flake, `boomdrive-crew`, checks its own drives.

### Requirement: Under crew, each account with a drive crew's settings set up names its state repository

**Reason**: The set holds no accounts and no crew (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

**Migration**: crew's flake, `boomdrive-crew`, checks its own drives.

### Requirement: Under crew, each drive of crew's is a drive of the accounts

**Reason**: The set holds no accounts and no crew (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

**Migration**: crew's flake, `boomdrive-crew`, checks its own drives.

### Requirement: The README names each drive's machine and its account's state repository once

**Reason**: The set holds no drive and no crew (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

**Migration**: None in the set.

### Requirement: A label's `reserve` fails evaluation, naming `owed`

**Reason**: The drive's stream option goes with the runner's accounts (a-host-has-no-runner).

**Migration**: A host names a stream's labels in `services.flume.settings.streams`, whose own option names `owed`.

### Requirement: Pending You's server is added where a home names none

**Reason**: The set holds no Pending You (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

**Migration**: crew's flake, `boomdrive-crew`, adds Pending You's server.

### Requirement: Where Pending You's folder is written, the login environment puts its wake mod on CLAUDE_CODE_PLUGIN_DIRS

**Reason**: The set holds no Pending You (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

**Migration**: crew's flake, `boomdrive-crew`, puts the wake mod on each login's `CLAUDE_CODE_PLUGIN_DIRS`.

### Requirement: Each account's control plane is written into its account

**Reason**: The set writes no file of the runner's (a-host-has-no-runner).

**Migration**: A host that runs the runner takes it from crew's flake, `boomdrive-crew`.

### Requirement: A drive's cloud id is written to the runner's file where the host sets it

**Reason**: The set writes no file of the runner's (a-host-has-no-runner). An attached host's drives are `host.toml`'s (a-hosts-attachment-is-host-toml-alone).

**Migration**: A host that runs the runner takes it from crew's flake, `boomdrive-crew`.
