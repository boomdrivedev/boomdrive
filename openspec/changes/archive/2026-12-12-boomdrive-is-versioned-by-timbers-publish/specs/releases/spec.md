# Spec Delta

## ADDED Requirements

### Requirement: No file of the tree names Boomdrive's version

`root:versions` SHALL fail where `Cargo.toml`'s `[workspace.package]` gives a `version`, where a crate that `[workspace]` lists gives a `version` or `version.workspace = true` in its `[package]`, or where `install.sh` has a line `version=`, naming the file and what it gives. It SHALL pass otherwise. It SHALL NOT read `Cargo.lock`, whose `0.0.0` for each crate is cargo's record of a crate that names no version.

#### Scenario: The tree

- **WHEN** `root:versions` runs on the tree
- **THEN** it passes

#### Scenario: A version under the workspace

- **WHEN** `check-versions.sh` runs on a copy of the tree whose `Cargo.toml` gives `version = "0.8.0"` under `[workspace.package]`
- **THEN** it fails, naming `Cargo.toml` and `0.8.0`

#### Scenario: A crate that takes the workspace's version

- **WHEN** `check-versions.sh` runs on a copy of the tree whose `crates/boomdrive-control/Cargo.toml` gives `version.workspace = true`
- **THEN** it fails, naming `crates/boomdrive-control/Cargo.toml`

#### Scenario: An install that names a version

- **WHEN** `check-versions.sh` runs on a copy of the tree whose `install.sh` has the line `version=0.8.0`
- **THEN** it fails, naming `install.sh` and `0.8.0`

### Requirement: Boomdrive makes no version, tag or release of its own

No workflow of the tree SHALL make a commit, a tag or a GitHub release, or push. `root:versions` SHALL fail where a workflow under `.github/workflows/` runs `git commit`, `git tag`, `git push` or `gh release`, naming the workflow and the line. timber's publish names and tags each version of the set (`a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it`).

#### Scenario: The tree's workflows

- **WHEN** `root:versions` runs on the tree
- **THEN** no workflow under `.github/workflows/` makes a commit, a tag or a release, or pushes, and the tree holds no `release.sh` and no `set-version.sh`

#### Scenario: A workflow that releases

- **WHEN** `check-versions.sh` runs on a copy of the tree with a workflow `.github/workflows/release.yml` that runs `gh release create "$TAG"`
- **THEN** it fails, naming `.github/workflows/release.yml` and that line

### Requirement: cliff.toml names no output and no bump

`cliff.toml` SHALL name no `output` under `[changelog]`, so Boomdrive takes no release commit and keeps no changelog file (`a-release-commit-is-an-option-that-writes-only-git-cliffs-outputs`). It SHALL hold no `[bump]`, since timber's version rule gives the bump. `root:versions` SHALL fail where it names either, naming `cliff.toml` and the key.

#### Scenario: The tree's cliff.toml

- **WHEN** `root:versions` runs on the tree
- **THEN** `cliff.toml` names no `output` and holds no `[bump]`

#### Scenario: A changelog file

- **WHEN** `check-versions.sh` runs on a copy of the tree whose `cliff.toml` gives `output = "CHANGELOG.md"` under `[changelog]`
- **THEN** it fails, naming `cliff.toml` and `output`

#### Scenario: A bump of git-cliff's own

- **WHEN** `check-versions.sh` runs on a copy of the tree whose `cliff.toml` holds `[bump]`
- **THEN** it fails, naming `cliff.toml` and `[bump]`

### Requirement: A commit that changes only the site is in no notes

A commit that changes only the site's paths, `site/`, `site-address/` and `.github/workflows/pages.yml`, SHALL be in no group of the notes that `git cliff` makes under `cliff.toml`, whatever its type. A commit that changes the site's paths and any other path SHALL be in the notes as any commit is (core.48; record 0038).

#### Scenario: A change to the site alone

- **WHEN** the newest release tag is `v0.1.0`, followed by `fix(nix): a fix` and by `feat(site): a page`, which changes only a file under `site/`, and `git cliff --unreleased --tag v0.1.1` runs under `cliff.toml`
- **THEN** the notes hold `**nix**: A fix` under Fixes, and nothing of the page

#### Scenario: A change to the site's address alone

