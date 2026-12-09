## MODIFIED Requirements

### Requirement: The flake gives the family's host tools as packages

The flake SHALL give, for each of its three systems, the nineteen packages that the scenario *Every system's packages* names, and `default`, Flume's. `boomdrive` SHALL be the runner, built from this tree for crew's flake, which no module of the set installs (a-host-has-no-runner). The flake SHALL give no git, the host's own, no tool a repository pins, and nothing of crew's, crew's companions' or portless's (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

#### Scenario: Every system's packages

- **WHEN** the flake's outputs are evaluated for each of the three systems
- **THEN** each gives `boom`, `boom-claude-plugin`, `boomdrive`, `boomdrive-claude-plugins`, `boomdrive-launcher`, `flume`, `flume-herdr-plugin`, `ghostty`, `headwater`, `headwater-boomdrive-plugin`, `herdr`, `herdr-plugins`, `millpond`, `rex`, `sluice`, `sluice-herdr-plugin`, `timber`, `timber-herdr-plugin`, `worktrunk` and `default`, and no other package, each a derivation, and `default` is `flume`, and the flake gives no other system

#### Scenario: No tool of the host's own

- **WHEN** the flake's packages are listed for any system
- **THEN** none is git

#### Scenario: Nothing of crew's

- **WHEN** the flake's packages are listed for any system
- **THEN** none is `crew`, `pendingyou`, `pendingyou-herdr-plugin`, `plannotator`, `plannotator-herdr-plugin`, `plannotator-tui` or `portless`

### Requirement: The flake gives each tool's version and least version

For each of its three systems, the flake SHALL give `lib.versions.<system>`. It names boom, flume, ghostty, headwater, herdr, millpond, rex, sluice, timber and worktrunk, and no other tool. Each gives `version`, the version of the set's package of that name for the system, and `least`, the least version that `nix/least-versions.nix` names for the tool.

#### Scenario: Every system's versions

- **WHEN** the flake's outputs are evaluated for each of the three systems
- **THEN** `lib.versions.<system>` names the ten tools and no other, and each tool's `version` is the `version` of `packages.<system>.<tool>`, and its `least` is the one `nix/least-versions.nix` names

#### Scenario: The runner and the plugins are not tools of the versions

- **WHEN** `lib.versions.<system>` is read for any system
- **THEN** it names no `boomdrive`, `default`, plugin, launcher or marketplace

### Requirement: The flake and its lock name each tool of the set by its release tag

Each tool of the set that comes through its own flake, Flume, sluice, herdr, worktrunk, timber, boom and headwater, SHALL be named in `flake.nix` by a release tag, and the lock SHALL lock that tag. A tag in `flake.nix` that the lock does not lock SHALL fail the flake's type check, naming the tool and both tags. A tool of the set named by anything but a release tag SHALL fail it, naming the tool and what names it.

#### Scenario: A tag moved without the lock

- **WHEN** `flake.nix` names sluice's tag `v0.68.0` and the lock locks `v0.67.0`
- **THEN** the flake's type check fails, naming sluice, `v0.68.0` and `v0.67.0`

#### Scenario: A tool named by no release tag

- **WHEN** `flake.nix` and the lock name Flume by `main`
- **THEN** the flake's type check fails, naming flume and `main`

#### Scenario: herdr named by no release tag

- **WHEN** `flake.nix` and the lock name herdr by `main`
- **THEN** the flake's type check fails, naming herdr and `main`

#### Scenario: worktrunk named by no release tag

- **WHEN** `flake.nix` and the lock name worktrunk by `main`
- **THEN** the flake's type check fails, naming worktrunk and `main`

#### Scenario: timber named by no release tag

- **WHEN** `flake.nix` and the lock name timber by `main`
- **THEN** the flake's type check fails, naming timber and `main`

#### Scenario: boom named by no release tag

- **WHEN** `flake.nix` and the lock name boom by `main`
- **THEN** the flake's type check fails, naming boom and `main`

#### Scenario: headwater named by no release tag

- **WHEN** `flake.nix` and the lock name headwater by `main`
- **THEN** the flake's type check fails, naming headwater and `main`

#### Scenario: No input of crew's

- **WHEN** `flake.nix` and its lock are read
- **THEN** neither names an input `crew`, `pendingyou`, `llm-agents`, `herdr-pendingyou`, `herdr-annotate` or `portless`

## ADDED Requirements

### Requirement: headwater is headwater's own flake's, its git crates fetched by their hashes

The set's headwater SHALL be headwater's own flake's package at the release tag `flake.nix` names, its version the tag's without the `v`, but for its git crates, which SHALL be fetched by the hashes `nix/packages/headwater-git-crates.nix` holds, each at the revision headwater's `Cargo.lock` names at that tag, so the set evaluates against no store (the-flakes-set-is-each-tool-at-a-release-tag).

#### Scenario: headwater at its tag

- **WHEN** the flake's packages are evaluated for each system
- **THEN** `headwater` is built from headwater's flake's package, says the tag's version, and each git crate it fetches is held at its `Cargo.lock`'s revision

#### Scenario: A git crate held at another revision

- **WHEN** the test reads a hashes file whose `weir-capture` revision is not the one headwater's `Cargo.lock` names at the tag
- **THEN** it fails, naming `weir-capture`

### Requirement: headwater's Boomdrive plugin is headwater's, at headwater's tag

The set's `headwater-boomdrive-plugin` SHALL be headwater's Boomdrive plugin at the tag `flake.nix` names, at the set's headwater's version: headwater's flake's own package of the plugin where that tag's flake gives one, unchanged, and otherwise `plugins/boomdrive` of headwater's source at the tag, copied whole, nothing in it rewritten (plugins-come-from-the-tools-flake; a-boomdrive-plugin-is-one-flake-across-the-tools).

#### Scenario: The plugin at headwater's tag

- **WHEN** the flake's packages are evaluated for each system
- **THEN** `headwater-boomdrive-plugin` holds the adapter's declaration `adapter.toml` beside its schema, and the kind `bump` in its kinds folder, each as headwater's tree holds it at the tag, and its version is the set's `headwater`'s

#### Scenario: A plugin other than its headwater

- **WHEN** the check runs on a plugin at `0.2.1` and a headwater at `0.3.0`
- **THEN** it fails, naming `headwater-boomdrive-plugin`, `0.2.1` and `0.3.0`
