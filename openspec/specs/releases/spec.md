# releases Specification

## Purpose
Boomdrive's versions, tags and release notes, made by git-cliff from the Conventional Commits since the newest release tag. It covers how the next version is found, what its notes hold, the workflow `release` that tags a release commit, cut from the commit of `main` that was pushed, which writes the version into the tree, and publishes its notes, building nothing, and the gate's checks that `main`'s tree names `0.0.0` and that every commit since the newest release is conventional (core.48; record 0024).

## Requirements

### Requirement: The version is git-cliff's, from the commits since the newest release

`release.sh next` SHALL print the tag `v<version>` of the version git-cliff makes under `cliff.toml` from the commits since the newest tag `v<major>.<minor>.<patch>` by version, in the history or on a release commit off it, `v0.1.0` where there is none. Before `1.0.0`, a feature or a breaking change SHALL bump the minor version, and any other commit the notes keep the patch. Where that version is tagged already, it SHALL print nothing and say so on standard error, and SHALL write nothing.

#### Scenario: The first release

- **WHEN** a history with no release tag holds a `feat:` and a `fix:` commit
- **THEN** `release.sh next` prints `v0.1.0`

#### Scenario: A feature

- **WHEN** the newest release tag is `v0.1.0` and a `feat:` commit follows it
- **THEN** `release.sh next` prints `v0.2.0`

#### Scenario: A fix

- **WHEN** the newest release tag is `v0.1.0` and a `fix:` commit follows it
- **THEN** `release.sh next` prints `v0.1.1`

#### Scenario: A breaking change before 1.0.0

- **WHEN** the newest release tag is `v0.1.0` and a `fix!:` commit follows it
- **THEN** `release.sh next` prints `v0.2.0`

#### Scenario: Nothing to release

- **WHEN** the newest release tag is `v0.1.0` and only `chore:` and `test:` commits follow it
- **THEN** `release.sh next` prints nothing

#### Scenario: A fix after a release commit

- **WHEN** `v0.1.0` names a release commit cut from `main`, off its history, and a `fix:` commit follows on `main`
- **THEN** `release.sh next` prints `v0.1.1`

#### Scenario: Nothing to release after a release commit

- **WHEN** `v0.1.0` names a release commit cut from `main`, and only a `chore:` commit follows on `main`
- **THEN** `release.sh next` prints nothing, and says `v0.1.0` is released already

### Requirement: The notes are git-cliff's, for the same commits

`release.sh notes <tag> <versions>` SHALL print git-cliff's notes, under `cliff.toml`, of the commits since the newest release tag, headed by the tag: breaking changes, features, fixes, performance, refactors and documentation, each a group of its own in that order, each commit a line of its scope, its subject and a link to it. A chore, a test, a build, CI, a style change or a commit git-cliff cannot read SHALL be in no group, and no line SHALL hold a `Co-Authored-By` trailer.

#### Scenario: A release's notes

- **WHEN** the newest release tag is `v0.1.0`, followed by `feat(boomdrive): a feature`, `fix(nix): a fix`, `docs(adr, architecture): a record` and `chore: a chore`, the feature carrying a `Co-Authored-By` trailer, and `release.sh notes v0.2.0` runs with a versions file
- **THEN** the notes are headed `v0.2.0`, hold `**boomdrive**: A feature` under Features, `**nix**: A fix` under Fixes and `**adr, architecture**: A record` under Documentation, in that order, and hold nothing of the chore or the trailer

#### Scenario: The notes after a release commit

- **WHEN** `v0.1.0` names a release commit cut from a commit of `main` that follows `feat: a start`, `fix(nix): a fix` follows on `main`, and `release.sh notes v0.1.1` runs with a versions file
- **THEN** the notes hold `**nix**: A fix` under Fixes, and nothing of the start

### Requirement: Each push to main that git-cliff finds a new version in is released

