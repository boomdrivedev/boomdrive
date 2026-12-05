# family-packages Specification

## Purpose
The flake's package set: the runner at this tree, and Flume, sluice and their herdr plugins at release tags, each a derivation of the source the flake's lock names by its hash, for `aarch64-darwin`, `aarch64-linux` and `x86_64-linux`. It covers what the set holds, how each package is made and versioned, the runner's git crates' hashes, how a set is proven by the runner's tests with the set's own binaries, and how a host overrides a tool (core.44, core.45; record 0020).

## Requirements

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

### Requirement: The runner's git crates are hashed at the revision the lock names

Each git package of `Cargo.lock` SHALL have one entry among the runner's package's fixed hashes, holding the revision its hash was taken at. The flake's test SHALL fail where a git package has no entry, an entry names no git package, or an entry's revision is not the one `Cargo.lock` names.

#### Scenario: weir moved without its hash

- **WHEN** `Cargo.lock` names weir's git crates at a revision other than the one their entry holds
- **THEN** the flake's test fails, naming the crate and both revisions

### Requirement: A tool's herdr plugin is the tool's, at the tool's tag

Flume's, sluice's and timber's herdr plugin packages SHALL each be its tool's `plugins/herdr` folder, taken from the source of the tool's own package, as the tool ships it, with the tool's version.

#### Scenario: Flume's plugin moves with Flume

- **WHEN** the lock names Flume's tag `v0.10.0`
- **THEN** `flume-herdr-plugin` is that tag's `plugins/herdr`, its version `0.10.0`

#### Scenario: timber's plugin moves with timber

- **WHEN** the lock names timber's tag `v0.6.0`
- **THEN** `timber-herdr-plugin` is that tag's `plugins/herdr`, taken from the source of the set's `timber`, its version `0.6.0`, and nothing in it rewritten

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

### Requirement: The runner's version is its tree's

The `boomdrive` package's version SHALL be its tree's, `Cargo.toml`'s workspace version, which a release commit alone writes (core.48).

#### Scenario: The runner at its tree's version

- **WHEN** the flake is evaluated for each system it gives
- **THEN** the `boomdrive` package's version is the one `Cargo.toml` gives under `[workspace.package]`: `0.0.0` at a commit of `main`, and the release's at a release tag

### Requirement: herdr is the release Flume's terminal profile was checked against

The `herdr` package's version SHALL be the herdr that Flume's tree pins at the tag the lock names for Flume: the release Flume's terminal profile was checked against, `herdrVersion` in Flume's `devenv.nix`. No herdr plugin of the set SHALL ask, by its manifest's `min_herdr_version`, for a herdr newer than the set's. The flake's test SHALL fail where either does not hold, naming both versions.

#### Scenario: herdr is Flume's

- **WHEN** the flake is evaluated
- **THEN** the set's herdr is the version Flume's `devenv.nix` pins at the tag the lock names for Flume, and none of Flume's, sluice's and timber's herdr plugins asks for a newer one

#### Scenario: herdr other than Flume's

- **WHEN** Flume's tree pins herdr `0.9.6` and the lock names herdr's tag `v0.9.5`
- **THEN** the flake's test fails, naming `0.9.6` and `0.9.5`

#### Scenario: A plugin newer than herdr

- **WHEN** a herdr plugin of the set asks for herdr `0.9.9` and the set's herdr is `0.9.5`
- **THEN** the flake's test fails, naming the plugin, `0.9.9` and `0.9.5`

### Requirement: Ghostty is the release Flume's window profile was checked against

