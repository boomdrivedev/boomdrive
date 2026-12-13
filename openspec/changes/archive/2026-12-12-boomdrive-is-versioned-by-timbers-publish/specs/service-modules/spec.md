# Spec Delta

## ADDED Requirements

### Requirement: services.boomdrive.version takes the set's release tag

The modules SHALL declare `services.boomdrive.version`: the set's release tag, `v<major>.<minor>.<patch>`, or `null`, its default. The flake that pins the set SHALL fill it with `lib.pinnedTag` of its own lock, and no one types it (`the-set-gives-flume-its-versions-in-host-set@2411e4e21d19`). A value that is not such a tag SHALL fail evaluation, naming the option.

#### Scenario: The option's default

- **WHEN** a system turns on `services.boomdrive` and sets no `services.boomdrive.version`
- **THEN** `services.boomdrive.version` is `null`, on nix-darwin and on NixOS

#### Scenario: A value that is no release tag

- **WHEN** a system sets `services.boomdrive.version = "0.56.0"`, then `"main"`
- **THEN** the system does not evaluate, naming `services.boomdrive.version`, on nix-darwin and on NixOS

#### Scenario: The tag of a pinning flake's lock

- **WHEN** a system sets `services.boomdrive.version` to `lib.pinnedTag` of a lock that pins the set at `v0.56.0`
- **THEN** `services.boomdrive.version` is `v0.56.0`, on nix-darwin and on NixOS

### Requirement: The set's version is the tag that the flake pinning the set gives

The `version` that the modules give Flume's `set` SHALL be `services.boomdrive.version` without the `v`, since Flume's `[set]` takes a version that starts with a digit. A host on the tag `v0.56.0` gives `0.56.0`. No file of the tree gives it.

#### Scenario: The set's version is its pin's

- **WHEN** a system turns on `services.boomdrive` and sets `services.boomdrive.version = "v0.56.0"`
- **THEN** Flume's `settings.set.version` is `0.56.0`, on nix-darwin and on NixOS

### Requirement: Without the set's tag, the modules give no set's versions

Where `services.boomdrive.version` is `null`, such as for a set that a flake pins by a revision, the modules SHALL give no `services.flume.settings.set`, with the set's switch or without, and flume host tells Flume's version alone (`the-set-gives-flume-its-versions-in-host-set@2411e4e21d19`).

#### Scenario: No tag, no set's versions

- **WHEN** a system turns on `services.boomdrive`, sets no `services.boomdrive.version` and sets no key of Flume's `set`
- **THEN** Flume's `settings` hold no `set`, and the system fails no assertion, on nix-darwin and on NixOS

### Requirement: Each tool's version is its version in lib.versions

The `tools` that the modules give SHALL name each tool of the flake's `lib.versions` for the host's system whose `version` is not `null`, and no other. Each value SHALL be that tool's `version` there, the tag that the set's lock pins the tool at, such as `boom = "0.39.0"`. The modules and `lib.versions` SHALL read the versions from one expression, so the two never differ.

#### Scenario: Each tool's version is the set's

- **WHEN** a system turns on `services.boomdrive` and sets `services.boomdrive.version = "v0.56.0"`
- **THEN** Flume's `settings.set.tools` names each tool of `lib.versions.<system>` whose `version` is not `null`, and no other, each with that `version`, on nix-darwin and on NixOS

## MODIFIED Requirements

### Requirement: Wherever the set installs Flume, the modules give Flume's configuration the set's versions

Where `services.flume.enable` is on, with the set's switch or without, and `services.boomdrive.version` holds a release tag, the modules SHALL set `services.flume.settings.set`, which Flume's own module writes as `[set]` for flume host to tell the cloud, to two keys: `version`, the set's version, and `tools`, each tool the set carries with its version. They SHALL give the set's versions in no other key of Flume's settings.

#### Scenario: The set's versions with the set's switch