The workflow `release` SHALL run on a push to `main` alone, one run at a time. Given a tag by `release.sh next`, it SHALL make the notes with `release.sh notes` and the flake's `lib.versions`, and the release commit with `release.sh commit`. It SHALL push the tag alone with no force. It SHALL publish the tag's GitHub release with the notes and the release commit's `install.sh` as its one file, then run `cache` at the tag. It SHALL build nothing, make no commit of its own and push no branch.

#### Scenario: The workflow's trigger

- **WHEN** the workflow `release` is read
- **THEN** it runs on a push to `main` alone, one run at a time, none cancelled

#### Scenario: A release

- **WHEN** the workflow `release` is read
- **THEN** it takes the tag from `release.sh next`. It writes `lib.versions.x86_64-linux` with `nix eval --json` to a file, then writes `release.sh notes`'s notes of the tag and that file, with git-cliff and jq from the flake's nixpkgs, before it runs `release.sh commit`. It takes `install.sh` from the tag with `git cat-file`, and pushes `refs/tags/$TAG` alone. It publishes the tag with `gh release create` with the notes and `install.sh`, and runs `cache` at the tag with `gh workflow run`

#### Scenario: Nothing built, committed or pushed but the tag

- **WHEN** the workflow `release` is read
- **THEN** it holds no `nix build`, `cargo`, `upload-artifact`, `git commit` or `git tag`, and its one `git push` pushes the tag with no force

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

### Requirement: A commit that changes only the site releases nothing

A commit that changes only the site's paths, `site/`, `site-address/` and `.github/workflows/pages.yml`, SHALL bump no version that `release.sh next` prints, and SHALL be in no group of `release.sh notes`, whatever its type (core.48; record 0038). A commit that changes the site's paths and any other path SHALL bump the version and be in the notes as any commit is.

#### Scenario: A change to the site alone

- **WHEN** the newest release tag is `v0.1.0` and only a `feat(site): a page` commit follows it, changing a file under `site/` and nothing else
- **THEN** `release.sh next` prints nothing

#### Scenario: A change to the site's address alone

- **WHEN** the newest release tag is `v0.1.0` and only a `feat(site-address): a record` commit follows it, changing a file under `site-address/` and nothing else
- **THEN** `release.sh next` prints nothing

#### Scenario: A change to the site and the runner

- **WHEN** the newest release tag is `v0.1.0` and a `fix: both` commit follows it, changing a file under `site/` and a file outside it
- **THEN** `release.sh next` prints `v0.1.1`

#### Scenario: The site's commit in no notes

- **WHEN** the newest release tag is `v0.1.0`, followed by `fix(nix): a fix` and by `feat(site): a page`, which changes only a file under `site/`, and `release.sh notes v0.1.1` runs with a versions file
- **THEN** the notes hold `**nix**: A fix` under Fixes, and nothing of the page

### Requirement: A release's tag names its release commit, which writes its version into the tree

`release.sh commit <tag>` SHALL make a commit from HEAD's committed files, and tag it `<tag>`. Its one parent SHALL be HEAD, and its subject `chore(release): <tag>`. Its tree SHALL be HEAD's but for the version that `set-version.sh` writes. It SHALL change no working file, index entry or branch. It SHALL refuse a tag that exists, with exit 1, and one that is not `v<major>.<minor>.<patch>`, with exit 2, making nothing.

#### Scenario: The release commit

- **WHEN** `main` holds the tree's `Cargo.toml`, `Cargo.lock` and crates' manifests, and `release.sh commit v0.2.0` runs on it
- **THEN** the tag `v0.2.0` names a commit whose one parent is `main`'s tip, and whose subject is `chore(release): v0.2.0`. The commit changes `Cargo.toml`, `Cargo.lock` and `install.sh` alone, and each gives `0.2.0` where Boomdrive's version is

#### Scenario: main is left as it was

- **WHEN** `release.sh commit v0.2.0` has run on `main`
- **THEN** `main`'s tip, the branch checked out, the working tree and `git status` are as they were before it ran

#### Scenario: A tag that exists

- **WHEN** `v0.2.0` is a tag, and `release.sh commit v0.2.0` runs
- **THEN** it exits 1, naming `v0.2.0`, and makes no commit

