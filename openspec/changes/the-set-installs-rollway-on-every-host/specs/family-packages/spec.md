## MODIFIED Requirements

### Requirement: The flake gives the family's host tools as packages

The flake SHALL give, for each of its three systems, the twenty packages that the scenario *Every system's packages* names, and `default`, Flume's. `boomdrive` SHALL be the runner, built from this tree for crew's flake, which no module of the set installs (a-host-has-no-runner). The flake SHALL give no git, the host's own, no tool a repository pins, and nothing of crew's, crew's companions' or portless's (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

#### Scenario: Every system's packages

- **WHEN** the flake's outputs are evaluated for each of the three systems
- **THEN** each gives `boom`, `boom-claude-plugin`, `boomdrive`, `boomdrive-claude-plugins`, `boomdrive-launcher`, `flume`, `flume-herdr-plugin`, `ghostty`, `headwater`, `headwater-boomdrive-plugin`, `herdr`, `herdr-plugins`, `millpond`, `rex`, `rollway`, `sluice`, `sluice-herdr-plugin`, `timber`, `timber-herdr-plugin`, `worktrunk` and `default`, and no other package, each a derivation, and `default` is `flume`, and the flake gives no other system

#### Scenario: No tool of the host's own

- **WHEN** the flake's packages are listed for any system
- **THEN** none is git

#### Scenario: Nothing of crew's

- **WHEN** the flake's packages are listed for any system
- **THEN** none is `crew`, `pendingyou`, `pendingyou-herdr-plugin`, `plannotator`, `plannotator-herdr-plugin`, `plannotator-tui` or `portless`

### Requirement: The flake gives each tool's version and range

For each of its three systems, the flake SHALL give `lib.versions.<system>`. It names boom, flume, ghostty, headwater, herdr, millpond, rex, rollway, sluice, timber and worktrunk, and no other tool. Each gives `requires`, the range that `nix/tool-requirements.nix` names, and `version`: the tag without the `v` that `lib.pinnedTag` reads for the tool's input in the set's lock, or, where it reads none, the version of the set's package of that name.

#### Scenario: Every system's versions

- **WHEN** the flake's outputs are evaluated for each of the three systems
- **THEN** `lib.versions.<system>` names the eleven tools and no other, each tool's `requires` is the one `nix/tool-requirements.nix` names, and its `version` is the tag the lock pins its input at, without the `v`, for boom, flume, headwater, herdr, millpond, rollway, sluice, timber and worktrunk, and the `version` of `packages.<system>.<tool>` for ghostty and rex

#### Scenario: The runner and the plugins are not tools of the versions

- **WHEN** `lib.versions.<system>` is read for any system
- **THEN** it names no `boomdrive`, `default`, plugin, launcher or marketplace

### Requirement: The flake and its lock name each tool of the set by its release tag

Each tool of the set that comes through its own flake, Flume, sluice, herdr, worktrunk, timber, boom, headwater and Rollway, SHALL be named in `flake.nix` by a release tag, and the lock SHALL lock that tag. A tag in `flake.nix` that the lock does not lock SHALL fail the flake's type check, naming the tool and both tags. A tool of the set named by anything but a release tag SHALL fail it, naming the tool and what names it.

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

#### Scenario: Rollway named by no release tag

- **WHEN** `flake.nix` and the lock name Rollway by `main`
- **THEN** the flake's type check fails, naming rollway and `main`

#### Scenario: No input of crew's

- **WHEN** `flake.nix` and its lock are read
- **THEN** neither names an input `crew`, `pendingyou`, `llm-agents`, `herdr-pendingyou`, `herdr-annotate` or `portless`

### Requirement: Each package is made from this tree, its tool's own flake at its release tag, or the flake's nixpkgs

Each package but Rex's SHALL be a derivation of the source the lock names by its hash: the runner's and the launcher's of this tree; Flume's, sluice's, herdr's, worktrunk's, timber's, boom's and Rollway's of their release tags, each through its own flake; and Ghostty's of the flake's nixpkgs. Each tool's version but Ghostty's SHALL be its tag's without the `v`, read from its tagged tree.

#### Scenario: Flume through its own flake

- **WHEN** the lock names a tag of Flume's whose tree carries its version
- **THEN** the `flume` package is Flume's flake's own package for that system, unchanged, and its version is the tag's without the `v`

#### Scenario: sluice through its own flake

- **WHEN** the lock names a tag of sluice's whose tree carries its version
- **THEN** the `sluice` package is sluice's flake's own `default` for that system, unchanged, and its version is the tag's without the `v`

#### Scenario: herdr through its own flake

- **WHEN** the lock names herdr's tag `v0.9.5`
- **THEN** the `herdr` package is herdr's flake's own `herdr` for that system, unchanged, and its version is `0.9.5`

#### Scenario: worktrunk through its own flake

- **WHEN** the lock names worktrunk's tag `v0.80.0`
- **THEN** the `worktrunk` package is worktrunk's flake's own `worktrunk` for that system, its source and dependencies unchanged, its program `wt` and its version `0.80.0`, and its build is given `v0.80.0` as its `git describe`, as worktrunk's release build gets it

#### Scenario: timber through its own flake

- **WHEN** the lock names timber's tag `v0.6.0`, whose tree carries its version
- **THEN** the `timber` package is timber's flake's own `default` for that system, unchanged, its program `timber` and its version `0.6.0`

#### Scenario: boom through its own flake

- **WHEN** the lock names a tag of boom's whose tree carries its version
- **THEN** the `boom` package is boom's flake's own `boom` for that system, unchanged, its program `boom` and its version the tag's without the `v`

#### Scenario: Rollway through its own flake

- **WHEN** the lock names a tag of Rollway's, whose flake fetches each git crate by the hash it holds
- **THEN** the `rollway` package is Rollway's flake's own `rollway` for that system, unchanged, its program `rollway`, and the set holds no hashes of Rollway's git crates of its own

#### Scenario: The runner from this tree

- **WHEN** the flake is evaluated
- **THEN** the `boomdrive` package's source holds this tree's `Cargo.toml`, `Cargo.lock` and `crates`, and no other path of the tree

### Requirement: The flake gives the text of versions.json

The flake SHALL give `lib.versionsJson`, the text of one JSON object: for each tool of `lib.versions`, an object of the tool's `version` and its `requires`, both strings, and nothing else. It SHALL name no version of the set and no runner, so it holds the same bytes under any version (`each-release-names-each-tools-version-range@d6e9b494e965`).

#### Scenario: The tree's versions

- **WHEN** the nix project's test reads `lib.versionsJson` of the flake's outputs as JSON
- **THEN** it names the eleven tools that `lib.versions` names and no other key, and gives each tool the `version` and the `requires` that `lib.versions.<system>` gives it for each of the three systems

#### Scenario: No version of the set

- **WHEN** the nix project's test reads `lib.versionsJson` as JSON
- **THEN** it names no `boomdrive`, `default` or `set` key, and each tool's object holds the keys `requires` and `version` alone, and no `minimum` or `least`