- **WHEN** a system turns on `services.boomdrive`, sets `services.boomdrive.version = "v0.56.0"` and sets no key of Flume's `set`
- **THEN** Flume's `settings.set` is `{ version = "0.56.0"; tools = <each tool's version>; }`, and the system fails no assertion, on nix-darwin and on NixOS

#### Scenario: The set's versions without the set's switch

- **WHEN** a system leaves `services.boomdrive` off, turns on `services.flume`, sets `services.boomdrive.version = "v0.56.0"` and sets no key of Flume's `set`
- **THEN** Flume's `settings.set` is `{ version = "0.56.0"; tools = <each tool's version>; }`, and the system fails no assertion, on nix-darwin and on NixOS

### Requirement: The set's versions take Flume's forms

Each version that the modules give SHALL be 1 to 64 characters, a digit first, then letters, digits, `.`, `+`, `_` and `-`. Each tool's name SHALL be 1 to 64 lowercase letters, digits and `-`, a letter or a digit first, and the tools SHALL name at most 63 tools other than `flume`. These are the forms that Flume's `[set]` takes, so Flume never refuses the set's `[set]`.

#### Scenario: The set's versions in Flume's forms

- **WHEN** a system turns on `services.boomdrive` and sets `services.boomdrive.version = "v0.56.0"`
- **THEN** Flume's `settings.set.version` and each version of its `tools` take Flume's form of a version, each tool's name takes Flume's form of a name, and its `tools` name at most 63 tools other than `flume`, on nix-darwin and on NixOS

### Requirement: A host does not restate the set's versions

The modules SHALL give `set` at the modules' normal priority. A host's own `services.flume.settings.set.version` that differs from the set's SHALL fail evaluation. A host's value given by `lib.mkForce` SHALL win.

#### Scenario: A host's own set version

- **WHEN** a system turns on `services.boomdrive`, sets `services.boomdrive.version = "v0.56.0"` and sets `services.flume.settings.set.version = "9.9.9"`
- **THEN** the system does not evaluate, on nix-darwin and on NixOS

#### Scenario: A host's forced set version

- **WHEN** a system turns on `services.boomdrive`, sets `services.boomdrive.version = "v0.56.0"` and sets `services.flume.settings.set.version = lib.mkForce "9.9.9"`
- **THEN** Flume's `settings.set.version` is `9.9.9`, and its `tools` are the set's, on nix-darwin and on NixOS

### Requirement: The README names the set's versions

The README's install with nix SHALL say that wherever the set installs Flume, the set gives Flume's configuration `[set]`: the set's version and each tool's version that the set carries, which flume host tells the cloud. It SHALL say that the flake that pins the set fills `services.boomdrive.version` with `lib.pinnedTag` of its own lock, that without it no `[set]` is given, and that a Mac set up by the install alone gives none.

#### Scenario: The README's set's versions

- **WHEN** the README's install with nix is read
- **THEN** its words name `services.flume.settings.set`, `[set]`, `services.boomdrive.version` and `lib.pinnedTag`, say that it holds the set's version and each tool's version, say that flume host tells them to the cloud, and say that a flake that gives no tag, and a Mac set up by the install alone, give none

## REMOVED Requirements

### Requirement: The set's version is its release's, computed from the tree

**Reason**: No file of the tree carries the set's version, and a flake knows its revision but never its tag (`no-file-of-a-tree-carries-a-version`, `the-set-gives-flume-its-versions-in-host-set@2411e4e21d19`).
**Migration**: The requirement `The set's version is the tag that the flake pinning the set gives`. A flake that pins the set sets `services.boomdrive.version` with `lib.pinnedTag`.

### Requirement: Each tool's version is the version of the set's package of it

**Reason**: A tool's version is the tag that the set's lock pins it at, which holds once a tool's package names no version (`no-file-of-a-tree-carries-a-version`).
**Migration**: The requirement `Each tool's version is its version in lib.versions`.
