# Spec Delta

## ADDED Requirements

### Requirement: boom's plugin is boom's flake's, at the version of the set's boom

The set's `boom-claude-plugin` SHALL be boom's flake's own `boom-claude-plugin` for that system, unchanged, from the same tag as the set's `boom`. Its version SHALL be the set's boom's version. The flake's test SHALL fail where the two versions differ, naming both.

#### Scenario: boom's plugin from boom's pin

- **WHEN** the lock names a tag of boom's whose tree carries its version
- **THEN** each system's `boom-claude-plugin` is boom's flake's own `boom-claude-plugin` for that system, unchanged, and its version is the set's `boom`'s version

#### Scenario: A plugin other than its boom

- **WHEN** the set's `boom-claude-plugin` says `0.29.3` and the set's `boom` is `0.30.0`
- **THEN** the flake's test fails, naming `boom-claude-plugin`, `0.29.3` and `0.30.0`

## RENAMED Requirements

- FROM: `### Requirement: The set's marketplace lists every Claude Code plugin a tool of the set ships`
- TO: `### Requirement: The set's marketplace lists every Claude Code plugin a tool of the set ships but boom's`

## MODIFIED Requirements

### Requirement: The flake gives the family's host tools as packages

The flake SHALL give, for each of its three systems, the twenty-four packages that the scenario *Every system's packages* names, `default` the runner's. It SHALL give no git, the host's own, and no tool a repository pins.

#### Scenario: Every system's packages

- **WHEN** the flake's outputs are evaluated for each of the three systems
- **THEN** each gives `boom`, `boom-claude-plugin`, `boomdrive`, `boomdrive-claude-plugins`, `boomdrive-launcher`, `crew`, `flume`, `flume-herdr-plugin`, `ghostty`, `herdr`, `herdr-plugins`, `millpond`, `pendingyou`, `pendingyou-herdr-plugin`, `plannotator`, `plannotator-herdr-plugin`, `plannotator-tui`, `portless`, `rex`, `sluice`, `sluice-herdr-plugin`, `timber`, `timber-herdr-plugin`, `worktrunk` and `default`, and no other package, each a derivation, and `default` is `boomdrive`, and the flake gives no other system

#### Scenario: No tool of the host's own

- **WHEN** the flake's packages are listed for any system
- **THEN** none is git

### Requirement: The flake and its lock name one set

Each tool of the set that comes through its own flake or its own source, Flume, sluice, crew, herdr, portless, worktrunk, timber and boom, SHALL be named in `flake.nix` by a release tag, and the lock SHALL lock that tag. A tag in `flake.nix` that the lock does not lock SHALL fail the flake's type check, naming the tool and both tags. A tool of the set named by anything but a release tag SHALL fail it, naming the tool and what names it.

#### Scenario: A tag moved without the lock

- **WHEN** `flake.nix` names sluice's tag `v0.68.0` and the lock locks `v0.67.0`
- **THEN** the flake's type check fails, naming sluice, `v0.68.0` and `v0.67.0`

#### Scenario: A tool named by no release tag

- **WHEN** `flake.nix` and the lock name crew by `main`
- **THEN** the flake's type check fails, naming crew and `main`

#### Scenario: herdr named by no release tag

- **WHEN** `flake.nix` and the lock name herdr by `main`
- **THEN** the flake's type check fails, naming herdr and `main`

#### Scenario: portless named by no release tag

- **WHEN** `flake.nix` and the lock name portless by `main`
- **THEN** the flake's type check fails, naming portless and `main`

#### Scenario: worktrunk named by no release tag

- **WHEN** `flake.nix` and the lock name worktrunk by `main`
- **THEN** the flake's type check fails, naming worktrunk and `main`

#### Scenario: timber named by no release tag

- **WHEN** `flake.nix` and the lock name timber by `main`
- **THEN** the flake's type check fails, naming timber and `main`

#### Scenario: boom named by no release tag

- **WHEN** `flake.nix` and the lock name boom by `main`
- **THEN** the flake's type check fails, naming boom and `main`

### Requirement: Each package is made from this tree, its tool's own flake or source at its release tag, or the flake's nixpkgs

Each package but crew's companions' and Rex's SHALL be a derivation of the source the lock names by its hash: the runner's and the launcher's of this tree; Flume's, sluice's, crew's, herdr's, worktrunk's, timber's and boom's of their release tags, each through its own flake; portless's of its release tag, by this flake's recipe; and Ghostty's of the flake's nixpkgs. Each tool's version but Ghostty's SHALL be its tag's without the `v`, read from its tagged tree.

#### Scenario: Flume through its own flake

- **WHEN** the lock names a tag of Flume's whose tree carries its version
- **THEN** the `flume` package is Flume's flake's own package for that system, unchanged, and its version is the tag's without the `v`

#### Scenario: sluice through its own flake

- **WHEN** the lock names a tag of sluice's whose tree carries its version
- **THEN** the `sluice` package is sluice's flake's own `default` for that system, unchanged, and its version is the tag's without the `v`

#### Scenario: crew through its own flake

- **WHEN** the lock names a tag of crew's whose tree carries its version
- **THEN** the `crew` package is crew's flake's own `crew` for that system, unchanged, and its version is the tag's without the `v`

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

#### Scenario: portless from its source

- **WHEN** the lock names portless's tag `v0.17.0`
- **THEN** the `portless` package of each system is this flake's recipe's build of that tag's source, its program `portless`, and its version `0.17.0`, read from the tagged tree's `packages/portless/package.json`

#### Scenario: portless other than its tag

- **WHEN** portless's tagged tree says `0.17.1` and the lock names portless's tag `v0.17.0`
- **THEN** the flake's test fails, naming `0.17.1` and `0.17.0`

#### Scenario: The runner from this tree

- **WHEN** the flake is evaluated
- **THEN** the `boomdrive` package's source holds this tree's `Cargo.toml`, `Cargo.lock` and `crates`, and no other path of the tree

### Requirement: The set's marketplace lists every Claude Code plugin a tool of the set ships but boom's

`boomdrive-claude-plugins` SHALL be one folder, a Claude Code marketplace named `boomdrive` whose `.claude-plugin/marketplace.json` lists eight plugins, each at `./plugins/<name>` and at the version of the set's tool it belongs to: `pendingyou`, `plannotator`, `timber`, `flume`, `sluice` and `sluice-board`, both sluice's, `crew` and `worktrunk`. It SHALL list no plugin of boom's, which boom's own module loads. No file of the folder SHALL be a link.

#### Scenario: The marketplace's plugins

- **WHEN** the flake's packages are evaluated
- **THEN** `boomdrive-claude-plugins` gives the marketplace `boomdrive` with `pendingyou`, `plannotator`, `timber`, `flume`, `sluice`, `sluice-board`, `crew` and `worktrunk`, each at the version of the set's tool it belongs to, `flume` at the set's Flume's `0.31.0`, and no plugin named `boom`

#### Scenario: No link into the store

- **WHEN** the marketplace's build is read
- **THEN** it copies every file with links followed, and fails where any file of its output is a link
