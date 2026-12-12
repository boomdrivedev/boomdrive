## ADDED Requirements

### Requirement: Wherever the set installs Flume, the modules give Flume's configuration the set's versions

Where `services.flume.enable` is on, with the set's switch or without, the modules SHALL set `services.flume.settings.host.set`, which Flume's own module writes as `[host.set]` for flume host to tell the cloud, to two keys: `version`, the set's version, and `tools`, one key for each tool the set carries, each that tool's version. They SHALL give the set's versions in no other key of Flume's `[host]`.

#### Scenario: The set's versions with the set's switch

- **WHEN** a system turns on `services.boomdrive` and sets no key of Flume's `host`
- **THEN** Flume's `settings.host`, less its `null` keys, is `{ multiplexer = "herdr"; set = { version = <the set's version>; tools = <each tool's version>; }; terminal_app = "ghostty"; }`, the terminal and the window being those that the modules give where herdr and Ghostty are on, and the system fails no assertion, on nix-darwin and on NixOS

#### Scenario: The set's versions without the set's switch

- **WHEN** a system leaves `services.boomdrive` off, turns on `services.flume`, and sets no key of Flume's `host`
- **THEN** Flume's `settings.host`, less its `null` keys, is `{ set = { version = <the set's version>; tools = <each tool's version>; }; }`, and the system fails no assertion, on nix-darwin and on NixOS

### Requirement: The set's version is its release tag, computed from the tree

The `version` that the modules give SHALL be `v` followed by the workspace version of the tree's `Cargo.toml`, the version that `set-version.sh` writes into each release commit. A host on a release's tag gives that tag, such as `v0.55.9`. A host on `main` gives `v0.0.0`. No one types it by hand.

#### Scenario: The set's version is the tree's

- **WHEN** a system turns on `services.boomdrive`
- **THEN** Flume's `settings.host.set.version` is `v` followed by `[workspace.package] version` of the tree's `Cargo.toml`, `v0.0.0` on `main`, on nix-darwin and on NixOS

### Requirement: Each tool's version is the version of the set's package of it

The `tools` that the modules give SHALL name each tool of the flake's `lib.versions` for the host's system whose `version` is not `null`, and no other. Each value SHALL be that tool's `version`, the version of the set's package of that tool for the host's system, with no `v`, such as `boom = "0.39.0"`. The modules and `lib.versions` SHALL read the versions from one expression, so the two never differ.

#### Scenario: Each tool's version is the set's

- **WHEN** a system turns on `services.boomdrive`
- **THEN** Flume's `settings.host.set.tools` names each tool of `lib.versions.<system>` whose `version` is not `null`, and no other, each with that `version`, on nix-darwin and on NixOS

### Requirement: Without Flume, the modules give no set's versions

Where `services.flume.enable` is off, the modules SHALL give no `set` of `services.flume.settings.host`, with the set's switch or without.

#### Scenario: No set's versions without Flume

- **WHEN** a system turns on `services.boomdrive`, sets `services.flume.enable = false`, and sets no key of Flume's `host`
- **THEN** Flume's `settings.host` holds no `set`, on nix-darwin and on NixOS

### Requirement: A host's other keys of the host table stay beside the set's versions

A key that a host sets in Flume's `host` SHALL be kept beside the modules' `set`.

#### Scenario: A host's other key of the host table

- **WHEN** a system turns on `services.boomdrive` and sets `services.flume.settings.host.agents = 4`
- **THEN** Flume's `settings.host`, less its `null` keys, is `{ agents = 4; multiplexer = "herdr"; set = { version = <the set's version>; tools = <each tool's version>; }; terminal_app = "ghostty"; }`, on nix-darwin and on NixOS

### Requirement: A host does not restate the set's versions

The modules SHALL give `set` at the modules' normal priority. A host's own `services.flume.settings.host.set.version` that differs from the set's SHALL fail evaluation. A host's value given by `lib.mkForce` SHALL win.

#### Scenario: A host's own set version

- **WHEN** a system turns on `services.boomdrive` and sets `services.flume.settings.host.set.version = "v9.9.9"`
- **THEN** the system does not evaluate, on nix-darwin and on NixOS

#### Scenario: A host's forced set version

- **WHEN** a system turns on `services.boomdrive` and sets `services.flume.settings.host.set.version = lib.mkForce "v9.9.9"`
- **THEN** Flume's `settings.host.set.version` is `v9.9.9`, and its `tools` are the set's, on nix-darwin and on NixOS

### Requirement: The README names the set's versions

The README's install with nix SHALL say that wherever the set installs Flume, the set gives Flume's configuration `[host.set]`: the set's release tag and each tool's version that the set carries, which flume host tells the cloud. It SHALL say that a host does not give them, and that a Mac set up by the install alone gives none, so its flume host tells flume's version alone.

#### Scenario: The README's set's versions

- **WHEN** the README's install with nix is read
- **THEN** its words name `services.flume.settings.host.set` and `[host.set]`, say that it holds the set's release tag and each tool's version, say that flume host tells them to the cloud, and say that a Mac set up by the install alone gives none
