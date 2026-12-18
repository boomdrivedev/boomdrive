# Spec Delta

## MODIFIED Requirements

### Requirement: Each package is made from this tree, its tool's own flake at its release tag, or the flake's nixpkgs

Each package but Rex's SHALL be a derivation of the source the lock names by its hash: the runner's and the launcher's of this tree; Flume's, sluice's, herdr's, worktrunk's, timber's, boom's and Rollway's of their release tags, each through its own flake; and Ghostty's and SecretSpec's of the flake's nixpkgs. Each tool's version but Ghostty's and SecretSpec's SHALL be its tag's without the `v`, read from its tagged tree, or, for Flume, given by Flume's own `withVersion`.

#### Scenario: Flume through its own flake

- **WHEN** the lock names a tag of Flume's, whose flake's package names no version and gives `withVersion`
- **THEN** the `flume` package is Flume's flake's own package for that system given the tag's version without the `v` by its `withVersion`, its version that one, with `bin/flume.version` beside its binary saying it (`a-tool-reads-its-version-from-the-package-that-installed-it@d44b4debc5ef`)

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

#### Scenario: SecretSpec from the flake's nixpkgs

- **WHEN** the flake is evaluated for each of its three systems
- **THEN** the `secretspec` package is the flake's nixpkgs' `secretspec` for that system, unchanged, its program `secretspec`

### Requirement: Each tool's Claude Code plugins say its tool's version

The manifest of each of the marketplace's `flume`, `sluice`, `sluice-board` and `worktrunk` plugins SHALL say the version of the set's tool it belongs to, or, for `flume` and `worktrunk`, whose manifests name none, no version, so Claude Code reads the marketplace's. The flake's test and the marketplace's build SHALL each fail where one says another, naming the plugin and both versions.

#### Scenario: Each tool's plugins say its tool's version

- **WHEN** the flake is evaluated
- **THEN** each system's `sluice` and `sluice-board` plugin manifests say the version of that system's tool, and `flume`'s and `worktrunk`'s name none

#### Scenario: A plugin other than its tool

- **WHEN** sluice's `plugins/sluice-board` says `0.94.7` and the set's sluice is `0.94.8`
- **THEN** the flake's test fails, naming `sluice-board`, `0.94.7` and `0.94.8`, and the marketplace's build fails naming its plugin and both versions

#### Scenario: worktrunk's plugin, which names no version

- **WHEN** worktrunk's manifest names no version and the set's worktrunk is `0.80.0`
- **THEN** the marketplace lists `worktrunk` at `0.80.0` and neither the flake's test nor the build fails; and where the manifest says `0.79.0`, the flake's test fails, naming `worktrunk`, `0.79.0` and `0.80.0`

#### Scenario: Flume's plugin, which names no version

- **WHEN** Flume's manifest names no version and the set's Flume is `0.57.1`
- **THEN** the marketplace lists `flume` at `0.57.1` and neither the flake's test nor the build fails; and where the manifest says `0.57.0`, the flake's test fails, naming `flume`, `0.57.0` and `0.57.1`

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

### Requirement: The runner's tests pass with the set's own tools

The runner's tests SHALL run the set's own Flume and sluice, the flake's packages of its lock, given to the runner's tests by their paths. Those tests SHALL check each program's version against its tag, and read the answers a scratch host gives with the runner's own readers. No test of the set SHALL run a Flume or a sluice found on the host's `PATH`.

#### Scenario: Each tool's version

- **WHEN** the runner's tests run
- **THEN** the set's Flume's `flume.version` beside its binary says Flume's tag without the `v`, its `--version` names the revision of Flume's tag, its flume host names that version in its answer to the runner's hello, and the set's sluice says `sluice <sluice's tag without the v>`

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
