# Spec Delta

## ADDED Requirements

### Requirement: Where boom is turned on, Flume's agents take BOOM_DRIVE as a drive variable

Where `services.boom.enable` is on, with the set's switch or without, the modules SHALL set `services.flume.settings.agents.drive_variables` to `[ "BOOM_DRIVE" ]` at the modules' default priority, so that Flume sets `BOOM_DRIVE` to the place's drive for each agent it starts on the host. The modules SHALL give no other key of Flume's `agents`.

#### Scenario: boom's drive with the set's switch

- **WHEN** a system turns on `services.boomdrive` and `services.boom` and sets no key of Flume's `agents`
- **THEN** Flume's `settings.agents`, less its `null` keys, is `{ drive_variables = [ "BOOM_DRIVE" ]; }`, and the system fails no assertion, on nix-darwin and on NixOS

#### Scenario: boom's drive without the set's switch

- **WHEN** a system leaves `services.boomdrive` off, turns on `services.flume` and `services.boom`, and sets no key of Flume's `agents`
- **THEN** Flume's `settings.agents`, less its `null` keys, is `{ drive_variables = [ "BOOM_DRIVE" ]; }`, and the system fails no assertion, on nix-darwin and on NixOS

### Requirement: Without boom, the modules give Flume's agents no drive variable

Where `services.boom.enable` is off, the modules SHALL give no key of `services.flume.settings.agents`, with the set's switch or without.

#### Scenario: No drive variable with the set's switch alone

- **WHEN** a system turns on `services.boomdrive`, leaves `services.boom` off, and sets no key of Flume's `agents`
- **THEN** Flume's `settings.agents` is `null`, on nix-darwin and on NixOS

### Requirement: A host's own drive variables win whole

A host's own `services.flume.settings.agents.drive_variables` SHALL replace the modules' list whole, whatever it holds, `[ ]` among them. A key that a host sets in Flume's `agents` SHALL be kept beside the modules' `drive_variables`.

#### Scenario: A host's own drive variables

- **WHEN** a system turns on `services.boomdrive` and `services.boom` and sets `services.flume.settings.agents.drive_variables = [ "TIMBER_DRIVE" ]`
- **THEN** Flume's `settings.agents.drive_variables` is `[ "TIMBER_DRIVE" ]`, on nix-darwin and on NixOS

#### Scenario: A host that gives no drive variable

- **WHEN** a system turns on `services.boomdrive` and `services.boom` and sets `services.flume.settings.agents.drive_variables = [ ]`
- **THEN** Flume's `settings.agents.drive_variables` is `[ ]`, on nix-darwin and on NixOS

#### Scenario: A host's other key of the agents table

- **WHEN** a system turns on `services.boomdrive` and `services.boom` and sets `services.flume.settings.agents.keep_open = "2h"`
- **THEN** Flume's `settings.agents`, less its `null` keys, is `{ drive_variables = [ "BOOM_DRIVE" ]; keep_open = "2h"; }`, on nix-darwin and on NixOS

### Requirement: The README names the agents' drive variable

The README's install with nix SHALL say that where boom is on, the set names `BOOM_DRIVE` in `services.flume.settings.agents.drive_variables`, so that each agent Flume starts reads and writes boom's records of its place's drive. It SHALL say that a host's own list replaces the set's whole, and that Flume refuses a stage whose account's `env` gives a drive variable.

#### Scenario: The README's drive variable

- **WHEN** the README's install with nix is read
- **THEN** its words name `services.flume.settings.agents.drive_variables` and `BOOM_DRIVE`, say that a host's own list replaces the set's whole, and say that an account whose `env` gives `BOOM_DRIVE` has its stages refused