The `ghostty` package SHALL be the flake's nixpkgs' Ghostty: `ghostty`, built from source, on each Linux system, and `ghostty-bin`, Ghostty's own release, on `aarch64-darwin`, where nothing builds its macOS app from source. Its version SHALL be `1.4.0`, the release Flume's window profile was checked against (Flume's C.8), and the flake's test SHALL fail on another, naming both versions.

#### Scenario: Ghostty on each system

- **WHEN** the flake's packages are evaluated
- **THEN** `ghostty` is nixpkgs' `ghostty-bin` on `aarch64-darwin` and nixpkgs' `ghostty` on `aarch64-linux` and `x86_64-linux`, each at `1.4.0`

#### Scenario: Ghostty moved with nixpkgs

- **WHEN** a system's Ghostty is `1.5.0`
- **THEN** the flake's test fails, naming that system, `1.5.0` and `1.4.0`

### Requirement: portless is built from its package alone and runs on the flake's Node.js

The `portless` package SHALL be built from its workspace's package `packages/portless` alone, with the flake's nixpkgs' pnpm 11. Its dependencies SHALL be one fetch of that package's alone, whose hash is the same on every system. Its program `portless` SHALL run that build on the flake's nixpkgs' Node.js 24. It SHALL find the flake's nixpkgs' openssl, procps, which and hostname after the host's own on its `PATH`. It SHALL bring no git, which is the host's own.

#### Scenario: One fetch for every system

- **WHEN** the flake's packages are evaluated
- **THEN** each system's `portless` takes its dependencies from a fetch of the workspace's `portless` package alone, under pnpm 11, and the fetch's hash is the same on every system

#### Scenario: The flake's Node.js

- **WHEN** the flake's packages are evaluated
- **THEN** each system's `portless` runs on the flake's nixpkgs' `nodejs_24` for that system

#### Scenario: portless runs the host's git

- **WHEN** the programs portless's `PATH` is given are listed, for any system
- **THEN** they are the flake's nixpkgs' `openssl`, `procps`, `which` and `hostname` for that system, and none is git

### Requirement: worktrunk is the release sluice's worktree driver was checked against

The `worktrunk` package's version SHALL be the worktrunk that sluice's tree pins at the tag the lock names for sluice: the release its worktree driver's tests drive, the `version` of the `worktrunk` block of sluice's `devenv.nix`. The flake's test SHALL fail where it does not hold, naming both versions, and SHALL fail where sluice's pin cannot be read, naming the file.

#### Scenario: worktrunk is sluice's

- **WHEN** the flake is evaluated
- **THEN** each system's worktrunk is the version sluice's `devenv.nix` pins at the tag the lock names for sluice

#### Scenario: worktrunk other than sluice's

- **WHEN** sluice's tree pins worktrunk `0.81.0` and the set's worktrunk is `0.80.0`
- **THEN** the flake's test fails, naming `0.81.0` and `0.80.0`

### Requirement: The packages of crew's companions are made from what each publishes

The packages of crew's companions SHALL each be a derivation of the source the lock names by its hash: Pending You's of its npm package, as its source tags no release, its version its `package.json`'s; Plannotator's and plannotator-tui's numtide/llm-agents.nix's, built from each one's source at its release tag, its version the tag's without the `v`; Pending You for Herdr's and Annotate's of the commit the lock names; and the set's marketplace of this tree, made of those packages.

#### Scenario: Pending You from its npm package

- **WHEN** the lock names Pending You's npm package `pendingyou-0.41.0.tgz`
- **THEN** the `pendingyou` package of each system holds that package's `dist`, `mod` and `package.json`, its program `pendingyou`, and its version `0.41.0`

#### Scenario: Pending You other than its package

- **WHEN** the input's address names `0.41.0` and its `package.json` says `0.41.1`
- **THEN** the flake's test fails, naming `0.41.1` and `0.41.0`

#### Scenario: Plannotator and plannotator-tui through llm-agents.nix

- **WHEN** the flake's packages are evaluated for any system
- **THEN** `plannotator` and `plannotator-tui` are numtide/llm-agents.nix's packages of those names for that system, unchanged, their sources backnotprop/plannotator at `v0.28.61` and plannotator/plannotator-tui at `v0.9.9`, and their versions `0.28.61` and `0.9.9`

#### Scenario: Plannotator other than its tag

- **WHEN** llm-agents.nix's `plannotator` is version `0.28.62` and its source's tag `v0.28.62`
- **THEN** the flake's test fails, naming `plannotator`, `0.28.62` and `0.28.61`

### Requirement: Pending You runs on the flake's Node.js

The `pendingyou` package's program SHALL run its `dist/cli.js` on the flake's nixpkgs' `nodejs_24`.

#### Scenario: Pending You's Node.js

- **WHEN** the flake's packages are evaluated
- **THEN** each system's `pendingyou` runs on the flake's nixpkgs' `nodejs_24` for that system

### Requirement: Pending You for Herdr runs the set's Pending You

`pendingyou-herdr-plugin` SHALL be recordplane/herdr-pendingyou at the commit the lock names, copied whole, its version its `herdr-plugin.toml`'s. The Pending You its `bin/run.sh` names SHALL be the set's.

#### Scenario: Pending You for Herdr names the set's Pending You

- **WHEN** the flake's packages are evaluated
- **THEN** `pendingyou-herdr-plugin`'s `bin/run.sh` names `pendingyou@0.41.0`, the set's `pendingyou`'s version

#### Scenario: Pending You for Herdr other than the set's

- **WHEN** the plugin's `bin/run.sh` names `pendingyou@0.40.0` and the set's Pending You is `0.41.0`
- **THEN** the flake's test fails, naming `0.40.0` and `0.41.0`

### Requirement: Annotate holds its runtime and the set's plannotator-tui

`plannotator-herdr-plugin` SHALL be plannotator/herdr-annotate at the commit the lock names, whose `plannotator-tui.version` SHALL be the set's plannotator-tui's. Its `bin` SHALL hold its runtime, built from that commit's `rust` source, and the set's plannotator-tui's program, each beside the version file its build step reads, so herdr's link fetches nothing.

#### Scenario: Annotate holds its runtime and the set's plannotator-tui

- **WHEN** the flake's packages are evaluated for any system
- **THEN** `plannotator-herdr-plugin`'s runtime is built from its source's `rust` folder with that folder's `Cargo.lock`, and the plannotator-tui it holds is the set's `plannotator-tui`

#### Scenario: Annotate other than the set's plannotator-tui

- **WHEN** Annotate's `plannotator-tui.version` says `0.9.8` and the set's plannotator-tui is `0.9.9`
- **THEN** the flake's test fails, naming `0.9.8` and `0.9.9`

### Requirement: Pending You's plugin holds its hooks and its skill, and no wake mod and no MCP server

The `pendingyou` plugin SHALL hold Pending You's hooks, each `"$HOME/.config/pendingyou/bin/pendingyou-hook" <sub> --app claude-code || true`, for the events and subcommands Pending You's `init` gives Claude Code, in its order, each with a 10-second timeout but SessionEnd's, which have none. It SHALL hold Pending You's skill. It SHALL hold no wake mod, which is Pending You's folder's, and no MCP server.

#### Scenario: Pending You's hooks

- **WHEN** the `pendingyou` plugin's hooks are read
- **THEN** they are SessionStart `pickup`, UserPromptSubmit `handoff`, Stop `stopcheck`, SessionEnd `presence`, PermissionRequest `permission`, PostToolUse and PostToolUseFailure `permission-done`, SessionEnd `permission-done` and Notification `notify` matching `permission_prompt`, each running the launcher by `$HOME` with `--app claude-code`

#### Scenario: Pending You's hooks against its own

- **WHEN** the set's Pending You's `dist/claude.js` gives Claude Code a hook the plugin does not hold
- **THEN** the flake's test fails, naming the hook's event and subcommand

#### Scenario: No wake mod in the plugin

- **WHEN** the `pendingyou` plugin is read
- **THEN** it holds no `register.js` and no `wake.js`, and its hooks name no module

#### Scenario: No MCP server in the plugin

- **WHEN** the `pendingyou` plugin is read
- **THEN** it holds no `.mcp.json` and its manifest names no MCP server

### Requirement: Plannotator's plugin is its command's source's

The `plannotator` plugin SHALL be the `apps/hook` folder of the source the set's `plannotator` is built from, copied whole.

#### Scenario: Plannotator's plugin from its command's source

- **WHEN** the flake's packages are evaluated
- **THEN** the `plannotator` plugin is copied from the `apps/hook` of the source the set's `plannotator` is built from

### Requirement: The set's herdr plugins are one package a profile holds

The `herdr-plugins` package SHALL hold each of the set's herdr plugins at `share/herdr/plugins/<tool>`: `flume`, the `flume-herdr-plugin` package, and `sluice`, the `sluice-herdr-plugin` package, and nothing else, so one Nix profile holds both beside the set's other packages. Setup links each from the profile with herdr's own command (the setup spec; record 0009 as amended 2026-11-09).

#### Scenario: The plugins in one package

- **WHEN** the flake's `herdr-plugins` is evaluated for each of the three systems
- **THEN** it holds `share/herdr/plugins/flume`, the system's `flume-herdr-plugin`, and `share/herdr/plugins/sluice`, the system's `sluice-herdr-plugin`, and no `bin`

### Requirement: timber's plugins say the set's timber's version

The version of `timber-herdr-plugin`'s `herdr-plugin.toml` and of the marketplace's `timber` plugin's `.claude-plugin/plugin.json` SHALL each be the set's `timber`'s. The flake's test SHALL fail where one is not, naming the plugin and both versions.

#### Scenario: timber's plugins say the set's timber

- **WHEN** the flake is evaluated
- **THEN** each system's `timber-herdr-plugin` manifest and the marketplace's `timber` plugin manifest say the version of that system's `timber`

#### Scenario: A timber plugin other than the set's timber

- **WHEN** timber's herdr plugin says `0.5.3` and the set's timber is `0.6.0`
- **THEN** the flake's test fails, naming the plugin, `0.5.3` and `0.6.0`

### Requirement: timber's Claude Code plugin is its command's source's

The marketplace's `timber` plugin SHALL be the `plugins/claude-code` folder of the source the set's `timber` is built from, copied whole.

#### Scenario: timber's Claude Code plugin from its command's source

- **WHEN** the flake's packages are evaluated
- **THEN** the `timber` plugin is copied whole from the `plugins/claude-code` of the source the set's `timber` is built from

### Requirement: The set's marketplace lists every Claude Code plugin a tool of the set ships but boom's

`boomdrive-claude-plugins` SHALL be one folder, a Claude Code marketplace named `boomdrive` whose `.claude-plugin/marketplace.json` lists eight plugins, each at `./plugins/<name>` and at the version of the set's tool it belongs to: `pendingyou`, `plannotator`, `timber`, `flume`, `sluice` and `sluice-board`, both sluice's, `crew` and `worktrunk`. It SHALL list no plugin of boom's, which boom's own module loads. No file of the folder SHALL be a link.

#### Scenario: The marketplace's plugins

- **WHEN** the flake's packages are evaluated
- **THEN** `boomdrive-claude-plugins` gives the marketplace `boomdrive` with `pendingyou`, `plannotator`, `timber`, `flume`, `sluice`, `sluice-board`, `crew` and `worktrunk`, each at the version of the set's tool it belongs to, `flume` at the set's Flume's `0.31.0`, and no plugin named `boom`

#### Scenario: No link into the store

- **WHEN** the marketplace's build is read
- **THEN** it copies every file with links followed, and fails where any file of its output is a link

### Requirement: Each tool's Claude Code plugins are of its tool's pin

The marketplace's `flume` plugin SHALL be the `plugins/claude` of the tree the set's Flume is built from, its `sluice` and `sluice-board` the `plugins/sluice` and `plugins/sluice-board` of the tree the set's sluice is built from, its `worktrunk` the `plugins/worktrunk` of the tree at the tag `flake.nix` names for worktrunk, and its `crew` the `plugin` folder of the set's crew package, which crew's flake builds, each copied whole.

#### Scenario: Each tool's plugins from its tool's pin

- **WHEN** the flake's packages are evaluated
- **THEN** the `flume` plugin is copied whole from `plugins/claude` of the flake's `flume` input, `sluice` and `sluice-board` from `plugins/sluice` and `plugins/sluice-board` of its `sluice` input, `worktrunk` from `plugins/worktrunk` of its `worktrunk` input, and `crew` from the set's `crew` package's `plugin`

### Requirement: Each tool's Claude Code plugins say its tool's version

The manifest of each of the marketplace's `flume`, `sluice`, `sluice-board`, `crew` and `worktrunk` plugins SHALL say the version of the set's tool it belongs to, or, for `worktrunk`, whose manifest names none, no version, so Claude Code reads the marketplace's. The flake's test and the marketplace's build SHALL each fail where one says another, naming the plugin and both versions.

#### Scenario: Each tool's plugins say its tool's version

- **WHEN** the flake is evaluated
- **THEN** each system's `flume`, `sluice`, `sluice-board` and `crew` plugin manifests say the version of that system's tool, and `worktrunk`'s names none

#### Scenario: A plugin other than its tool

- **WHEN** sluice's `plugins/sluice-board` says `0.94.7` and the set's sluice is `0.94.8`
- **THEN** the flake's test fails, naming `sluice-board`, `0.94.7` and `0.94.8`, and the marketplace's build fails naming its plugin and both versions

#### Scenario: worktrunk's plugin, which names no version

- **WHEN** worktrunk's manifest names no version and the set's worktrunk is `0.80.0`
- **THEN** the marketplace lists `worktrunk` at `0.80.0` and neither the flake's test nor the build fails; and where the manifest says `0.79.0`, the flake's test fails, naming `worktrunk`, `0.79.0` and `0.80.0`

### Requirement: Rex is Rex's flake's own, at the release Flume's tree locks

The `rex` package SHALL be Rex's flake's own `rex` for each system, unchanged, its version the release the URL `flake.nix` names for Rex ends in. That URL SHALL be the one Flume's `devenv.lock`, at the tag the lock names for Flume, holds for Rex as its `original`, and the lock SHALL lock it at the URL and hash that `devenv.lock` locks. The flake's test SHALL fail where one does not hold, naming both, and where Flume's `devenv.lock` locks no Rex.

#### Scenario: Rex through its own flake

- **WHEN** `flake.nix` names Rex by `https://pkgs.superlogical.com/rex/nix/preview/0.1.0-preview.14.tar.gz`
- **THEN** the `rex` package of each system is Rex's flake's own `rex` for that system, unchanged, its program `rex` and its version `0.1.0-preview.14`

#### Scenario: Rex other than its URL's release

- **WHEN** a system's Rex says `0.1.0-preview.15` and `flake.nix` names Rex by the URL of `0.1.0-preview.14`
- **THEN** the flake's test fails, naming `0.1.0-preview.15` and `0.1.0-preview.14`

#### Scenario: Rex is Flume's

- **WHEN** the flake's test reads Flume's `devenv.lock` at the tag the lock names for Flume
- **THEN** `flake.nix` names Rex by the URL it holds for Rex as its `original`, and the lock locks Rex at the URL and hash it locks

#### Scenario: Rex other than Flume's

- **WHEN** Flume's `devenv.lock` locks Rex's `0.1.0-preview.19`, and `flake.nix` and the lock name `0.1.0-preview.14`
- **THEN** the flake's test fails, each failure naming both releases' URLs

#### Scenario: Rex moved without the lock

- **WHEN** Flume's `devenv.lock` and `flake.nix` name Rex's `0.1.0-preview.19`, and the lock locks `0.1.0-preview.14`
- **THEN** the flake's test fails once, naming both releases' URLs

### Requirement: millpond is millpond's own flake's, its git crates fetched by their hashes

The set's millpond SHALL be millpond's own flake's package at the release tag `flake.nix` names, its version the tag's, but for its git crates, which SHALL be fetched by the hashes `nix/packages/millpond-git-crates.nix` holds, each at the revision millpond's `Cargo.lock` names at that tag, so the set evaluates against no store (record 0033; core.44, core.45).

#### Scenario: millpond at its tag

- **WHEN** the flake's packages are evaluated for each system
- **THEN** `millpond` is built from millpond's flake's package, says the tag's version, and each git crate it fetches is held at its `Cargo.lock`'s revision

### Requirement: The runner's tests pass with the set's own tools

The runner's tests SHALL run the set's own Flume and sluice, the flake's packages of its lock, given to the runner's tests by their paths. Those tests SHALL check each program's version against its tag, and read the answers a scratch host gives with the runner's own readers. No test of the set SHALL run a Flume or a sluice found on the host's `PATH`.

#### Scenario: Each tool's version

- **WHEN** the runner's tests run
- **THEN** the set's Flume says `flume <Flume's tag without the v>` and its sluice says `sluice <sluice's tag without the v>`

#### Scenario: Flume's status of a scratch host

- **WHEN** the set's Flume is asked `--json status` on a scratch host that holds no place
- **THEN** the runner reads the answer as Flume's status, with no place and the host part as Flume printed it

#### Scenario: The set's Flume takes the runner as a recipient

- **WHEN** the set's Flume, on a scratch host under its own flume host, is asked `--json launch` with `--drive local --recipient scratch/planner --recipient boomdrive` in a folder that holds no repository, and `--json confirm --recipient=boomdrive -- <a key no end is under>`, each as the runner asks it
- **THEN** each exits 1 with Flume's refusal, which the runner reads as Flume's reason, and neither is a usage error; and the set's Flume is no older than the least the runner names

#### Scenario: A submission sluice has no record of

- **WHEN** the set's sluice is asked, in a scratch repository, for the entry of a submission it has no record of
- **THEN** the runner reads its answer as a missing entry

#### Scenario: Not the host's tools

- **WHEN** the runner's tests of the set run in a shell whose `PATH` holds another `flume` and `sluice`
- **THEN** they run the set's, by their paths

### Requirement: The set's sluice takes each of the runner's asks

The runner's tests SHALL run each sluice command the runner makes against the set's sluice: `status`, `preview`, `previews` and `release`. They SHALL run each through the runner's own reader, with the runner's arguments, in the runner's clone of a scratch repository. Each SHALL exit other than 64. In that repository, `main` and `next` SHALL each hold a submission 1. The ask of 1 on each branch SHALL give that branch's entry (sluice record 0114).

#### Scenario: A number on two branches, from the set's sluice

- **WHEN** the scratch repository's `main` keeps its records on its remote, `next` keeps its records on the host, and each has a submission 1
- **THEN** the set's sluice refuses `status 1 --json`, and gives the entry of 1 on `main` and on `next` to the runner's asks, each naming its branch

#### Scenario: Each ask's command line is read

- **WHEN** the runner's reader asks the set's sluice for an entry, a preview, the previews and a release in that clone
- **THEN** no ask exits 64, the preview is answered, and the previews are a listing

### Requirement: boom's plugin is boom's flake's, at the version of the set's boom

The set's `boom-claude-plugin` SHALL be boom's flake's own `boom-claude-plugin` for that system, unchanged, from the same tag as the set's `boom`. Its version SHALL be the set's boom's version. The flake's test SHALL fail where the two versions differ, naming both.

#### Scenario: boom's plugin from boom's pin

- **WHEN** the lock names a tag of boom's whose tree carries its version
- **THEN** each system's `boom-claude-plugin` is boom's flake's own `boom-claude-plugin` for that system, unchanged, and its version is the set's `boom`'s version

#### Scenario: A plugin other than its boom

- **WHEN** the set's `boom-claude-plugin` says `0.29.3` and the set's `boom` is `0.30.0`
- **THEN** the flake's test fails, naming `boom-claude-plugin`, `0.29.3` and `0.30.0`

### Requirement: The set's Flume runs in a flume home of the tests' own

Each runner's test that asks the set's Flume SHALL run it in a flume home of its own on the scratch host, its state, configuration and socket folders in the test's scratch folder, under a `flume host` of the set's that the test starts and ends. No such test SHALL reach the host's own flume host or flume's folders of the host.

#### Scenario: A flume host of the test's own

- **WHEN** a runner's test asks the set's Flume for its status, a launch, a confirm or a relay
- **THEN** the set's flume host that the test started answers on a socket in the test's scratch folder, and no process of it outlives the test

### Requirement: A place the runner launches through the set's Flume is in the store of the drive it names

On a scratch host whose attachment names a drive, a place the runner launches through the set's Flume, naming the drive that the runner gives from its repository's configured drive and the attachments, SHALL be in that drive's store alone. The runner's own readers SHALL read its status back through the set's flume host, naming that drive and the place's id in that store (`a-places-drive-is-the-one-its-launch-names`; `a-launch-goes-to-the-cloud-drive-its-repositorys-drive-names`).

#### Scenario: A place in the attached drive's store

- **WHEN** the scratch host's `acct-1/host.toml` names the drive `drv-a` at a cloud origin where nothing answers, the runner's configured drive of a scratch repository says `cloud_id = "drv-a"`, and the runner launches a place of a kind that does not land in its clone of that repository through the set's Flume
- **THEN** its `flume launch` names `--drive drv-a`, the set's `flume store --json` holds the place in the store `flume_drv-a` and in no other, and the runner's status ask of the set's flume host gives the place with `drive` `drv-a` and the `store_id` that store gives it

#### Scenario: A place in the host's own store

- **WHEN** the scratch host has no attachment, and the runner launches a place there in the same way
- **THEN** its `flume launch` names `--drive local`, the set's `flume store --json` holds the place in the store `flume_local` alone, and the runner's status ask gives the place with `drive` `local`

### Requirement: The runner's link to the set's flume host holds

The runner's status ask and its subscription SHALL each take the set's flume host's answer to their hello, and read its document as Flume's status, naming the folder of the runner's clone.

#### Scenario: A status ask and a subscription of the set's flume host

- **WHEN** the runner asks the set's flume host for its status once, and subscribes, each naming the folder of its clone of a scratch repository
- **THEN** each takes the hello's answer, and each reads a document whose `repositories` names that folder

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