#### Scenario: What is not a tag

- **WHEN** `release.sh commit 0.2.0` runs
- **THEN** it exits 2, and makes no commit and no tag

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

### Requirement: set-version.sh writes a release's version and nothing else

`set-version.sh <version> [<root>]` SHALL write the version into each place `root:versions` reads in `Cargo.toml` and `Cargo.lock`, and change no other line. It SHALL refuse a version that is not `<major>.<minor>.<patch>`, with exit 2, and a file with no place to write it, with exit 1, naming that file and leaving it as it was.

#### Scenario: A release's version and nothing else

- **WHEN** `set-version.sh 98.76.54` runs on a copy of the tree's `Cargo.toml` and `Cargo.lock`
- **THEN** each place `root:versions` reads gives `98.76.54`, and every line it changed, in either file, gives `"98.76.54"`, as many added as removed

#### Scenario: What is not a version

- **WHEN** `set-version.sh 1.2` runs on a copy of the tree's `Cargo.toml` and `Cargo.lock`
- **THEN** it exits 2, and both files are as they were

#### Scenario: Nowhere to write it

- **WHEN** `set-version.sh 98.76.54` runs on a copy whose `Cargo.toml` gives no version under `[workspace.package]`
- **THEN** it exits 1, naming `Cargo.toml`, and that file is as it was

### Requirement: install.sh carries Boomdrive's version

`install.sh`'s `version=` SHALL carry Boomdrive's version. `set-version.sh` SHALL write it and change no other line of the file. `root:versions` SHALL fail where it gives a version other than `0.0.0`, or none, naming `install.sh` and both versions (the install spec).

#### Scenario: The install's version written

- **WHEN** `set-version.sh 98.76.54` runs on a copy of the tree's manifests and `install.sh`
- **THEN** `install.sh` gives `version=98.76.54`, and no other line of it changed

#### Scenario: An install of another version

- **WHEN** `check-versions.sh` runs on a copy of the tree whose `install.sh` gives `version=0.8.0`
- **THEN** it fails, naming `install.sh` and `0.8.0`

### Requirement: The notes name each step a host takes by hand

After git-cliff's groups, `release.sh notes` SHALL print a section `Moving a host`. It holds one line for each footer `Host-move` of a commit in the release, whatever the case of the footer's name, in the commits' order. Each line gives the footer's words and a link to its commit. Where no commit of the release has the footer, the section SHALL hold one line that says a host takes no step by hand.

#### Scenario: Two steps

- **WHEN** the newest release tag is `v0.1.0`, followed by `fix(nix): the set takes Flume v0.39.0` with the footer `Host-move: Run flume host attach again.` and by `feat: a feature` with the footer `host-move: Remove the old socket.`, and `release.sh notes v0.2.0` runs with a versions file
- **THEN** the section `Moving a host` follows the groups, and holds `Run flume host attach again.` and then `Remove the old socket.`, each with a link to its commit

#### Scenario: No step

- **WHEN** the newest release tag is `v0.1.0`, followed only by `fix(nix): a fix` with no `Host-move` footer, and `release.sh notes v0.1.1` runs with a versions file
- **THEN** the section `Moving a host` holds one line, which says that a host takes no step by hand

### Requirement: A commit that names a host's step is released whatever its type

A commit with a `Host-move` footer SHALL be in the release that `release.sh next` finds, whatever its type, so that its step is in the notes. A commit of a type that the notes skip SHALL stay in no group of the notes when it has the footer.

#### Scenario: A chore that names a step

- **WHEN** the newest release tag is `v0.1.0`, and only `chore(nix): a chore` follows it, with the footer `Host-move: Restart the host.`
- **THEN** `release.sh next` prints `v0.1.1`, and `release.sh notes v0.1.1` with a versions file holds `Restart the host.` under `Moving a host` and the chore's subject in no group

### Requirement: The notes name each tool of the set, its version and its least version

