## ADDED Requirements

### Requirement: The flake gives the text of versions.json

The flake SHALL give `lib.versionsJson`, the text of one JSON object: for each tool of `lib.versions`, an object of the tool's `version` and its `least`, both strings, and nothing else. It SHALL name no version of the set and no runner, so it holds the same bytes under any version (`each-release-names-each-tools-least-version@6bf7d878f195`).

#### Scenario: The tree's versions

- **WHEN** the nix project's test reads `lib.versionsJson` of the flake's outputs as JSON
- **THEN** it names the ten tools that `lib.versions` names and no other key, and gives each tool the `version` and the `least` that `lib.versions.<system>` gives it for each of the three systems

#### Scenario: No version of the set

- **WHEN** the nix project's test reads `lib.versionsJson` as JSON
- **THEN** it names no `boomdrive`, `default` or `set` key, and each tool's object holds the keys `least` and `version` alone

### Requirement: The versions of every system agree

The text of `versions.json` SHALL be made only where each tool has a version and a least version, and where every system gives the tool the same version and the same least version. Otherwise `lib.versionsJson` SHALL fail to evaluate, naming each such tool and what each system gives it. So a release lists the versions that the set was checked against on every system.

#### Scenario: Two systems give two versions

- **WHEN** the check of `versions.json` runs on versions that give ghostty `1.4.0` on `aarch64-darwin` and `1.3.1` on `x86_64-linux`
- **THEN** it names ghostty, `aarch64-darwin`, `1.4.0`, `x86_64-linux` and `1.3.1`, and gives no text

#### Scenario: A tool with no version

- **WHEN** the check of `versions.json` runs on versions that give rex the version null on `aarch64-linux`
- **THEN** it names rex and `aarch64-linux`, and gives no text

#### Scenario: Versions that agree

- **WHEN** the check of `versions.json` runs on versions that give each tool one version and one least version on every system
- **THEN** it names nothing, and gives the text of one object of those tools
