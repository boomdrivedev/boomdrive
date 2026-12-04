## MODIFIED Requirements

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

### Requirement: A commit that changes only the site releases nothing

A commit that changes only the site's paths, `site/` and `.github/workflows/pages.yml`, SHALL bump no version that `release.sh next` prints, and SHALL be in no group of `release.sh notes`, whatever its type (core.48; record 0038). A commit that changes the site's paths and any other path SHALL bump the version and be in the notes as any commit is.

#### Scenario: A change to the site alone

- **WHEN** the newest release tag is `v0.1.0` and only a `feat(site): a page` commit follows it, changing a file under `site/` and nothing else
- **THEN** `release.sh next` prints nothing

#### Scenario: A change to the site and the runner

- **WHEN** the newest release tag is `v0.1.0` and a `fix: both` commit follows it, changing a file under `site/` and a file outside it
- **THEN** `release.sh next` prints `v0.1.1`

#### Scenario: The site's commit in no notes

- **WHEN** the newest release tag is `v0.1.0`, followed by `fix(nix): a fix` and by `feat(site): a page`, which changes only a file under `site/`, and `release.sh notes v0.1.1` runs with a versions file
- **THEN** the notes hold `**nix**: A fix` under Fixes, and nothing of the page

## ADDED Requirements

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

`release.sh notes` SHALL exit 2 with its usage where it is not given a tag and a versions file. It SHALL exit 1 where the versions file is missing, is not a JSON object, names no tool, or has a tool whose `version` or `least` is not a string. It SHALL name the file, and SHALL print no notes.

#### Scenario: No versions file

- **WHEN** `release.sh notes v0.2.0` runs with no second argument
- **THEN** it exits 2, prints its usage on standard error, and prints no notes

#### Scenario: What is not a versions file

- **WHEN** `release.sh notes v0.2.0` runs with a file that holds `[]`, then with a file that holds `{}`, then with a file that holds `{"crew": {"version": "0.68.1"}}`
- **THEN** each run exits 1, names the file on standard error, and prints no notes

### Requirement: release-preview shows the next release's notes

`release-preview`, the devenv shell's script, SHALL print the notes that `release.sh notes` makes for the tag that git-cliff bumps to. It SHALL give `release.sh notes` the versions that the shell evaluates from the flake's `lib.versions` for the shell's own system. It SHALL write nothing.

#### Scenario: The preview of a release

- **WHEN** the newest release tag is `v0.1.0`, a `feat:` commit follows it, and `release-preview` runs in the devenv shell
- **THEN** it prints the notes that `release.sh notes v0.2.0` prints with the shell's versions file, its heading `## v0.2.0` but for its date, and `git status` is as it was before it ran
