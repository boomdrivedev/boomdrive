## RENAMED Requirements

- FROM: `### Requirement: The flake gives each tool's version and minimum version`
- TO: `### Requirement: The flake gives each tool's version and range`

## MODIFIED Requirements

### Requirement: The flake gives each tool's version and range

For each of its three systems, the flake SHALL give `lib.versions.<system>`. It names boom, flume, ghostty, headwater, herdr, millpond, rex, sluice, timber and worktrunk, and no other tool. Each gives `requires`, the range that `nix/tool-requirements.nix` names, and `version`: the tag without the `v` that `lib.pinnedTag` reads for the tool's input in the set's lock, or, where it reads none, the version of the set's package of that name.

#### Scenario: Every system's versions

- **WHEN** the flake's outputs are evaluated for each of the three systems
- **THEN** `lib.versions.<system>` names the ten tools and no other, each tool's `requires` is the one `nix/tool-requirements.nix` names, and its `version` is the tag the lock pins its input at, without the `v`, for boom, flume, headwater, herdr, millpond, sluice, timber and worktrunk, and the `version` of `packages.<system>.<tool>` for ghostty and rex

#### Scenario: The runner and the plugins are not tools of the versions

- **WHEN** `lib.versions.<system>` is read for any system
- **THEN** it names no `boomdrive`, `default`, plugin, launcher or marketplace

### Requirement: The flake gives the text of versions.json

The flake SHALL give `lib.versionsJson`, the text of one JSON object: for each tool of `lib.versions`, an object of the tool's `version` and its `requires`, both strings, and nothing else. It SHALL name no version of the set and no runner, so it holds the same bytes under any version (`each-release-names-each-tools-version-range@d6e9b494e965`).

#### Scenario: The tree's versions

- **WHEN** the nix project's test reads `lib.versionsJson` of the flake's outputs as JSON
- **THEN** it names the ten tools that `lib.versions` names and no other key, and gives each tool the `version` and the `requires` that `lib.versions.<system>` gives it for each of the three systems

#### Scenario: No version of the set

- **WHEN** the nix project's test reads `lib.versionsJson` as JSON
- **THEN** it names no `boomdrive`, `default` or `set` key, and each tool's object holds the keys `requires` and `version` alone, and no `minimum` or `least`

### Requirement: The versions of every system agree

The text of `versions.json` SHALL be made only where each tool has a version and a range, and where every system gives the tool the same version and the same range. Otherwise `lib.versionsJson` SHALL fail to evaluate, naming each such tool and what each system gives it. So a release lists the versions that the set was checked against on every system.

#### Scenario: Two systems give two versions

- **WHEN** the check of `versions.json` runs on versions that give ghostty `1.4.0` on `aarch64-darwin` and `1.3.1` on `x86_64-linux`
- **THEN** it names ghostty, `aarch64-darwin`, `1.4.0`, `x86_64-linux` and `1.3.1`, and gives no text

#### Scenario: A tool with no version

- **WHEN** the check of `versions.json` runs on versions that give rex the version null on `aarch64-linux`
- **THEN** it names rex and `aarch64-linux`, and gives no text

#### Scenario: A tool with no range

- **WHEN** the check of `versions.json` runs on versions that give sluice the range null on `x86_64-linux`
- **THEN** it names sluice and `x86_64-linux`, and gives no text

#### Scenario: Versions that agree

- **WHEN** the check of `versions.json` runs on versions that give each tool one version and one range on every system
- **THEN** it names nothing, and gives the text of one object of those tools

## REMOVED Requirements

### Requirement: Each tool's minimum version is a version no newer than the set's

**Reason**: Each tool's object holds a range, `requires`, in place of a minimum version (`each-release-names-each-tools-version-range@d6e9b494e965`); the requirements `Each tool of the set has a range` and `The semver crate reads each tool's version and range` hold it.

**Migration**: None: no release carried `versions.json` before this change, and no module reads a tool's minimum version.

## ADDED Requirements

### Requirement: Each tool of the set has a range

`nix/tool-requirements.nix` SHALL name a range for each tool of `lib.versions`, and for no tool that the set does not hold, each a string in Cargo's version-requirement syntax (`each-release-names-each-tools-version-range@d6e9b494e965`). The flake's test SHALL fail for a tool with no range, a range of a tool the set does not hold, and a range that is no string, naming the tool.

#### Scenario: The tree's ranges

- **WHEN** `nix:test` runs on the tree
- **THEN** no case of the ranges fails

#### Scenario: A tool with no range

- **WHEN** the flake's test checks ranges that name no sluice, while the set holds sluice
- **THEN** it fails, naming sluice

#### Scenario: A range of a tool the set does not hold

- **WHEN** the flake's test checks ranges that name `crew`
- **THEN** it fails, naming `crew`

### Requirement: The semver crate reads each tool's version and range

The crate `boomdrive-versions` SHALL read a `versions.json` with the `semver` crate and give one finding, naming the tool and what it found, for each tool whose keys are not `version` and `requires`, whose version or range the `semver` crate does not read, or whose range does not hold its version. Its binary SHALL read the text on standard input, print each finding on a line, and exit 1 where any stands, else 0 (`each-release-names-each-tools-version-range@d6e9b494e965`).

#### Scenario: A range that does not hold the set's version

- **WHEN** `boomdrive-versions` reads flume at `0.53.0` with the range `>=0.48.0, <0.53.0`
- **THEN** it names flume, `>=0.48.0, <0.53.0` and `0.53.0`, and exits 1

#### Scenario: What is no range

- **WHEN** `boomdrive-versions` reads sluice at `0.126.0` with the range `latest`
- **THEN** it names sluice and `latest`, and exits 1

#### Scenario: What is no version

- **WHEN** `boomdrive-versions` reads timber at `v0.16.0` with the range `>=0.15.0, <0.17.0`
- **THEN** it names timber and `v0.16.0`, and exits 1

#### Scenario: A key other than version and requires

- **WHEN** `boomdrive-versions` reads boom with the keys `version`, `requires` and `minimum`
- **THEN** it names boom and `minimum`, and exits 1

#### Scenario: A prerelease in its range

- **WHEN** `boomdrive-versions` reads rex at `0.1.0-preview.14` with the range `>=0.1.0-preview.14, <0.2.0`
- **THEN** it names nothing, and exits 0

### Requirement: The flake's test reads the tree's ranges with the semver crate

The flake's test SHALL run `boomdrive-versions` over the text of the tree's `lib.versionsJson` and fail with each finding it names, and SHALL pass for the tree's own ranges. No code of the tree SHALL parse a range by hand (`each-release-names-each-tools-version-range@d6e9b494e965`).

#### Scenario: The tree's versions.json

- **WHEN** `nix:test` runs on the tree
- **THEN** `boomdrive-versions` names no finding of the tree's `lib.versionsJson`
