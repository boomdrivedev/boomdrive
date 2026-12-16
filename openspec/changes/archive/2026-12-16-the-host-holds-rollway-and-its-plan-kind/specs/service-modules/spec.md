## MODIFIED Requirements

### Requirement: The modules run nothing of Rollway's

The modules SHALL start no service of Rollway's and run no step of Rollway's: no launchd daemon or agent, no systemd unit and no activation step SHALL name the set's `rollway`. They SHALL write no file of Rollway's, and give no tool a setting of Rollway's but Flume's source `rollway`.

#### Scenario: No step of Rollway's

- **WHEN** a system turns on `services.boomdrive` and names no Rollway
- **THEN** no launchd daemon or agent, no systemd unit and no activation step of the system names the set's `rollway`, on nix-darwin and on NixOS

#### Scenario: Flume's source alone

- **WHEN** a system turns on `services.boomdrive` and names no Rollway
- **THEN** `services.flume.sources.rollway` names the set's plugin's kinds folder, and none of `services.flume.settings`, `services.sluice.settings` and `services.boomdrive.millpond.settings` names the set's `rollway` or `rollway-boomdrive-plugin`, on nix-darwin and on NixOS

## ADDED Requirements

### Requirement: Rollway's plugin is the set's only beside the set's Rollway

`services.boomdrive.rollway.plugin` SHALL be the set's `rollway-boomdrive-plugin` by default where `services.boomdrive.rollway.package` is the set's Rollway, and none where it is not. A host's own plugin SHALL replace the default, and `null` SHALL give none (each-tool-of-the-set-has-a-switch-of-its-own; plugins-come-from-the-tools-flake).

#### Scenario: The set's plugin beside the set's Rollway

- **WHEN** a system turns on `services.boomdrive` and names no Rollway and no plugin
- **THEN** `services.boomdrive.rollway.plugin` is the set's `rollway-boomdrive-plugin`, on nix-darwin and on NixOS

#### Scenario: A host's own Rollway with no plugin

- **WHEN** a system turns on `services.boomdrive` and names a Rollway of its own and no plugin
- **THEN** its system profile holds that Rollway and not the set's, `services.boomdrive.rollway.plugin` is none, and Flume's sources name no `rollway`, on nix-darwin and on NixOS

#### Scenario: A host's own Rollway plugin

- **WHEN** a system turns on `services.boomdrive`, names a Rollway of its own and a plugin of its own
- **THEN** Flume's source `rollway` names the host's plugin's kinds folder, on nix-darwin and on NixOS

### Requirement: Flume reads Rollway's kinds from the plugin

Where Rollway's switch is on with a package and a plugin, the modules SHALL give Flume's module the source `rollway`, its `kinds_dir` the plugin's kinds folder and no roles file, a host's own value of each key winning, so Flume resolves `rollway/plan@<version>` from the plugin. With Rollway's switch off, no package or no plugin, they SHALL give no source `rollway` (the-module-gives-each-tool-the-settings-the-set-knows).

#### Scenario: The set's source of Rollway's kinds

- **WHEN** a system turns on `services.boomdrive`
- **THEN** `services.flume.sources.rollway.kinds_dir` is the set's plugin's kinds folder, which holds the kind `plan`, and the source names no roles file, on nix-darwin and on NixOS

#### Scenario: A host's own kinds folder for Rollway

- **WHEN** a system turns on `services.boomdrive` and sets `services.flume.sources.rollway.kinds_dir = "/srv/kinds/rollway"`
- **THEN** the source `rollway` names `/srv/kinds/rollway`, failing no assertion, on nix-darwin and on NixOS

#### Scenario: Rollway's switch off gives no source

- **WHEN** a system turns on `services.boomdrive` and sets `services.boomdrive.rollway.enable = false`
- **THEN** Flume's sources name no `rollway`, on nix-darwin and on NixOS

#### Scenario: No Rollway gives no source

- **WHEN** a system turns on `services.boomdrive` and sets `services.boomdrive.rollway.package = null`
- **THEN** no `rollway` is installed and Flume's sources name no `rollway`, on nix-darwin and on NixOS

#### Scenario: No plugin gives no source

- **WHEN** a system turns on `services.boomdrive` and sets `services.boomdrive.rollway.plugin = null`
- **THEN** the system profile holds the set's `rollway`, and Flume's sources name no `rollway`, on nix-darwin and on NixOS

### Requirement: The set locks no kind of Rollway's

The modules SHALL write no lock of Flume's and run no `flume kinds lock` for a kind of Rollway's. A host takes a launch of `rollway/plan` only once a person records the kind in the host's lock, or a repository's lock records it, as the act of trust (nothing-from-outside-runs-unlocked; a-launch-is-offered-only-to-hosts-that-can-take-it).

#### Scenario: No lock of Rollway's kind at activation

- **WHEN** a system turns on `services.boomdrive`
- **THEN** no activation step of the system names `flume kinds lock`, `flume.lock` or `rollway/plan`, on nix-darwin and on NixOS

### Requirement: The plan kind's commands find the set's Rollway

Where Flume's module and Rollway's switch are on with the set's Rollway, `flume host`'s service SHALL run with the system profile's programs on its `PATH`, and the system profile SHALL hold the set's `rollway`, so each command stage of `rollway/plan` that names `rollway` runs the set's (rollway-runs-on-hosts-and-in-the-cloud-and-never-in-ci).

#### Scenario: flume host's PATH on nix-darwin

- **WHEN** a nix-darwin system turns on `services.boomdrive` and names no Rollway
- **THEN** the launchd user agent `flume-host` sets a `PATH` that holds `/run/current-system/sw/bin`, and the system profile holds the set's `rollway`

#### Scenario: flume host's PATH on NixOS

- **WHEN** a NixOS system turns on `services.boomdrive` with `services.boomdrive.user = "alice"` and names no Rollway
- **THEN** the systemd user service `flume-host` sets a `PATH` that holds `/run/current-system/sw/bin`, and the system profile holds the set's `rollway`