- **WHEN** the newest release tag is `v0.1.0`, followed by `fix(nix): a fix` and by `feat(site-address): a record`, which changes only a file under `site-address/`, and `git cliff --unreleased --tag v0.1.1` runs under `cliff.toml`
- **THEN** the notes hold `**nix**: A fix` under Fixes, and nothing of the record

#### Scenario: A change to the site and the runner

- **WHEN** the newest release tag is `v0.1.0`, followed by `fix: both`, which changes a file under `site/` and a file outside it, and `git cliff --unreleased --tag v0.1.1` runs under `cliff.toml`
- **THEN** the notes hold `Both` under Fixes

### Requirement: A commit that names a host's step is in the notes whatever its type

A commit with a `Host-move` footer SHALL be among the commits of the notes that `git cliff` makes under `cliff.toml`, whatever its type, so that its step is under `Moving a host`. A commit of a type that the notes skip SHALL stay in no group of the notes when it has the footer.

#### Scenario: A chore that names a step

- **WHEN** the newest release tag is `v0.1.0`, followed by `fix(nix): a fix` and by `chore(nix): a chore` with the footer `Host-move: Restart the host.`, and `git cliff --unreleased --tag v0.1.1` runs under `cliff.toml`
- **THEN** the notes hold `Restart the host.` under `Moving a host`, and the chore's subject in no group

### Requirement: The notes name versions.json

After the section `Moving a host`, the notes SHALL hold a section `Tools` of one line, which says that each tool of the set, its version in the set and its least version are in `versions.json`, beside `install.sh` (`each-release-names-each-tools-least-version@6bf7d878f195`). The notes SHALL hold no table of the tools.

#### Scenario: The tools of a release

- **WHEN** the newest release tag is `v0.1.0`, followed by `fix(nix): a fix`, and `git cliff --unreleased --tag v0.1.1` runs under `cliff.toml`
- **THEN** the section `Tools` follows `Moving a host`, holds one line that names `versions.json` and `install.sh`, and holds no table

### Requirement: release-preview shows the notes since the newest tag

`release-preview`, the devenv shell's script, SHALL print the notes that `git cliff --unreleased` makes under `cliff.toml`, of the commits since the newest release tag, headed `Unreleased` and naming no version, since timber's publish names the version. It SHALL write nothing.

#### Scenario: The preview

- **WHEN** the newest release tag is `v0.1.0`, a `feat: a feature` commit follows it, and `release-preview` runs in the devenv shell
- **THEN** it prints notes headed `Unreleased` that hold `A feature` under Features, name no version, and `git status` is as it was before it ran

## MODIFIED Requirements

### Requirement: The notes are git-cliff's, for the same commits

`git cliff --unreleased --tag <tag>`, under `cliff.toml`, SHALL print the notes of the commits since the newest release tag, headed by the tag: breaking changes, features, fixes, performance, refactors and documentation, each a group of its own in that order, each commit a line of its scope, its subject and a link to it. A chore, a test, a build, CI, a style change or a commit git-cliff cannot read SHALL be in no group, and no line SHALL hold a `Co-Authored-By` trailer.

#### Scenario: A release's notes

- **WHEN** the newest release tag is `v0.1.0`, followed by `feat(boomdrive): a feature`, `fix(nix): a fix`, `docs(adr, architecture): a record` and `chore: a chore`, the feature carrying a `Co-Authored-By` trailer, and `git cliff --unreleased --tag v0.2.0` runs under `cliff.toml`
- **THEN** the notes are headed `v0.2.0`, hold `**boomdrive**: A feature` under Features, `**nix**: A fix` under Fixes and `**adr, architecture**: A record` under Documentation, in that order, and hold nothing of the chore or the trailer

#### Scenario: The notes after a release commit

- **WHEN** `v0.1.0` names a release commit cut from a commit of `main` that follows `feat: a start`, `fix(nix): a fix` follows on `main`, and `git cliff --unreleased --tag v0.1.1` runs under `cliff.toml`
- **THEN** the notes hold `**nix**: A fix` under Fixes, and nothing of the start

#### Scenario: The notes after a tag on main

- **WHEN** `v0.1.0` names a commit of `main` that follows `feat: a start`, `fix(nix): a fix` follows it, and `git cliff --unreleased --tag v0.1.1` runs under `cliff.toml`
- **THEN** the notes hold `**nix**: A fix` under Fixes, and nothing of the start

### Requirement: The notes name each step a host takes by hand

