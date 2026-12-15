## ADDED Requirements

### Requirement: The modules install Rollway by its own switch, replaceable or dropped

`services.boomdrive.rollway.enable` SHALL be `services.boomdrive.enable` by default, a host's own value winning. Where it is on, with the set's switch or without, the modules SHALL put `services.boomdrive.rollway.package` in the system profile: the set's `rollway` for the host's system by default, a host's own replacing it, and none for `null`. Where it is off, they SHALL install no Rollway (each-tool-of-the-set-has-a-switch-of-its-own).

#### Scenario: Rollway with the set's switch

- **WHEN** a system turns on `services.boomdrive` and names no Rollway
- **THEN** it evaluates, failing no assertion, and the system profile holds the set's `rollway`, on nix-darwin and on NixOS

#### Scenario: A host's own Rollway

- **WHEN** a system turns on `services.boomdrive`, and `services.boomdrive.rollway.package` is a package of the host's own
- **THEN** the system profile holds it and not the set's `rollway`, on nix-darwin and on NixOS

#### Scenario: No Rollway of the set's

- **WHEN** a system turns on `services.boomdrive`, and `services.boomdrive.rollway.package` is `null`
- **THEN** the system evaluates and its profile holds no `rollway` of the set's, on nix-darwin and on NixOS

#### Scenario: Rollway's switch off with the set's

- **WHEN** a system turns on `services.boomdrive` and sets `services.boomdrive.rollway.enable = false`
- **THEN** its system profile holds no `rollway` of the set's, on nix-darwin and on NixOS

#### Scenario: No Rollway without the set's switch

- **WHEN** a system imports the platform's module, leaves `services.boomdrive` off and does not turn Rollway on
- **THEN** its system profile holds no `rollway` of the set's, on nix-darwin and on NixOS

#### Scenario: Rollway without the set's switch

- **WHEN** a system leaves `services.boomdrive` off and turns on `services.boomdrive.rollway.enable` alone, with no primary user on nix-darwin and no `services.boomdrive.user` on NixOS
- **THEN** it evaluates, failing no assertion, and its system profile holds the set's `rollway` and no other package of the set's, on nix-darwin and on NixOS

### Requirement: The modules run nothing of Rollway's

The modules SHALL start no service of Rollway's and run no step of Rollway's: no launchd daemon or agent, no systemd unit and no activation step SHALL name the set's `rollway`. They SHALL write no file of Rollway's and give no tool a setting of Rollway's.

#### Scenario: No step of Rollway's

- **WHEN** a system turns on `services.boomdrive` and names no Rollway
- **THEN** no launchd daemon or agent, no systemd unit and no activation step of the system names the set's `rollway`, on nix-darwin and on NixOS

## MODIFIED Requirements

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
- **THEN** its system profile holds the set's `flume`, `sluice`, `timber`, `boom`, `herdr`, `rex`, `ghostty`, `boomdrive-launcher`, `worktrunk`, `headwater` and `rollway`, each by the store path the set gives, and no `boomdrive`, on nix-darwin and on NixOS
