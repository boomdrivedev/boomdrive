## MODIFIED Requirements

### Requirement: The modules hold no option that installs a tool its own module installs

The modules SHALL hold no option of their own that installs a tool whose own module installs it: setting `services.boomdrive.tools` SHALL fail evaluation, naming `services.flume.package` and `services.sluice.package`. Their own options SHALL install herdr, Rex, Ghostty, worktrunk, millpond, headwater and the launcher. The README's install with nix SHALL name each option that installs a tool of the set, and the shell, and no `services.boomdrive.tools`.

#### Scenario: The tools option is gone

- **WHEN** a system sets `services.boomdrive.tools = [ ]`
- **THEN** evaluation fails, naming `services.flume.package` and `services.sluice.package`

#### Scenario: The README's words

- **WHEN** the README's install with nix is read
- **THEN** it names `services.flume.package`, `services.sluice.package`, `services.boomdrive.herdr.package`, `services.boomdrive.herdr.plugins`, `services.boomdrive.rex.package`, `services.boomdrive.ghostty.package`, `services.boomdrive.worktrunk.package`, `services.boomdrive.headwater.package`, `services.boomdrive.headwater.plugin`, `services.boomdrive.launcher.package` and `nix develop github:boomdrivedev/boomdrive`, and no `services.boomdrive.tools`, `services.crew.package` or `services.boomdrive.portless.package`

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
- **THEN** its system profile holds the set's `flume`, `sluice`, `timber`, `boom`, `herdr`, `rex`, `ghostty`, `boomdrive-launcher`, `worktrunk` and `headwater`, each by the store path the set gives, and no `boomdrive`, on nix-darwin and on NixOS

## ADDED Requirements

### Requirement: The modules install headwater by its own switch, replaceable or dropped

Wherever `services.boomdrive.headwater.enable` is on, by default where `services.boomdrive.enable` is, with the set's switch or without, the modules SHALL install `services.boomdrive.headwater.package`, the set's headwater by default, in the system profile. A host's own package SHALL replace it, and `null`, or the switch off, SHALL install none and give millpond and Flume nothing of headwater's (each-tool-of-the-set-has-a-switch-of-its-own).

#### Scenario: The set's headwater

- **WHEN** a system turns on `services.boomdrive` and names no headwater
- **THEN** the set's `headwater` is in its system packages, failing no assertion, on nix-darwin and on NixOS

#### Scenario: headwater without the set's switch

- **WHEN** a system leaves `services.boomdrive` off and names an inbox with millpond's switch on, first leaving `services.boomdrive.headwater.enable` as it is, then turning it on, with `services.boomdrive.user = "alice"` on NixOS
- **THEN** the first installs no headwater and gives millpond and Flume nothing of headwater's; the second installs the set's `headwater`, failing no assertion, on nix-darwin and on NixOS

#### Scenario: headwater's switch off with the set's

- **WHEN** a system turns on `services.boomdrive`, sets `services.boomdrive.headwater.enable = false` and names an inbox
- **THEN** no headwater is installed, millpond's configuration declares no adapter of headwater's, and Flume's sources name no `headwater`, on nix-darwin and on NixOS

#### Scenario: No headwater

- **WHEN** a system turns on `services.boomdrive`, sets `services.boomdrive.headwater.package = null` and names an inbox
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

- **WHEN** a system turns on `services.boomdrive`, names a headwater of its own and a plugin of its own, and names an inbox
- **THEN** millpond's configuration declares the host's plugin's `adapter.toml`, and Flume's source `headwater` names the host's plugin's kinds folder, on nix-darwin and on NixOS

### Requirement: millpond's declarations name headwater's adapter by default

Where headwater's switch is on with a plugin, `services.boomdrive.millpond.settings.declarations` SHALL hold the plugin's `adapter.toml` by default, so millpond's host configuration declares headwater's adapter. A host's own list SHALL replace the default whole. With headwater's switch off, or no plugin, the default SHALL be empty (headwaters-plugin-carries-the-whole-update-path-as-one-package).

#### Scenario: The set's adapter declared

- **WHEN** a system turns on `services.boomdrive` and names the inbox `home`
- **THEN** millpond's configuration renders `declarations` holding the set's plugin's `adapter.toml` alone, a file that declares the adapter `headwater`, on nix-darwin and on NixOS

#### Scenario: A host's own declarations

- **WHEN** a system turns on `services.boomdrive`, names the inbox `home` and sets `services.boomdrive.millpond.settings.declarations = [ "/srv/adapters/acme.toml" ]`
- **THEN** millpond's configuration renders `declarations` holding `/srv/adapters/acme.toml` alone, on nix-darwin and on NixOS

### Requirement: Flume reads headwater's kinds from the plugin

Where headwater's switch is on with a plugin, the modules SHALL give Flume's module the source `headwater`, its `kinds_dir` the plugin's kinds folder and no roles file, a host's own value of each key winning, so Flume resolves `headwater/bump@<version>` from the plugin. With headwater's switch off, or no plugin, they SHALL give no source `headwater` (a-hosts-sources-declare-where-its-packages-lie-and-holding-one-runs-nothing; the-module-gives-each-tool-the-settings-the-set-knows).

#### Scenario: The set's source of headwater's kinds

- **WHEN** a system turns on `services.boomdrive`
- **THEN** `services.flume.sources.headwater.kinds_dir` is the set's plugin's kinds folder, which holds the kind `bump`, and the source names no roles file, on nix-darwin and on NixOS

#### Scenario: A host's own kinds folder

- **WHEN** a system turns on `services.boomdrive` and sets `services.flume.sources.headwater.kinds_dir = "/srv/kinds/headwater"`
- **THEN** the source `headwater` names `/srv/kinds/headwater`, failing no assertion, on nix-darwin and on NixOS

### Requirement: The set locks no kind of headwater's

The modules SHALL write no lock of Flume's and run no `flume kinds lock`. A kind of headwater's runs only once a repository's lock or the host's records it, which a repository's chore or a person makes as the act of trust (nothing-from-outside-runs-unlocked; a-repository-turns-a-plugin-on-in-one-chore).

#### Scenario: No lock at activation

- **WHEN** a system turns on `services.boomdrive`
- **THEN** no activation step of the set's names `flume kinds lock` or `flume.lock`, on nix-darwin and on NixOS

### Requirement: The tick runs with the system profile's programs on its PATH

The job `boomdrive-millpond-tick` SHALL run with the system profile's programs, `/run/current-system/sw/bin`, first on its `PATH`, ahead of the service manager's own, so an adapter whose declaration names a bare command, as headwater's names `headwater`, starts the program the host installs (the-service-manager-ticks-millpond).

#### Scenario: The tick's PATH on nix-darwin

- **WHEN** a nix-darwin system turns on `services.boomdrive` and names the inbox `home`
- **THEN** the launchd user agent `boomdrive-millpond-tick` sets `PATH` to `/run/current-system/sw/bin:/usr/bin:/bin:/usr/sbin:/sbin`

#### Scenario: The tick's PATH on NixOS

- **WHEN** a NixOS system turns on `services.boomdrive` for `alice` and names the inbox `home`
- **THEN** the systemd user service `boomdrive-millpond-tick` sets a `PATH` whose first folder is `/run/current-system/sw/bin`