After git-cliff's groups, the notes that `git cliff` makes under `cliff.toml` SHALL hold a section `Moving a host`. It holds one line for each footer `Host-move` of a commit in the release, whatever the case of the footer's name, in the commits' order. Each line gives the footer's words and a link to its commit. Where no commit of the release has the footer, the section SHALL hold one line that says a host takes no step by hand.

#### Scenario: Two steps

- **WHEN** the newest release tag is `v0.1.0`, followed by `fix(nix): the set takes Flume v0.39.0` with the footer `Host-move: Run flume host attach again.` and by `feat: a feature` with the footer `host-move: Remove the old socket.`, and `git cliff --unreleased --tag v0.2.0` runs under `cliff.toml`
- **THEN** the section `Moving a host` follows the groups, and holds `Run flume host attach again.` and then `Remove the old socket.`, each with a link to its commit

#### Scenario: No step

- **WHEN** the newest release tag is `v0.1.0`, followed only by `fix(nix): a fix` with no `Host-move` footer, and `git cliff --unreleased --tag v0.1.1` runs under `cliff.toml`
- **THEN** the section `Moving a host` holds one line, which says that a host takes no step by hand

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

#### Scenario: After a tag on main

- **WHEN** `v0.1.0` names a commit of `main`, and a commit `Add a feature` follows it on `main`
- **THEN** the check fails, naming that commit

## REMOVED Requirements

### Requirement: The version is git-cliff's, from the commits since the newest release

**Reason**: timber's publish names each version, by its version rule over the commits since the component's newest tag (`a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it`, `boomdrives-version-is-git-cliffs-from-its-conventional-commits`).
**Migration**: The later change of the bolt declares the set's component and its version rule to timber's publish. `release.sh next` goes.

### Requirement: Each push to main that git-cliff finds a new version in is released

**Reason**: Boomdrive makes no version, tag or release of its own (`a-versions-tag-names-the-commit-that-main-landed`).
**Migration**: The workflow `release` goes. The later change of the bolt runs timber's publish on each landing of `main`.

### Requirement: A release's tag names its release commit, which writes its version into the tree

**Reason**: No commit writes a version, and a version's tag names a commit that `main` landed (`no-file-of-a-tree-carries-a-version`, `a-versions-tag-names-the-commit-that-main-landed`).
**Migration**: `release.sh commit` goes. The tags made before this change stay, on the release commits they name.

### Requirement: main's tree names 0.0.0

**Reason**: No file of the tree carries a version, not even `0.0.0` (`no-file-of-a-tree-carries-a-version`).
**Migration**: `root:versions` holds the tree to name no version (the requirement `No file of the tree names Boomdrive's version`).

### Requirement: set-version.sh writes a release's version and nothing else

**Reason**: No script writes a version into the tree (`no-file-of-a-tree-carries-a-version`).
**Migration**: `set-version.sh` goes.

### Requirement: install.sh carries Boomdrive's version

**Reason**: timber packs `install.sh` with no version in its bytes, and no file of the tree carries one (`no-file-of-a-tree-carries-a-version`).
**Migration**: The install finds the tag that it adds (the install spec).

### Requirement: The notes name each tool of the set, its version and its least version

**Reason**: timber's publish renders the notes from the commits alone, so they take nothing from the flake's `lib.versions` (`each-release-names-each-tools-least-version@6bf7d878f195`).
**Migration**: Each release has `versions.json` beside `install.sh`, which the later change of the bolt makes and attaches. The notes name it (the requirement `The notes name versions.json`).

### Requirement: release.sh notes refuses a versions file it cannot read

**Reason**: `release.sh` goes, and the notes read no versions file.
**Migration**: None.

### Requirement: A commit that changes only the site releases nothing

**Reason**: Whether a commit makes a version is timber's version rule's, over the component's paths.
**Migration**: The requirement `A commit that changes only the site is in no notes` keeps the notes. The later change of the bolt declares the component's paths without the site's.

### Requirement: A commit that names a host's step is released whatever its type

**Reason**: Whether a commit makes a version is timber's version rule's. The step stays in the notes whatever the commit's type.
**Migration**: The requirement `A commit that names a host's step is in the notes whatever its type`.

### Requirement: release-preview shows the next release's notes

**Reason**: Only timber's publish names the next version.
**Migration**: The requirement `release-preview shows the notes since the newest tag`.
