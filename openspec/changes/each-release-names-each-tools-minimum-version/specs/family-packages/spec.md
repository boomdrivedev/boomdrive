## RENAMED Requirements

- FROM: `### Requirement: The flake gives each tool's version and least version`
- TO: `### Requirement: The flake gives each tool's version and minimum version`

## REMOVED Requirements

### Requirement: Each tool's least version is a version no newer than the set's

**Reason**: The key `least` is no word that software uses for a tool's oldest supported version (`each-release-names-each-tools-minimum-version@6d66095726f4`). "Each tool's minimum version is a version no newer than the set's" holds the same check over `nix/minimum-versions.nix`.

**Migration**: None: the versions move from `nix/least-versions.nix` to `nix/minimum-versions.nix` unchanged, and no host reads either file.

## MODIFIED Requirements

### Requirement: The flake gives each tool's version and minimum version

For each of its three systems, the flake SHALL give `lib.versions.<system>`. It names boom, flume, ghostty, headwater, herdr, millpond, rex, sluice, timber and worktrunk, and no other tool. Each gives `minimum`, the minimum version that `nix/minimum-versions.nix` names, and `version`: the tag without the `v` that `lib.pinnedTag` reads for the tool's input in the set's lock, or, where it reads none, the version of the set's package of that name.

#### Scenario: Every system's versions

- **WHEN** the flake's outputs are evaluated for each of the three systems
- **THEN** `lib.versions.<system>` names the ten tools and no other, each tool's `minimum` is the one `nix/minimum-versions.nix` names, and its `version` is the tag the lock pins its input at, without the `v`, for boom, flume, headwater, herdr, millpond, sluice, timber and worktrunk, and the `version` of `packages.<system>.<tool>` for ghostty and rex

#### Scenario: The runner and the plugins are not tools of the versions

- **WHEN** `lib.versions.<system>` is read for any system
- **THEN** it names no `boomdrive`, `default`, plugin, launcher or marketplace

### Requirement: The flake gives the text of versions.json

The flake SHALL give `lib.versionsJson`, the text of one JSON object: for each tool of `lib.versions`, an object of the tool's `version` and its `minimum`, both strings, and nothing else. It SHALL name no version of the set and no runner, so it holds the same bytes under any version (`each-release-names-each-tools-minimum-version@6d66095726f4`).

#### Scenario: The tree's versions

- **WHEN** the nix project's test reads `lib.versionsJson` of the flake's outputs as JSON
- **THEN** it names the ten tools that `lib.versions` names and no other key, and gives each tool the `version` and the `minimum` that `lib.versions.<system>` gives it for each of the three systems

#### Scenario: No version of the set

- **WHEN** the nix project's test reads `lib.versionsJson` as JSON
- **THEN** it names no `boomdrive`, `default` or `set` key, and each tool's object holds the keys `minimum` and `version` alone, and no `least`

### Requirement: The versions of every system agree

The text of `versions.json` SHALL be made only where each tool has a version and a minimum version, and where every system gives the tool the same version and the same minimum version. Otherwise `lib.versionsJson` SHALL fail to evaluate, naming each such tool and what each system gives it. So a release lists the versions that the set was checked against on every system.

#### Scenario: Two systems give two versions

- **WHEN** the check of `versions.json` runs on versions that give ghostty `1.4.0` on `aarch64-darwin` and `1.3.1` on `x86_64-linux`
- **THEN** it names ghostty, `aarch64-darwin`, `1.4.0`, `x86_64-linux` and `1.3.1`, and gives no text

#### Scenario: A tool with no version

- **WHEN** the check of `versions.json` runs on versions that give rex the version null on `aarch64-linux`
- **THEN** it names rex and `aarch64-linux`, and gives no text

#### Scenario: Versions that agree

- **WHEN** the check of `versions.json` runs on versions that give each tool one version and one minimum version on every system
- **THEN** it names nothing, and gives the text of one object of those tools

## ADDED Requirements

### Requirement: Each tool's minimum version is a version no newer than the set's

The flake's test SHALL fail where `nix/minimum-versions.nix` names no minimum version for a tool of `lib.versions`, names a tool that the set does not hold, or gives a minimum version that is not a version or is newer than the set's version of the tool. Each failure SHALL name the tool and what it found. The test SHALL pass for the tree's own file.

#### Scenario: The tree's minimum versions

- **WHEN** `nix:test` runs on the tree
- **THEN** no case of the minimum versions fails

#### Scenario: A minimum version newer than the set's

- **WHEN** the check runs on flume at `0.38.3` in the set, with the minimum version `0.39.0`
- **THEN** it fails, naming flume, `0.39.0` and `0.38.3`

#### Scenario: A tool with no minimum version

- **WHEN** the check runs on minimum versions that name no sluice, while the set holds sluice
- **THEN** it fails, naming sluice

#### Scenario: A minimum version of a tool the set does not hold

- **WHEN** the check runs on minimum versions that name `crew`
- **THEN** it fails, naming `crew`

#### Scenario: What is not a version

- **WHEN** the check runs on sluice at `0.116.8` in the set, with the minimum version `latest`
- **THEN** it fails, naming sluice and `latest`
