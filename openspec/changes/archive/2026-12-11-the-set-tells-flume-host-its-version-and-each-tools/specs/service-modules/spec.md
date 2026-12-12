## ADDED Requirements

### Requirement: Wherever the set installs Flume, the modules give Flume's configuration the set's versions

Where `services.flume.enable` is on, with the set's switch or without, the modules SHALL set `services.flume.settings.set`, which Flume's own module writes as `[set]` for flume host to tell the cloud, to two keys: `version`, the set's version, and `tools`, one key for each tool the set carries, each that tool's version. They SHALL give the set's versions in no other key of Flume's settings.

#### Scenario: The set's versions with the set's switch

- **WHEN** a system turns on `services.boomdrive` and sets no key of Flume's `set`
- **THEN** Flume's `settings.set` is `{ version = <the set's version>; tools = <each tool's version>; }`, and the system fails no assertion, on nix-darwin and on NixOS

#### Scenario: The set's versions without the set's switch

- **WHEN** a system leaves `services.boomdrive` off, turns on `services.flume`, and sets no key of Flume's `set`
- **THEN** Flume's `settings.set` is `{ version = <the set's version>; tools = <each tool's version>; }`, and the system fails no assertion, on nix-darwin and on NixOS

### Requirement: The set's version is its release's, computed from the tree

The `version` that the modules give SHALL be the workspace version of the tree's `Cargo.toml`, with no `v`, the version that `set-version.sh` writes into each release commit. A host on a release's tag, such as `v0.55.9`, gives that release's version, `0.55.9`. A host on `main` gives `0.0.0`. No one types it by hand.

#### Scenario: The set's version is the tree's

- **WHEN** a system turns on `services.boomdrive`
- **THEN** Flume's `settings.set.version` is `[workspace.package] version` of the tree's `Cargo.toml`, `0.0.0` on `main`, on nix-darwin and on NixOS

### Requirement: Each tool's version is the version of the set's package of it

The `tools` that the modules give SHALL name each tool of the flake's `lib.versions` for the host's system whose `version` is not `null`, and no other. Each value SHALL be that tool's `version`, the version of the set's package of that tool for the host's system, such as `boom = "0.39.0"`. The modules and `lib.versions` SHALL read the versions from one expression, so the two never differ.

#### Scenario: Each tool's version is the set's

- **WHEN** a system turns on `services.boomdrive`
- **THEN** Flume's `settings.set.tools` names each tool of `lib.versions.<system>` whose `version` is not `null`, and no other, each with that `version`, on nix-darwin and on NixOS

### Requirement: The set's versions take Flume's forms

Each version that the modules give SHALL be 1 to 64 characters, a digit first, then letters, digits, `.`, `+`, `_` and `-`. Each tool's name SHALL be 1 to 64 lowercase letters, digits and `-`, a letter or a digit first, and the tools SHALL name at most 63 tools other than `flume`. These are the forms that Flume's `[set]` takes, so Flume never refuses the set's `[set]`.

#### Scenario: The set's versions in Flume's forms

- **WHEN** a system turns on `services.boomdrive`
- **THEN** Flume's `settings.set.version` and each version of its `tools` take Flume's form of a version, each tool's name takes Flume's form of a name, and its `tools` name at most 63 tools other than `flume`, on nix-darwin and on NixOS

### Requirement: Without Flume, the modules give no set's versions

Where `services.flume.enable` is off, the modules SHALL give no `services.flume.settings.set`, with the set's switch or without.

#### Scenario: No set's versions without Flume

- **WHEN** a system turns on `services.boomdrive`, sets `services.flume.enable = false`, and sets no key of Flume's `set`
- **THEN** Flume's `settings` hold no `set`, on nix-darwin and on NixOS

### Requirement: A host does not restate the set's versions

The modules SHALL give `set` at the modules' normal priority. A host's own `services.flume.settings.set.version` that differs from the set's SHALL fail evaluation. A host's value given by `lib.mkForce` SHALL win.

#### Scenario: A host's own set version

- **WHEN** a system turns on `services.boomdrive` and sets `services.flume.settings.set.version = "9.9.9"`
- **THEN** the system does not evaluate, on nix-darwin and on NixOS

#### Scenario: A host's forced set version

- **WHEN** a system turns on `services.boomdrive` and sets `services.flume.settings.set.version = lib.mkForce "9.9.9"`
- **THEN** Flume's `settings.set.version` is `9.9.9`, and its `tools` are the set's, on nix-darwin and on NixOS

### Requirement: The README names the set's versions

The README's install with nix SHALL say that wherever the set installs Flume, the set gives Flume's configuration `[set]`: the set's version and each tool's version that the set carries, which flume host tells the cloud. It SHALL say that a host does not give them, and that a Mac set up by the install alone gives none, so its flume host tells Flume's version alone.

#### Scenario: The README's set's versions

- **WHEN** the README's install with nix is read
- **THEN** its words name `services.flume.settings.set` and `[set]`, say that it holds the set's version and each tool's version, say that flume host tells them to the cloud, and say that a Mac set up by the install alone gives none
