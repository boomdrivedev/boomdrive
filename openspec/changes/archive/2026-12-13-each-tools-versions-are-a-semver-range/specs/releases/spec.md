## MODIFIED Requirements

### Requirement: The notes name versions.json

After the section `Moving a host`, the notes SHALL hold a section `Tools` of one line, which says that each tool of the set, its version in the set and the SemVer range of its versions that the set runs with are in `versions.json`, beside `install.sh` (`each-release-names-each-tools-version-range@d6e9b494e965`). The notes SHALL hold no table of the tools.

#### Scenario: The tools of a release

- **WHEN** the newest release tag is `v0.1.0`, followed by `fix(nix): a fix`, and `git cliff --unreleased --tag v0.1.1` runs under `cliff.toml`
- **THEN** the section `Tools` follows `Moving a host`, holds one line that names `versions.json` and `install.sh`, and holds no table

### Requirement: Each output of the flake is a file that its moon task makes

The component `flake` SHALL pack each of its outputs with timber's `file` projection, as its own bytes. `.config/timber.toml` SHALL name the moon task that makes each output: `root:release-install` for `install.sh` and `nix:release-versions` for `versions.json`, and no other task (`each-release-names-each-tools-version-range@d6e9b494e965`).

#### Scenario: The outputs' projections and tasks

- **WHEN** the nix project's test reads `.config/timber.toml` as TOML
- **THEN** the component `flake`'s `projections` give `file` for `install.sh` and for `versions.json`, `[build.outputs."install.sh"]` gives the task `root:release-install`, and `[build.outputs."versions.json"]` gives the task `nix:release-versions`

#### Scenario: An output with no task

- **WHEN** a copy of the policy names no `[build.outputs."versions.json"]`
- **THEN** the nix project's publish case names `versions.json` and `nix:release-versions`

#### Scenario: An output of another projection

- **WHEN** a copy of the policy gives `install.sh` the projection `npm`
- **THEN** the nix project's publish case names `install.sh` and `npm`

### Requirement: The release's versions.json is the flake's

`nix:release-versions` SHALL write the text of the flake's `lib.versionsJson`, unchanged, to `dist/versions.json`, its one declared output. So each release's `versions.json` lists each tool of the set, its version and its range, as the flake that the release tags gives them (`each-release-names-each-tools-version-range@d6e9b494e965`).

#### Scenario: The task

- **WHEN** the nix project's test reads `nix/moon.yml`
- **THEN** the task `release-versions` writes `lib.versionsJson` of the workspace's flake to `dist/versions.json`, declares `dist/versions.json` as its one output, reads the flake's files, and carries no layer's tag
