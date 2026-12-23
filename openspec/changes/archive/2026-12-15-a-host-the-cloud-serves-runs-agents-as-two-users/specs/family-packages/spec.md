# Spec Delta

## MODIFIED Requirements

### Requirement: The flake gives the family's host tools as packages

The flake SHALL give, for each of its three systems, the twenty packages that the scenario *Every system's packages* names, and `default`, Flume's. `boomdrive` SHALL be the runner, built from this tree for crew's flake, which no module of the set installs (a-host-has-no-runner). The flake SHALL give no git, the host's own, no tool a repository pins, and nothing of crew's, crew's companions' or portless's (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

#### Scenario: Every system's packages

- **WHEN** the flake's outputs are evaluated for each of the three systems
- **THEN** each gives `boom`, `boom-claude-plugin`, `boomdrive`, `boomdrive-claude-plugins`, `boomdrive-launcher`, `flume`, `flume-herdr-plugin`, `ghostty`, `headwater`, `headwater-boomdrive-plugin`, `herdr`, `herdr-plugins`, `millpond`, `rex`, `secretspec`, `sluice`, `sluice-herdr-plugin`, `timber`, `timber-herdr-plugin`, `worktrunk` and `default`, and no other package, each a derivation, and `default` is `flume`, and the flake gives no other system

#### Scenario: No tool of the host's own

- **WHEN** the flake's packages are listed for any system
- **THEN** none is git

#### Scenario: Nothing of crew's

- **WHEN** the flake's packages are listed for any system
- **THEN** none is `crew`, `pendingyou`, `pendingyou-herdr-plugin`, `plannotator`, `plannotator-herdr-plugin`, `plannotator-tui` or `portless`

### Requirement: Each package is made from this tree, its tool's own flake at its release tag, or the flake's nixpkgs

Each package but Rex's SHALL be a derivation of the source the lock names by its hash: the runner's and the launcher's of this tree; Flume's, sluice's, herdr's, worktrunk's, timber's and boom's of their release tags, each through its own flake; and Ghostty's and SecretSpec's of the flake's nixpkgs. Each tool's version but Ghostty's and SecretSpec's SHALL be its tag's without the `v`, read from its tagged tree.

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

#### Scenario: The runner from this tree

- **WHEN** the flake is evaluated
- **THEN** the `boomdrive` package's source holds this tree's `Cargo.toml`, `Cargo.lock` and `crates`, and no other path of the tree

#### Scenario: SecretSpec from the flake's nixpkgs

- **WHEN** the flake is evaluated for each of its three systems
- **THEN** the `secretspec` package is the flake's nixpkgs' `secretspec` for that system, unchanged, its program `secretspec`

### Requirement: The flake gives each tool's version and range

For each of its three systems, the flake SHALL give `lib.versions.<system>`. It names boom, flume, ghostty, headwater, herdr, millpond, rex, secretspec, sluice, timber and worktrunk, and no other tool. Each gives `requires`, the range that `nix/tool-requirements.nix` names, and `version`: the tag without the `v` that `lib.pinnedTag` reads for the tool's input in the set's lock, or, where it reads none, the version of the set's package of that name.

#### Scenario: Every system's versions

- **WHEN** the flake's outputs are evaluated for each of the three systems
- **THEN** `lib.versions.<system>` names the eleven tools and no other, each tool's `requires` is the one `nix/tool-requirements.nix` names, and its `version` is the tag the lock pins its input at, without the `v`, for boom, flume, headwater, herdr, millpond, sluice, timber and worktrunk, and the `version` of `packages.<system>.<tool>` for ghostty, rex and secretspec

#### Scenario: The runner and the plugins are not tools of the versions

- **WHEN** `lib.versions.<system>` is read for any system
- **THEN** it names no `boomdrive`, `default`, plugin, launcher or marketplace
