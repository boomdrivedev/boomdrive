## MODIFIED Requirements

### Requirement: Every commit since the newest release is conventional

`root:commits` SHALL fail where a commit since the newest release tag `v<major>.<minor>.<patch>` by version, every commit where there is none, is not a Conventional Commit under `.versionrc`, naming it, and SHALL pass otherwise. A merge commit, and a commit whose subject opens `Revert "`, SHALL not be checked. A scope SHALL be allowed to name several parts of the tree, separated by commas.

#### Scenario: A commit that is not conventional

- **WHEN** the newest release tag is followed by a commit `Add a feature`
- **THEN** the check fails, naming that commit

#### Scenario: Merges, reverts and several scopes

- **WHEN** the newest release tag is followed by a merge commit, a commit `git revert` wrote and a commit `docs(adr, architecture): a record`
- **THEN** the check passes

#### Scenario: Before the newest release

- **WHEN** a commit `Add a feature` precedes the newest release tag, and only conventional commits follow it
- **THEN** the check passes

#### Scenario: Before a release commit

- **WHEN** a commit `Add a feature` precedes the commit of `main` that the release commit of `v0.1.0` was cut from, and only conventional commits follow it on `main`
- **THEN** the check passes

#### Scenario: After a release commit

- **WHEN** `v0.1.0` names a release commit cut from `main`, and a commit `Add a feature` follows on `main`
- **THEN** the check fails, naming that commit

### Requirement: main's tree names 0.0.0

`root:versions` SHALL fail where `Cargo.toml`'s `[workspace.package]` gives a version other than `0.0.0`, or none, where a workspace crate does not take the workspace's version, or where a crate's entry in `Cargo.lock` gives another, naming the file or the crate and both versions, and SHALL pass otherwise.

#### Scenario: main's tree

- **WHEN** `root:versions` runs on the tree
- **THEN** it passes

#### Scenario: A version where main's should be

- **WHEN** `check-versions.sh` runs on a copy of the tree's manifests that `set-version.sh 0.8.0` wrote
- **THEN** it fails, naming `Cargo.toml` and `0.8.0`

#### Scenario: A crate's entry that differs

- **WHEN** `check-versions.sh` runs on a copy of the tree's manifests whose `Cargo.lock` alone gives the crate `boomdrive-control` `0.8.0`
- **THEN** it fails, naming `boomdrive-control` and `0.8.0`

### Requirement: install.sh carries Boomdrive's version

`install.sh`'s `version=` SHALL carry Boomdrive's version. `set-version.sh` SHALL write it and change no other line of the file. `root:versions` SHALL fail where it gives a version other than `0.0.0`, or none, naming `install.sh` and both versions (the install spec).

#### Scenario: The install's version written

- **WHEN** `set-version.sh 98.76.54` runs on a copy of the tree's manifests and `install.sh`
- **THEN** `install.sh` gives `version=98.76.54`, and no other line of it changed

#### Scenario: An install of another version

- **WHEN** `check-versions.sh` runs on a copy of the tree whose `install.sh` gives `version=0.8.0`
- **THEN** it fails, naming `install.sh` and `0.8.0`
