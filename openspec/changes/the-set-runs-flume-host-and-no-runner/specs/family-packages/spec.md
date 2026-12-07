## MODIFIED Requirements

### Requirement: The flake gives the family's host tools as packages

The flake SHALL give, for each of its three systems, the seventeen packages that the scenario *Every system's packages* names, and `default`, Flume's. `boomdrive` SHALL be the runner, built from this tree for crew's flake, which no module of the set installs (a-host-has-no-runner). The flake SHALL give no git, the host's own, no tool a repository pins, and nothing of crew's, crew's companions' or portless's (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

#### Scenario: Every system's packages

- **WHEN** the flake's outputs are evaluated for each of the three systems
- **THEN** each gives `boom`, `boom-claude-plugin`, `boomdrive`, `boomdrive-claude-plugins`, `boomdrive-launcher`, `flume`, `flume-herdr-plugin`, `ghostty`, `herdr`, `herdr-plugins`, `millpond`, `rex`, `sluice`, `sluice-herdr-plugin`, `timber`, `timber-herdr-plugin`, `worktrunk` and `default`, and no other package, each a derivation, and `default` is `flume`, and the flake gives no other system

#### Scenario: No tool of the host's own

- **WHEN** the flake's packages are listed for any system
- **THEN** none is git

#### Scenario: Nothing of crew's

- **WHEN** the flake's packages are listed for any system
- **THEN** none is `crew`, `pendingyou`, `pendingyou-herdr-plugin`, `plannotator`, `plannotator-herdr-plugin`, `plannotator-tui` or `portless`

### Requirement: The set's herdr plugins are one package a profile holds

The `herdr-plugins` package SHALL hold each of the set's herdr plugins at `share/herdr/plugins/<tool>`: `flume`, the `flume-herdr-plugin` package, and `sluice`, the `sluice-herdr-plugin` package, and nothing else, so one Nix profile holds both beside the set's other packages, and herdr's own `herdr plugin link` links each from the profile. Its version SHALL be this tree's, the release's.

#### Scenario: The plugins in one package

- **WHEN** the flake's `herdr-plugins` is evaluated for each of the three systems
- **THEN** it holds `share/herdr/plugins/flume`, the system's `flume-herdr-plugin`, and `share/herdr/plugins/sluice`, the system's `sluice-herdr-plugin`, and no `bin`, and its version is the version this tree's `Cargo.toml` names

### Requirement: The set's marketplace lists every Claude Code plugin a tool of the set ships but boom's

`boomdrive-claude-plugins` SHALL be one folder, a Claude Code marketplace named `boomdrive` whose `.claude-plugin/marketplace.json` lists five plugins, each at `./plugins/<name>` and at the version of the set's tool it belongs to: `timber`, `flume`, `sluice` and `sluice-board`, both sluice's, and `worktrunk`. It SHALL list no plugin of boom's, which boom's own module loads, and none of crew's or crew's companions'. No file of the folder SHALL be a link.

#### Scenario: The marketplace's plugins

- **WHEN** the flake's packages are evaluated
- **THEN** `boomdrive-claude-plugins` gives the marketplace `boomdrive` with `timber`, `flume`, `sluice`, `sluice-board` and `worktrunk`, each at the version of the set's tool it belongs to, and no plugin named `boom`, `crew`, `pendingyou` or `plannotator`

#### Scenario: No link into the store

- **WHEN** the marketplace's build is read
- **THEN** it copies every file with links followed, and fails where any file of its output is a link

### Requirement: Each tool's Claude Code plugins are of its tool's pin

The marketplace's `flume` plugin SHALL be the `plugins/claude` of the tree the set's Flume is built from, its `sluice` and `sluice-board` the `plugins/sluice` and `plugins/sluice-board` of the tree the set's sluice is built from, and its `worktrunk` the `plugins/worktrunk` of the tree at the tag `flake.nix` names for worktrunk, each copied whole.

#### Scenario: Each tool's plugins from its tool's pin

- **WHEN** the flake's packages are evaluated
- **THEN** the `flume` plugin is copied whole from `plugins/claude` of the flake's `flume` input, `sluice` and `sluice-board` from `plugins/sluice` and `plugins/sluice-board` of its `sluice` input, and `worktrunk` from `plugins/worktrunk` of its `worktrunk` input

### Requirement: Each tool's Claude Code plugins say its tool's version

The manifest of each of the marketplace's `flume`, `sluice`, `sluice-board` and `worktrunk` plugins SHALL say the version of the set's tool it belongs to, or, for `worktrunk`, whose manifest names none, no version, so Claude Code reads the marketplace's. The flake's test and the marketplace's build SHALL each fail where one says another, naming the plugin and both versions.

#### Scenario: Each tool's plugins say its tool's version

- **WHEN** the flake is evaluated
- **THEN** each system's `flume`, `sluice` and `sluice-board` plugin manifests say the version of that system's tool, and `worktrunk`'s names none

#### Scenario: A plugin other than its tool

- **WHEN** sluice's `plugins/sluice-board` says `0.94.7` and the set's sluice is `0.94.8`
- **THEN** the flake's test fails, naming `sluice-board`, `0.94.7` and `0.94.8`, and the marketplace's build fails naming its plugin and both versions

#### Scenario: worktrunk's plugin, which names no version

- **WHEN** worktrunk's manifest names no version and the set's worktrunk is `0.80.0`
- **THEN** the marketplace lists `worktrunk` at `0.80.0` and neither the flake's test nor the build fails; and where the manifest says `0.79.0`, the flake's test fails, naming `worktrunk`, `0.79.0` and `0.80.0`

### Requirement: The flake gives each tool's version and least version

For each of its three systems, the flake SHALL give `lib.versions.<system>`. It names boom, flume, ghostty, herdr, millpond, rex, sluice, timber and worktrunk, and no other tool. Each gives `version`, the version of the set's package of that name for the system, and `least`, the least version that `nix/least-versions.nix` names for the tool.

#### Scenario: Every system's versions

- **WHEN** the flake's outputs are evaluated for each of the three systems
- **THEN** `lib.versions.<system>` names the nine tools and no other, and each tool's `version` is the `version` of `packages.<system>.<tool>`, and its `least` is the one `nix/least-versions.nix` names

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

- **WHEN** the check runs on least versions that name `crew`
- **THEN** it fails, naming `crew`

#### Scenario: What is not a version

- **WHEN** the check runs on sluice at `0.116.8` in the set, with the least version `latest`
- **THEN** it fails, naming sluice and `latest`

## ADDED Requirements

### Requirement: The flake and its lock name each tool of the set by its release tag

Each tool of the set that comes through its own flake, Flume, sluice, herdr, worktrunk, timber and boom, SHALL be named in `flake.nix` by a release tag, and the lock SHALL lock that tag. A tag in `flake.nix` that the lock does not lock SHALL fail the flake's type check, naming the tool and both tags. A tool of the set named by anything but a release tag SHALL fail it, naming the tool and what names it.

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

#### Scenario: No input of crew's

- **WHEN** `flake.nix` and its lock are read
- **THEN** neither names an input `crew`, `pendingyou`, `llm-agents`, `herdr-pendingyou`, `herdr-annotate` or `portless`

### Requirement: Each package is made from this tree, its tool's own flake at its release tag, or the flake's nixpkgs

Each package but Rex's SHALL be a derivation of the source the lock names by its hash: the runner's and the launcher's of this tree; Flume's, sluice's, herdr's, worktrunk's, timber's and boom's of their release tags, each through its own flake; and Ghostty's of the flake's nixpkgs. Each tool's version but Ghostty's SHALL be its tag's without the `v`, read from its tagged tree.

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

## REMOVED Requirements

### Requirement: The flake and its lock name one set

**Reason**: The set names neither crew nor portless (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

**Migration**: The flake and its lock name each tool of the set by its release tag: Flume, sluice, herdr, worktrunk, timber and boom.

### Requirement: Each package is made from this tree, its tool's own flake or source at its release tag, or the flake's nixpkgs

**Reason**: The set builds no tool from its source by a recipe of its own, and holds no crew (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

**Migration**: Each package is made from this tree, its tool's own flake at its release tag, or the flake's nixpkgs.

### Requirement: portless is built from its package alone and runs on the flake's Node.js

**Reason**: The set carries no portless (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

**Migration**: A host that runs crew takes portless from crew's flake, `boomdrive-crew`.

### Requirement: The packages of crew's companions are made from what each publishes

**Reason**: The set carries none of crew's companions (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

**Migration**: A host that runs crew takes Pending You, Plannotator and plannotator-tui from crew's flake, `boomdrive-crew`.

### Requirement: Pending You runs on the flake's Node.js

**Reason**: The set carries no Pending You (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

**Migration**: crew's flake, `boomdrive-crew`, packages Pending You.

### Requirement: Pending You for Herdr runs the set's Pending You

**Reason**: The set carries no Pending You and no herdr plugin of its (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

**Migration**: crew's flake, `boomdrive-crew`, packages Pending You for Herdr.

### Requirement: Annotate holds its runtime and the set's plannotator-tui

**Reason**: The set carries no plannotator-tui and no herdr plugin of its (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

**Migration**: crew's flake, `boomdrive-crew`, packages Annotate.

### Requirement: Pending You's plugin holds its hooks and its skill, and no wake mod and no MCP server

**Reason**: The set's marketplace lists no plugin of crew's companions (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

**Migration**: crew's flake, `boomdrive-crew`, gives Pending You's plugin.

### Requirement: Plannotator's plugin is its command's source's

**Reason**: The set's marketplace lists no plugin of crew's companions (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

**Migration**: crew's flake, `boomdrive-crew`, gives Plannotator's plugin.