After the section `Moving a host`, `release.sh notes` SHALL print a section `Tools`. It is a table with the columns Tool, Version and Least version, and one row for each tool that the versions file names, in the order of the tools' names. The versions file is a JSON object, as `nix eval --json` prints the flake's `lib.versions.<system>`. Each key is a tool, and each value gives the tool's `version` and its `least` version.

#### Scenario: The tools of a release

- **WHEN** the versions file is `{"flume": {"version": "0.38.3", "least": "0.38.3"}, "crew": {"version": "0.68.1", "least": "0.68.0"}}`, and `release.sh notes v0.2.0` runs with it
- **THEN** the section `Tools` follows `Moving a host`, and its table has the row of crew, `0.68.1` and `0.68.0`, then the row of flume, `0.38.3` and `0.38.3`, and no other row

### Requirement: release.sh notes refuses a versions file it cannot read

`release.sh notes` SHALL exit 2 with its usage where it is not given a tag and a versions file. It SHALL exit 1 where the versions file is missing, is not a JSON object, names no tool, has a tool whose `version` or `least` is not a string, or has a tool whose `held` is neither absent, null, nor an object whose `version` and `why` are strings. It SHALL name the file, and SHALL print no notes.

#### Scenario: No versions file

- **WHEN** `release.sh notes v0.2.0` runs with no second argument
- **THEN** it exits 2, prints its usage on standard error, and prints no notes

#### Scenario: What is not a versions file

- **WHEN** `release.sh notes v0.2.0` runs with a file that holds `[]`, then with a file that holds `{}`, then with a file that holds `{"crew": {"version": "0.68.1"}}`
- **THEN** each run exits 1, names the file on standard error, and prints no notes

#### Scenario: A hold it cannot read

- **WHEN** `release.sh notes v0.2.0` runs with a file that holds `{"boom": {"version": "0.39.0", "least": "0.38.0", "held": "0.42.0"}}`, then with a file that holds `{"boom": {"version": "0.39.0", "least": "0.38.0", "held": {"version": "0.42.0"}}}`
- **THEN** each run exits 1, names the file on standard error, and prints no notes

### Requirement: release-preview shows the next release's notes

`release-preview`, the devenv shell's script, SHALL print the notes that `release.sh notes` makes for the tag that git-cliff bumps to. It SHALL give `release.sh notes` the versions that the shell evaluates from the flake's `lib.versions` for the shell's own system. It SHALL write nothing.

#### Scenario: The preview of a release

- **WHEN** the newest release tag is `v0.1.0`, a `feat:` commit follows it, and `release-preview` runs in the devenv shell
- **THEN** it prints the notes that `release.sh notes v0.2.0` prints with the shell's versions file, its heading `## v0.2.0` but for its date, and `git status` is as it was before it ran

### Requirement: The notes name each release the set holds back

After the section `Tools`, `release.sh notes` SHALL print a section `Held back`. It holds one line for each tool of the versions file whose `held` is an object, in the order of the tools' names, giving the tool, the held release's `version` and its `why`. Where no tool's `held` is an object, the section SHALL hold one line that says the set holds back no release.

#### Scenario: A held release

- **WHEN** the versions file is `{"boom": {"version": "0.39.0", "least": "0.38.0", "held": {"version": "0.42.0", "why": "https://app.boomdrive.dev, at boomdrive-cloud 8454a0b, does not speak version 2 of boom's store"}}, "flume": {"version": "0.51.0", "least": "0.48.0", "held": null}}`, and `release.sh notes v0.2.0` runs with it
- **THEN** the section `Held back` follows `Tools`, and holds one line that gives boom, `0.42.0` and `https://app.boomdrive.dev, at boomdrive-cloud 8454a0b, does not speak version 2 of boom's store`, and no line of flume

#### Scenario: No held release

- **WHEN** the versions file is `{"flume": {"version": "0.51.0", "least": "0.48.0", "held": null}, "herdr": {"version": "0.9.5", "least": "0.9.5"}}`, and `release.sh notes v0.2.0` runs with it
- **THEN** the section `Held back` follows `Tools`, and holds one line that says the set holds back no release
