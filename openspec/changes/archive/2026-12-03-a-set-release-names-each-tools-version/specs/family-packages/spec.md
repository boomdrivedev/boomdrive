## ADDED Requirements

### Requirement: The flake gives each tool's version and least version

For each of its three systems, the flake SHALL give `lib.versions.<system>`. It names boom, crew, flume, ghostty, herdr, millpond, pendingyou, plannotator, plannotator-tui, portless, rex, sluice, timber and worktrunk, and no other tool. Each gives `version`, the version of the set's package of that name for the system, and `least`, the least version that `nix/least-versions.nix` names for the tool.

#### Scenario: Every system's versions

- **WHEN** the flake's outputs are evaluated for each of the three systems
- **THEN** `lib.versions.<system>` names the fourteen tools and no other, and each tool's `version` is the `version` of `packages.<system>.<tool>`, and its `least` is the one `nix/least-versions.nix` names

#### Scenario: The runner and the plugins are not tools of the versions

- **WHEN** `lib.versions.<system>` is read for any system
- **THEN** it names no `boomdrive`, `default`, plugin, launcher or marketplace

### Requirement: Each tool's least version is a version no newer than the set's

The flake's test SHALL fail where `nix/least-versions.nix` names no least version for a tool of `lib.versions`, names a tool that the set does not hold, or gives a least version that is not a version or is newer than the set's version of the tool. Each failure SHALL name the tool and what it found. The test SHALL pass for the tree's own file.

#### Scenario: The tree's least versions

- **WHEN** `nix:test` runs on the tree
- **THEN** no case of the least versions fails

#### Scenario: A least version newer than the set's

- **WHEN** the check runs on flume at `0.38.3` in the set, with the least version `0.39.0`
- **THEN** it fails, naming flume, `0.39.0` and `0.38.3`

#### Scenario: A tool with no least version

- **WHEN** the check runs on least versions that name no sluice, while the set holds sluice
- **THEN** it fails, naming sluice

#### Scenario: A least version of a tool the set does not hold

- **WHEN** the check runs on least versions that name `git`
- **THEN** it fails, naming `git`

#### Scenario: What is not a version

- **WHEN** the check runs on crew at `0.68.1` in the set, with the least version `latest`
- **THEN** it fails, naming crew and `latest`

### Requirement: Each tool's version is the same on every system

The flake's test SHALL fail where a tool of `lib.versions` gives one version on one system and another version on another system, naming the tool, both systems and both versions. The notes of a release take one system's versions, so this holds those versions for every system.

#### Scenario: The tree's versions on every system

- **WHEN** `nix:test` runs on the tree
- **THEN** no case of the versions across systems fails

#### Scenario: A version that differs between systems

- **WHEN** the check runs on ghostty at `1.4.0` on `aarch64-darwin` and at `1.3.1` on `x86_64-linux`
- **THEN** it fails, naming ghostty, both systems, `1.4.0` and `1.3.1`
