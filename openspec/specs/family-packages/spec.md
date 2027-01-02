# family-packages Specification

## Purpose
The flake's package set: the runner at this tree, and Flume, sluice and their herdr plugins at release tags, each a derivation of the source the flake's lock names by its hash, or, for sluice's and timber's command lines, the file of the tool's release that the lock names by its hash, for `aarch64-darwin`, `aarch64-linux` and `x86_64-linux`. It covers what the set holds, how each package is made and versioned, the runner's git crates' hashes, how a set is proven by the runner's tests with the set's own binaries, and how a host overrides a tool (core.44, core.45; record 0020).

## Requirements

### Requirement: The flake gives the family's host tools as packages

The flake SHALL give, for each of its three systems, the twenty-two packages that the scenario *Every system's packages* names, and `default`, Flume's. `boomdrive` SHALL be the runner, built from this tree for crew's flake, which no module of the set installs (a-host-has-no-runner). The flake SHALL give no git, the host's own, no tool a repository pins, and nothing of crew's, crew's companions' or portless's (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

#### Scenario: Every system's packages

- **WHEN** the flake's outputs are evaluated for each of the three systems
- **THEN** each gives `boom`, `boom-claude-plugin`, `boomdrive`, `boomdrive-claude-plugins`, `boomdrive-launcher`, `flume`, `flume-herdr-plugin`, `ghostty`, `headwater`, `headwater-boomdrive-plugin`, `herdr`, `herdr-plugins`, `millpond`, `rex`, `rollway`, `rollway-boomdrive-plugin`, `secretspec`, `sluice`, `sluice-herdr-plugin`, `timber`, `timber-herdr-plugin`, `worktrunk` and `default`, and no other package, each a derivation, and `default` is `flume`, and the flake gives no other system

#### Scenario: No tool of the host's own

- **WHEN** the flake's packages are listed for any system
- **THEN** none is git

#### Scenario: Nothing of crew's

- **WHEN** the flake's packages are listed for any system
- **THEN** none is `crew`, `pendingyou`, `pendingyou-herdr-plugin`, `plannotator`, `plannotator-herdr-plugin`, `plannotator-tui` or `portless`

### Requirement: The runner's git crates are hashed at the revision the lock names

Each git package of `Cargo.lock` SHALL have one entry among the runner's package's fixed hashes, holding the revision its hash was taken at. The flake's test SHALL fail where a git package has no entry, an entry names no git package, or an entry's revision is not the one `Cargo.lock` names.

#### Scenario: weir moved without its hash

- **WHEN** `Cargo.lock` names weir's git crates at a revision other than the one their entry holds
- **THEN** the flake's test fails, naming the crate and both revisions

### Requirement: A tool's herdr plugin is the tool's, at the tool's tag

Flume's, sluice's and timber's herdr plugin packages SHALL each be its tool's `plugins/herdr` folder, taken from the tool's input at the tag the lock pins, as the tool ships it, with the tool's version.

#### Scenario: Flume's plugin moves with Flume

- **WHEN** the lock names Flume's tag `v0.10.0`
- **THEN** `flume-herdr-plugin` is that tag's `plugins/herdr`, its version `0.10.0`

#### Scenario: timber's plugin moves with timber

- **WHEN** the lock names timber's tag `v0.6.0`
- **THEN** `timber-herdr-plugin` is that tag's `plugins/herdr`, taken from the flake's `timber` input, its version `0.6.0`, and nothing in it rewritten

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

### Requirement: worktrunk is the release sluice's worktree driver was checked against

The `worktrunk` package's version SHALL be the worktrunk that sluice's tree pins at the tag the lock names for sluice: the release its worktree driver's tests drive, the `version` of the `worktrunk` block of sluice's `devenv.nix`. The flake's test SHALL fail where it does not hold, naming both versions, and SHALL fail where sluice's pin cannot be read, naming the file.

#### Scenario: worktrunk is sluice's

- **WHEN** the flake is evaluated
- **THEN** each system's worktrunk is the version sluice's `devenv.nix` pins at the tag the lock names for sluice

#### Scenario: worktrunk other than sluice's

- **WHEN** sluice's tree pins worktrunk `0.81.0` and the set's worktrunk is `0.80.0`
- **THEN** the flake's test fails, naming `0.81.0` and `0.80.0`

### Requirement: The set's herdr plugins are one package a profile holds

The `herdr-plugins` package SHALL hold each of the set's herdr plugins at `share/herdr/plugins/<tool>`: `flume`, the `flume-herdr-plugin` package, and `sluice`, the `sluice-herdr-plugin` package, and nothing else, so one Nix profile holds both beside the set's other packages, and herdr's own `herdr plugin link` links each from the profile. It SHALL name no version, since no file of this tree carries one.

#### Scenario: The plugins in one package

- **WHEN** the flake's `herdr-plugins` is evaluated for each of the three systems
- **THEN** it holds `share/herdr/plugins/flume`, the system's `flume-herdr-plugin`, and `share/herdr/plugins/sluice`, the system's `sluice-herdr-plugin`, and no `bin`, and it gives no `version`

### Requirement: timber's plugins name no version but the set's timber's

`timber-herdr-plugin`'s `herdr-plugin.toml` and the marketplace's `timber` plugin's `.claude-plugin/plugin.json` SHALL each name no version, the first by the word `unversioned`, since herdr requires one, or the set's `timber`'s. The flake's test SHALL fail where one names another, naming the plugin and both versions, and the marketplace's build SHALL fail where its own does.

#### Scenario: timber's plugins name no version

- **WHEN** the flake is evaluated, and timber's herdr manifest says `unversioned` and its Claude Code manifest names no version
- **THEN** the flake's test passes, and `timber-herdr-plugin` and the marketplace's `timber` are each at the version of that system's `timber`

#### Scenario: A timber plugin other than the set's timber

- **WHEN** timber's herdr plugin says `0.5.3` and the set's timber is `0.6.0`
- **THEN** the flake's test fails, naming the plugin, `0.5.3` and `0.6.0`

### Requirement: timber's Claude Code plugin is of timber's pin

The marketplace's `timber` plugin SHALL be the `plugins/claude-code` folder of the flake's `timber` input, timber's source at the version of the set's `timber`, copied whole.

#### Scenario: timber's Claude Code plugin from timber's input

- **WHEN** the flake's packages are evaluated
- **THEN** the `timber` plugin is copied whole from `plugins/claude-code` of the flake's `timber` input

### Requirement: The set's marketplace lists every Claude Code plugin a tool of the set ships but boom's

`boomdrive-claude-plugins` SHALL be one folder, a Claude Code marketplace named `boomdrive` whose `.claude-plugin/marketplace.json` lists five plugins, each at `./plugins/<name>` and at the version of the set's tool it belongs to: `timber`, `flume`, `sluice` and `sluice-board`, both sluice's, and `worktrunk`. It SHALL list no plugin of boom's, which boom's own module loads, and none of crew's or crew's companions'. No file of the folder SHALL be a link.

#### Scenario: The marketplace's plugins

- **WHEN** the flake's packages are evaluated
- **THEN** `boomdrive-claude-plugins` gives the marketplace `boomdrive` with `timber`, `flume`, `sluice`, `sluice-board` and `worktrunk`, each at the version of the set's tool it belongs to, and no plugin named `boom`, `crew`, `pendingyou` or `plannotator`

#### Scenario: No link into the store

- **WHEN** the marketplace's build is read
- **THEN** it copies every file with links followed, and fails where any file of its output is a link

### Requirement: Each tool's Claude Code plugins are of its tool's pin

The marketplace's `flume` plugin SHALL be the `plugins/claude` of the tree the set's Flume is built from, its `sluice` and `sluice-board` the `plugins/sluice` and `plugins/sluice-board` of the flake's `sluice` input, sluice's source at the version of the set's sluice, and its `worktrunk` the `plugins/worktrunk` of the tree at the tag `flake.nix` names for worktrunk, each copied whole.

#### Scenario: Each tool's plugins from its tool's pin

- **WHEN** the flake's packages are evaluated
- **THEN** the `flume` plugin is copied whole from `plugins/claude` of the flake's `flume` input, `sluice` and `sluice-board` from `plugins/sluice` and `plugins/sluice-board` of its `sluice` input, and `worktrunk` from `plugins/worktrunk` of its `worktrunk` input

### Requirement: Each tool's Claude Code plugins say its tool's version

The manifest of each of the marketplace's `flume`, `sluice`, `sluice-board` and `worktrunk` plugins SHALL say the version of the set's tool it belongs to, or, as each of the four manifests does, no version, so Claude Code reads the marketplace's. The flake's test and the marketplace's build SHALL each fail where one says another, naming the plugin and both versions.

#### Scenario: Each tool's plugins say its tool's version

- **WHEN** the flake is evaluated
- **THEN** each system's `flume`, `sluice`, `sluice-board` and `worktrunk` plugin manifests name no version, and the marketplace lists each at the version of that system's tool

#### Scenario: A plugin other than its tool

- **WHEN** sluice's `plugins/sluice-board` says `0.94.7` and the set's sluice is `0.94.8`
- **THEN** the flake's test fails, naming `sluice-board`, `0.94.7` and `0.94.8`, and the marketplace's build fails naming its plugin and both versions

#### Scenario: worktrunk's plugin, which names no version

- **WHEN** worktrunk's manifest names no version and the set's worktrunk is `0.80.0`
- **THEN** the marketplace lists `worktrunk` at `0.80.0` and neither the flake's test nor the build fails; and where the manifest says `0.79.0`, the flake's test fails, naming `worktrunk`, `0.79.0` and `0.80.0`

#### Scenario: Flume's plugin, which names no version

- **WHEN** Flume's manifest names no version and the set's Flume is `0.62.1`
- **THEN** the marketplace lists `flume` at `0.62.1` and neither the flake's test nor the build fails; and where the manifest says `0.57.0`, the flake's test fails, naming `flume`, `0.57.0` and `0.62.1`

### Requirement: Rex is Rex's flake's own, at the release Flume's tree locks

The `rex` package SHALL be Rex's flake's own `rex` for each system, unchanged, its version the release the URL `flake.nix` names for Rex ends in. That URL SHALL be the one Flume's `devenv.lock`, at the tag the lock names for Flume, holds for Rex as its `original`, and the lock SHALL lock it at the URL and hash that `devenv.lock` locks. The flake's test SHALL fail where one does not hold, naming both, and where Flume's `devenv.lock` locks no Rex.

#### Scenario: Rex through its own flake

- **WHEN** `flake.nix` names Rex by `https://pkgs.superlogical.com/rex/nix/stable/1.0.1.tar.gz`
- **THEN** the `rex` package of each system is Rex's flake's own `rex` for that system, unchanged, its program `rex` and its version `1.0.1`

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

The set's millpond SHALL be millpond's own flake's package at the release tag `flake.nix` names, which names no version, the set's version of millpond being the one `lib.versions` gives, but for its git crates, which SHALL be fetched by the hashes `nix/packages/millpond-git-crates.nix` holds, each at the revision millpond's `Cargo.lock` names at that tag, so the set evaluates against no store (record 0033; core.44, core.45).

#### Scenario: millpond at its tag

- **WHEN** the flake's packages are evaluated for each system
- **THEN** `millpond` is built from millpond's flake's package, names no version, its program `millpond`, and each git crate it fetches is held at its `Cargo.lock`'s revision

### Requirement: The runner's tests pass with the set's own tools

The runner's tests SHALL run the set's own Flume and sluice, the flake's packages of its lock, given to the runner's tests by their paths. Those tests SHALL check the version beside each program against its tag, and read the answers a scratch host gives with the runner's own readers. No test of the set SHALL run a Flume or a sluice found on the host's `PATH`.

#### Scenario: Each tool's version

- **WHEN** the runner's tests run
- **THEN** the set's Flume's `flume.version` beside its binary says Flume's tag without the `v`, its `--version` names the revision of Flume's tag, its flume host names that version in its answer to the runner's hello, and the set's sluice's `sluice.version` beside its binary says sluice's tag without the `v` and its `--version` names a revision, the one its release's file was built from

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

### Requirement: boom's plugin is boom's flake's, at the revision of the set's boom

The set's `boom-claude-plugin` SHALL be boom's flake's own `boom-claude-plugin` for that system, unchanged, from the same tag as the set's `boom`. boom's plugin names no version, so its revision SHALL be the set's boom's revision (a-boom-version-is-a-tag-on-the-commit-main-landed-and-its-flake-gives-boom-and-its-plugin-at-one-revision). The flake's test SHALL fail where the two revisions differ, naming both.

#### Scenario: boom's plugin from boom's pin

- **WHEN** the lock names a tag of boom's, whose packages give their revision and whose plugin names no version
- **THEN** each system's `boom-claude-plugin` is boom's flake's own `boom-claude-plugin` for that system, unchanged, and its revision is the set's `boom`'s revision

#### Scenario: A plugin other than its boom

- **WHEN** the set's `boom-claude-plugin` is of `abbdb26` and the set's `boom` of `c3f2f76`
- **THEN** the flake's test fails, naming `boom-claude-plugin`, `abbdb26` and `c3f2f76`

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

### Requirement: Each tool of the set reads the host.toml that the set's Flume writes

The runner's tests SHALL hold that this tree's runner and the set's own sluice, timber, headwater, Rollway, boom and millpond each find the drive in the `host.toml` that the set's Flume writes. The source of the set's Flume SHALL write the file, by its attach against a stand-in for the cloud and its write of a registered repository, never the test. The test of a tool that does not find the drive SHALL fail, naming the tool, with its words. The tests SHALL reach nothing outside the scratch host.

#### Scenario: A drive that keeps stores, with a registered repository

- **WHEN** the set's Flume attaches a scratch host to a stand-in for the cloud, whose answer names one drive, with the stores the cloud keeps for it where that Flume's version of the call gives them, and registers one repository to that drive
- **THEN** the runner's `forge-token` serves that repository, sluice's daemon serves the drive's store, timber, millpond and boom each say that the drive's store syncs, and a write by headwater and by Rollway to that drive's store waits for the cloud, where the same write to a drive no file names ends

#### Scenario: A tool that refuses the file

- **WHEN** a tool of the set is built on a reader that refuses a key the set's Flume writes in the file
- **THEN** that tool's test fails, naming the tool, with its words and the file

### Requirement: Each reader of the set reads what the set's tools print

The task `boomdrive-answers:test` SHALL give the answers of a tool at the set's pin, refusals among them, to the own reader of each tool it holds a pair for, built from that tool's source at the set's pin, never a copy. It SHALL fail for each answer that the reader does not read, naming the tool, the reader, the file and the field, or that no field is named, and for each command with no answer. It SHALL hold Flume's reader of Boom's `query`, `sends` and `wait`.

#### Scenario: A made-up field that a strict reader refuses

- **WHEN** an answer holds one field more than its reader knows, and the reader refuses a field that it does not know
- **THEN** the check names the tool and its version, the reader and its version, the file and the field, also where the reader's words name no field

#### Scenario: A field that the tool no longer prints

- **WHEN** an answer lacks a field that its reader needs
- **THEN** the check names the field that the reader's words name, or says that they name none

#### Scenario: The set's Flume over the set's Boom

- **WHEN** a move of Flume's or Boom's pin runs the task
- **THEN** the set's Flume's own reader reads each answer that the set's Boom prints, and gives back Boom's reason of each refusal

### Requirement: The runner's link to the set's flume host holds

The runner's status ask and its subscription SHALL each take the set's flume host's answer to their hello, and read its document as Flume's status, naming the folder of the runner's clone.

#### Scenario: A status ask and a subscription of the set's flume host

- **WHEN** the runner asks the set's flume host for its status once, and subscribes, each naming the folder of its clone of a scratch repository
- **THEN** each takes the hello's answer, and each reads a document whose `repositories` names that folder

### Requirement: The flake gives each tool's version and range

For each of its three systems, the flake SHALL give `lib.versions.<system>`. It names boom, flume, ghostty, headwater, herdr, millpond, rex, rollway, secretspec, sluice, timber and worktrunk, and no other tool. Each gives `requires`, the range that `nix/tool-requirements.nix` names, and `version`: the tag without the `v` that `lib.pinnedTag` reads for the tool's input in the set's lock, or, where it reads none, the version of the set's package of that name.

#### Scenario: Every system's versions

- **WHEN** the flake's outputs are evaluated for each of the three systems
- **THEN** `lib.versions.<system>` names the twelve tools and no other, each tool's `requires` is the one `nix/tool-requirements.nix` names, and its `version` is the tag the lock pins its input at, without the `v`, for boom, flume, headwater, herdr, millpond, rollway, sluice, timber and worktrunk, and the `version` of `packages.<system>.<tool>` for ghostty, rex and secretspec

#### Scenario: The runner and the plugins are not tools of the versions

- **WHEN** `lib.versions.<system>` is read for any system
- **THEN** it names no `boomdrive`, `default`, plugin, launcher or marketplace

### Requirement: A tool whose input holds another file than the lock's has no version

A flake that pins the set can point a tool's input, `<tool>` or `<tool>-<system>`, at another file than the set's own lock names. Where the input's hash is not the lock's, or it gives none, `lib.versions.<system>` SHALL give the tool the version `null`, and the evaluation SHALL warn, naming the input and the tool. Each other tool SHALL keep its version (`a-figure-a-tool-cannot-measure-is-absent-with-its-reason`).

#### Scenario: sluice's file at another tag

- **WHEN** a flake points the set's `sluice-aarch64-darwin` at a file whose hash the set's lock does not hold
- **THEN** `lib.versions.aarch64-darwin` gives sluice the version `null` and each other tool the lock's, and the warning names `sluice-aarch64-darwin` and sluice

#### Scenario: timber's source at another tag

- **WHEN** a flake points the set's `timber` at a tree whose hash the set's lock does not hold, and no file of timber's
- **THEN** `lib.versions.<system>` gives timber the version `null`, and the warning names `timber`

#### Scenario: Another system's file

- **WHEN** a flake points the set's `sluice-x86_64-linux` alone at another file
- **THEN** `lib.versions.aarch64-darwin` gives sluice the lock's version, with no warning

### Requirement: A package of a moved input names no version

Where `lib.versions` gives a tool no version because an input of it moved, the set SHALL write no number for it. `flume` and `boom` SHALL be their flakes' own packages without `withVersion`, `sluice` and `timber` SHALL hold no `bin/<tool>.version`, and worktrunk's build SHALL be given no tag. A plugin that takes its version from such a tool SHALL name none.

#### Scenario: sluice's package with its file moved

- **WHEN** the set's `sluice-aarch64-darwin` holds another file than the lock's
- **THEN** `sluice` and `sluice-herdr-plugin` name no version, `sluice` holds no `bin/sluice.version`, and the marketplace lists `sluice` and `sluice-board` with no `version`

#### Scenario: Flume's package with its input moved

- **WHEN** the set's `flume` input holds another tree than the lock's
- **THEN** `flume` is Flume's flake's own package, unchanged, with no `bin/flume.version`

### Requirement: The version of a moved tool comes from its packslip in a later change

This set reads no version of a tool from the tool's own release. The unit `versions-from-bolts-and-main` SHALL give each tool one input, the packslip of the tool's GitHub release, which names its version, its revision and each system's archive with its digest (`a-github-release-carries-a-packslip-that-the-publish-signed@947e314dcde0`). Until then a moved tool SHALL have no version.

#### Scenario: A moved tool before its packslip is an input

- **WHEN** a flake points a tool's input at another tag, and the set takes no packslip of the tool
- **THEN** the set names no version of the tool, and never the lock's

### Requirement: Each tool's version is the same on every system

The flake's test SHALL fail where a tool of `lib.versions` gives one version on one system and another version on another system, naming the tool, both systems and both versions. The notes of a release take one system's versions, so this holds those versions for every system.

#### Scenario: The tree's versions on every system

- **WHEN** `nix:test` runs on the tree
- **THEN** no case of the versions across systems fails

#### Scenario: A version that differs between systems

- **WHEN** the check runs on ghostty at `1.4.0` on `aarch64-darwin` and at `1.3.1` on `x86_64-linux`
- **THEN** it fails, naming ghostty, both systems, `1.4.0` and `1.3.1`

### Requirement: The flake and its lock name each tool of the set by its version tag

Each tool of the set that comes through its own flake, Flume, sluice, herdr, worktrunk, timber, boom, headwater and Rollway, SHALL be named in `flake.nix` by a version tag, a beta's with its prerelease among them, and the lock SHALL lock that tag. A tag in `flake.nix` that the lock does not lock SHALL fail the flake's type check, naming the tool and both tags. A tool of the set named by anything but such a tag SHALL fail it, naming the tool and what names it.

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

#### Scenario: Rollway named by a beta's tag

- **WHEN** `flake.nix` and the lock name Rollway by `v0.3.1-pre.4`
- **THEN** the flake's type check passes for rollway

#### Scenario: No input of crew's

- **WHEN** `flake.nix` and its lock are read
- **THEN** neither names an input `crew`, `pendingyou`, `llm-agents`, `herdr-pendingyou`, `herdr-annotate` or `portless`

### Requirement: The lock holds each address that the flake names

The lock SHALL hold, for each input that `flake.nix` names by an address, that same address. One that the lock does not hold SHALL fail the flake's type check, naming the input and both addresses.

#### Scenario: A file's address moved without the lock

- **WHEN** `flake.nix` names an address for `sluice-aarch64-darwin` that the lock does not hold for it
- **THEN** the flake's type check fails, naming `sluice-aarch64-darwin` and both addresses

### Requirement: sluice and timber are the files of their releases

The `sluice` and `timber` packages SHALL each hold the programs of the archive that the tool's release on GitHub carries for the package's system, the flake's input `<tool>-<system>`, which is no flake and which the lock names by its hash, and SHALL compile nothing (`the-flakes-set-is-each-tool-at-a-release-tag`). The programs SHALL keep the archive's bytes, so the signature of a Mac's program stands. Beside them `bin/<tool>.version` SHALL say the version, where the set names one.

#### Scenario: sluice is its release's file

- **WHEN** the lock names sluice's tag `v0.146.3`
- **THEN** each system's `sluice` is made of `sluice-<system>.tar.gz` of sluice's GitHub release `v0.146.3` alone, its program `sluice`, its version `0.146.3`, with `wt-submit` and a `bin/sluice.version` saying `0.146.3` beside it

#### Scenario: timber is its release's file

- **WHEN** the lock names timber's tag `v0.24.4`
- **THEN** each system's `timber` is made of `timber-<system>.tar.gz` of timber's GitHub release `v0.24.4` alone, its program `timber`, its version `0.24.4`, with a `bin/timber.version` saying `0.24.4` beside it

### Requirement: Nix takes a release's file only at the lock's hash

The address of each input `<tool>-<system>` SHALL be that of the tool's GitHub release and hold the tool's version. Nix SHALL take no archive whose bytes give another hash than the one the lock holds for it (`the-flakes-set-is-each-tool-at-a-release-tag`).

#### Scenario: An archive of other bytes

- **WHEN** the address of `timber-aarch64-darwin` gives an archive whose hash is not the one that the lock holds
- **THEN** Nix refuses it, and makes no `timber`

### Requirement: A tool's file and its source are of one version

The `sluice` and `timber` packages SHALL each take their version from the address the lock holds for the tool's file, where no input of the tool moved. For each system that version SHALL be the tag's, without the `v`, that the lock pins the tool's source at, from which its module and plugins come. The flake's test SHALL read both from the lock alone, and SHALL fail where a file and the source name two versions, naming the tool and both.

#### Scenario: A file of another version than the tool's source

- **WHEN** sluice's file is of `0.141.2` and the lock pins sluice's source at `v0.146.3`
- **THEN** the flake's test fails, naming sluice, `0.141.2` and `0.146.3`

#### Scenario: A tool's files of two versions

- **WHEN** sluice's file for `aarch64-linux` is of `0.141.2`, and its other two files and its source are of `0.146.3`
- **THEN** the flake's test fails, naming `sluice-aarch64-linux`, `0.141.2` and `0.146.3`

### Requirement: Each package is made from this tree, its tool's own flake at its release tag, or the flake's nixpkgs

Each package but Rex's, sluice's and timber's SHALL be a derivation of the source the lock names by its hash: the runner's and the launcher's of this tree; Ghostty's and SecretSpec's of the flake's nixpkgs; and each other tool's of its release tag, through its own flake. Each tool's version but Ghostty's, SecretSpec's, Rollway's, headwater's and millpond's SHALL be its tag's without the `v`, from its tagged tree or, for Flume and boom, by `withVersion`.

#### Scenario: Flume through its own flake

- **WHEN** the lock names a tag of Flume's, whose flake's package names no version and gives `withVersion`
- **THEN** the `flume` package is Flume's flake's own package for that system given the tag's version without the `v` by its `withVersion`, its version that one, with `bin/flume.version` beside its binary saying it (`a-tool-reads-its-version-from-the-package-that-installed-it@d44b4debc5ef`)

#### Scenario: herdr through its own flake

- **WHEN** the lock names herdr's tag `v0.9.5`
- **THEN** the `herdr` package is herdr's flake's own `herdr` for that system, unchanged, and its version is `0.9.5`

#### Scenario: worktrunk through its own flake

- **WHEN** the lock names worktrunk's tag `v0.80.0`
- **THEN** the `worktrunk` package is worktrunk's flake's own `worktrunk` for that system, its source and dependencies unchanged, its program `wt` and its version `0.80.0`, and its build is given `v0.80.0` as its `git describe`, as worktrunk's release build gets it

#### Scenario: boom through its own flake

- **WHEN** the lock names a tag of boom's, whose flake's package names no version and gives `withVersion`
- **THEN** the `boom` package is boom's flake's own `boom` for that system given the tag's version without the `v` by its `withVersion`, its program `boom` and its version that one, with `bin/boom.version` beside its binary saying it (`a-tool-reads-its-version-from-the-package-that-installed-it`)

#### Scenario: Rollway through its own flake

- **WHEN** the lock names a tag of Rollway's, whose flake fetches each git crate by the hash it holds
- **THEN** the `rollway` package is Rollway's flake's own `rollway` for that system, unchanged, its program `rollway`, and the set holds no hashes of Rollway's git crates of its own; it names no version, and the set's version of Rollway is the one `lib.versions` gives

#### Scenario: The runner from this tree

- **WHEN** the flake is evaluated
- **THEN** the `boomdrive` package's source holds this tree's `Cargo.toml`, `Cargo.lock` and `crates`, and no other path of the tree

#### Scenario: SecretSpec from the flake's nixpkgs

- **WHEN** the flake is evaluated for each of its three systems
- **THEN** the `secretspec` package is the flake's nixpkgs' `secretspec` for that system, unchanged, its program `secretspec`

### Requirement: headwater is headwater's own flake's, its git crates fetched by their hashes

The set's headwater SHALL be headwater's own flake's package at the release tag `flake.nix` names, which names no version, the set's version of headwater being the one `lib.versions` gives, but for its git crates, which SHALL be fetched by the hashes `nix/packages/headwater-git-crates.nix` holds, each at the revision headwater's `Cargo.lock` names at that tag, so the set evaluates against no store (the-flakes-set-is-each-tool-at-a-release-tag).

#### Scenario: headwater at its tag

- **WHEN** the flake's packages are evaluated for each system
- **THEN** `headwater` is built from headwater's flake's package, names no version, its program `headwater`, and each git crate it fetches is held at its `Cargo.lock`'s revision

#### Scenario: A git crate held at another revision

- **WHEN** the test reads a hashes file whose `weir-capture` revision is not the one headwater's `Cargo.lock` names at the tag
- **THEN** it fails, naming `weir-capture`

### Requirement: headwater's Boomdrive plugin is headwater's, at headwater's tag

The set's `headwater-boomdrive-plugin` SHALL be headwater's Boomdrive plugin at the tag `flake.nix` names: headwater's flake's own package of the plugin where that tag's flake gives one, unchanged, and otherwise `plugins/boomdrive` of headwater's tree at the tag, copied whole, nothing in it rewritten. Its version SHALL be the set's headwater's, that tag without its `v`, since headwater's package names none (plugins-come-from-the-tools-flake; a-boomdrive-plugin-is-one-flake-across-the-tools).

#### Scenario: The plugin at headwater's tag

- **WHEN** the flake's packages are evaluated for each system
- **THEN** `headwater-boomdrive-plugin` holds the adapter's declaration `adapter.toml` beside its schema, and the kind `bump` in its kinds folder, each as headwater's tree holds it at the tag, and its version is the one `lib.versions.<system>` gives `headwater`

#### Scenario: A plugin other than its headwater

- **WHEN** the check runs on a plugin at `0.2.1` and a headwater at `0.3.0`
- **THEN** it fails, naming `headwater-boomdrive-plugin`, `0.2.1` and `0.3.0`

### Requirement: The runner's package names no version and gives its build the root tree

The `boomdrive` package SHALL name no version and read nothing of `Cargo.toml`'s. It SHALL give its build `BOOMDRIVE_TREE`, the id that the script of weir's crate `weir-git-tree` prints for the flake's whole tracked source, and hold no git step of its own (`a-rule-two-tools-apply-has-one-owner`). It SHALL give its build no version, commit, dirty revision or date (`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`).

#### Scenario: Every system's runner

- **WHEN** the nix project's test evaluates the flake for each system it gives
- **THEN** the `boomdrive` package is named `boomdrive`, gives no `version` and no `tree`, sets no `BOOMDRIVE_TREE` while the flake evaluates, and its build gives `BOOMDRIVE_TREE` what the vendored `weir-git-tree-0.0.0/source-tree.sh` prints for the flake's whole source

#### Scenario: The tree is git's

- **WHEN** `nix:tree` builds the runner at the commit that a scratch clone of the checkout is at
- **THEN** the tree id that the built runner's `boomdrive --version` names is git's `rev-parse <commit>^{tree}` of that commit

### Requirement: The flake gives the tag that a lock pins an input at

The flake SHALL give `lib.pinnedTag`, which takes a lock file and the name of one of its root's inputs. It SHALL give the version tag that the lock pins the input at, `v<major>.<minor>.<patch>`, or a beta's with its prerelease, `v<major>.<minor>.<patch>-<pre>`, or `null` where it pins the input by a branch, a revision or any other ref. A name that is no input of the lock's root SHALL fail its evaluation, naming the input.

#### Scenario: An input pinned at a release tag

- **WHEN** `lib.pinnedTag` reads a lock whose input `boomdrive` is pinned from `github:boomdrivedev/boomdrive/v0.56.0`
- **THEN** it gives `v0.56.0`

#### Scenario: An input pinned at a beta's tag

- **WHEN** `lib.pinnedTag` reads a lock whose input `boomdrive` is pinned from `github:boomdrivedev/boomdrive/v0.65.3-pre.5`
- **THEN** it gives `v0.65.3-pre.5`

#### Scenario: An input pinned by a branch or a revision

- **WHEN** `lib.pinnedTag` reads a lock whose input `boomdrive` is pinned from `github:boomdrivedev/boomdrive/main`, then one pinned from `github:boomdrivedev/boomdrive` with no ref
- **THEN** it gives `null` for each

#### Scenario: A name that is no input

- **WHEN** `lib.pinnedTag` is asked for `boomdriv` of a lock whose root has no such input
- **THEN** the evaluation fails, naming `boomdriv`

### Requirement: A tool's package names no version but its pin's

Where the set's package of a tool that the set's lock pins at a release tag gives a version, the flake's test SHALL fail unless it is the tag's without the `v`, naming the tool and both versions. A package that gives no version SHALL pass.

#### Scenario: The tree's packages

- **WHEN** `nix:test` runs on the tree
- **THEN** no case of the packages' versions fails

#### Scenario: A package of another version than its pin

- **WHEN** the check runs on flume pinned at `v0.52.0` and a package of flume that gives `0.51.0`
- **THEN** it fails, naming flume, `0.51.0` and `0.52.0`

#### Scenario: A package that names no version

- **WHEN** the check runs on flume pinned at `v0.52.0` and a package of flume that gives no version
- **THEN** it passes

### Requirement: The flake gives the text of versions.json

The flake SHALL give `lib.versionsJson`, the text of one JSON object: for each tool of `lib.versions`, an object of the tool's `version` and its `requires`, both strings, and nothing else. It SHALL name no version of the set and no runner, so it holds the same bytes under any version (`each-release-names-each-tools-version-range@d6e9b494e965`).

#### Scenario: The tree's versions

- **WHEN** the nix project's test reads `lib.versionsJson` of the flake's outputs as JSON
- **THEN** it names the twelve tools that `lib.versions` names and no other key, and gives each tool the `version` and the `requires` that `lib.versions.<system>` gives it for each of the three systems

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

### Requirement: Rollway's Boomdrive plugin is Rollway's, at Rollway's tag

The set's `rollway-boomdrive-plugin` SHALL be `plugins/boomdrive` of Rollway's tree at the tag `flake.nix` names, copied whole, nothing in it rewritten. Its version SHALL be the set's Rollway's, that tag without its `v`, since Rollway's flake gives no package of the plugin at that tag (plugins-come-from-the-tools-flake; a-boomdrive-plugin-is-one-flake-across-the-tools).

#### Scenario: The plugin at Rollway's tag

- **WHEN** the flake's packages are evaluated for each system
- **THEN** `rollway-boomdrive-plugin` holds the kind `plan` in its kinds folder, `kinds/plan@<version>/kind.toml`, as Rollway's tree holds it at the tag, and its version is the one `lib.versions.<system>` gives `rollway`

#### Scenario: A plugin other than its Rollway

- **WHEN** the check runs on a plugin at `0.2.1` and a Rollway at `0.2.2`
- **THEN** it fails, naming `rollway-boomdrive-plugin`, `0.2.1` and `0.2.2`

### Requirement: Two commits with one tree give one runner

The runner's store path SHALL be the same for two commits that hold one tree, and SHALL differ where any tracked file differs, in `crates/` or outside it. So the runner that the gate's list names at the tested commit is the cache's build of the landed commit (`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`).

#### Scenario: Two commits over one source

- **WHEN** the nix project's test evaluates the flake with a `self` that names one commit, and with a `self` that names another commit, another dirty revision and another date over the same source
- **THEN** each system's `boomdrive` package has one store path for both

#### Scenario: Another source

- **WHEN** the nix project's test evaluates the flake with a `self` over another source
- **THEN** each system's `boomdrive` package has another store path

#### Scenario: Built at two commits with one tree

- **WHEN** `nix:tree` builds the runner for the host's system at the commit that a scratch clone of the checkout is at and at a second commit with the same tree, and evaluates it at a commit that changes `README.md`
- **THEN** the two builds give one store path, the commit that changes `README.md` gives another, and the built runner's `boomdrive --version` names the clone's tree

### Requirement: The task that builds the runner is in no gate

`nix:tree`, which builds the runner's package with Nix, SHALL carry no layer's tag, so no gate runs it, since no gate builds a package of the flake (`the-flakes-merge-gate-builds-each-system-and-boots`). It SHALL be run by its name.

#### Scenario: The task's tags

- **WHEN** the boomdrive crate's rules test reads `nix/moon.yml`
- **THEN** `nix:tree` runs `sh nix/tree.sh` and carries no tag
