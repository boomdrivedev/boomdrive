# releases Specification

## Purpose
Boomdrive's notes and the tree's checks of its version. timber's publish names and tags each version of the set from the Conventional Commits since the newest tag, and the tree names none. It covers the notes that git-cliff makes under `cliff.toml`, `release-preview`, the check that every commit since the newest tag is conventional, and that no file of the tree names a version and no workflow makes a release (core.48; record 0024).

## Requirements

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

### Requirement: Every commit since the newest release is conventional

`root:commits` SHALL fail, naming the commit, where git-cliff under `cliff.toml`'s `require_conventional` reads a commit since the newest release tag `v<major>.<minor>.<patch>`, or any commit where there is none, as no Conventional Commit. It SHALL check the site's commits too. It SHALL not check a merge commit, one whose subject opens `Revert "`, or sluice's own `sluice candidate`. A scope MAY name several parts of the tree, separated by commas.

#### Scenario: A commit that is not conventional

- **WHEN** the newest release tag is followed by a commit `Add a feature`
- **THEN** the check fails, naming that commit

#### Scenario: A commit to the site that is not conventional

- **WHEN** the newest release tag is followed by a commit `Add a page`, which changes only a file under `site/`
- **THEN** the check fails, naming that commit

#### Scenario: sluice's candidate

- **WHEN** the newest release tag is followed by conventional commits and a commit `sluice candidate`
- **THEN** the check passes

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

### Requirement: The notes name each step a host takes by hand

After git-cliff's groups, the notes that `git cliff` makes under `cliff.toml` for a version of the flake, whose tag opens `v`, SHALL hold a section `Moving a host`. It holds one line for each footer `Host-move` of a commit in the release, whatever the case of the footer's name, in the commits' order. Each line gives the footer's words and a link to its commit. Where no commit of the release has the footer, the section SHALL hold one line that says a host takes no step by hand.

#### Scenario: Two steps

- **WHEN** the newest release tag is `v0.1.0`, followed by `fix(nix): the set takes Flume v0.39.0` with the footer `Host-move: Run flume host attach again.` and by `feat: a feature` with the footer `host-move: Remove the old socket.`, and `git cliff --unreleased --tag v0.2.0` runs under `cliff.toml`
- **THEN** the section `Moving a host` follows the groups, and holds `Run flume host attach again.` and then `Remove the old socket.`, each with a link to its commit

#### Scenario: No step

- **WHEN** the newest release tag is `v0.1.0`, followed only by `fix(nix): a fix` with no `Host-move` footer, and `git cliff --unreleased --tag v0.1.1` runs under `cliff.toml`
- **THEN** the section `Moving a host` holds one line, which says that a host takes no step by hand

### Requirement: No file of the tree names Boomdrive's version

`Cargo.toml`'s `[workspace.package]` SHALL give no `version`, no crate that `[workspace]` lists SHALL give a `version` or `version.workspace = true` in its `[package]`, and `install.sh` SHALL have no line `version=` (`no-file-of-a-tree-carries-a-version`). `Cargo.lock`'s `0.0.0` for each crate is cargo's record of a crate that names no version.

#### Scenario: The tree

- **WHEN** `Cargo.toml`, the manifest of each crate it lists and `install.sh` are read
- **THEN** none of them gives a version of Boomdrive

### Requirement: Boomdrive makes no version, tag or release of its own

No workflow line of the tree SHALL run `git commit`, `git tag`, `git push` or `gh release`. Only timber's publish, which the workflow `publish` runs, SHALL name and tag a version of the set (`a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it`).

#### Scenario: The tree's workflows

- **WHEN** the workflows under `.github/workflows/` are read
- **THEN** none makes a commit, a tag or a release, or pushes, and the tree holds no `release.sh` and no `set-version.sh`

### Requirement: cliff.toml names no output and no bump

`cliff.toml` SHALL name no `output` under `[changelog]`, so Boomdrive takes no release commit and keeps no changelog file (`a-release-commit-is-an-option-that-writes-only-git-cliffs-outputs`). It SHALL hold no `[bump]`, since timber's version rule gives the bump.

#### Scenario: The tree's cliff.toml

- **WHEN** `cliff.toml` is read
- **THEN** it names no `output` and holds no `[bump]`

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

After the section `Moving a host`, the notes of a version of the flake SHALL hold a section `Tools` of one line, which says that each tool of the set, its version in the set and the SemVer range of its versions that the set runs with are in `versions.json`, beside `install.sh` (`each-release-names-each-tools-version-range@d6e9b494e965`). The notes SHALL hold no table of the tools.

#### Scenario: The tools of a release

- **WHEN** the newest release tag is `v0.1.0`, followed by `fix(nix): a fix`, and `git cliff --unreleased --tag v0.1.1` runs under `cliff.toml`
- **THEN** the section `Tools` follows `Moving a host`, holds one line that names `versions.json` and `install.sh`, and holds no table

### Requirement: release-preview shows the notes since the newest tag

`release-preview`, the devenv shell's script, SHALL print the notes that `git cliff --unreleased` makes under `cliff.toml`, of the commits since the newest release tag, headed `Unreleased` and naming no version, since timber's publish names the version. It SHALL write nothing.

#### Scenario: The preview

- **WHEN** the newest release tag is `v0.1.0`, a `feat: a feature` commit follows it, and `release-preview` runs in the devenv shell
- **THEN** it prints notes headed `Unreleased` that hold `A feature` under Features, name no version, and `git status` is as it was before it ran

### Requirement: The flake is one component of timber's policy

`.config/timber.toml` SHALL declare the `[[component]]` `flake`, with the outputs `install.sh` and `versions.json` and the tag `prefix` `v`, and beside it the library's, `policies`, and no other. timber's publish SHALL name each version of the flake from this component, from the commits since its newest release tag that touch its paths (`boomdrives-version-is-git-cliffs-from-its-conventional-commits`).

#### Scenario: The component

- **WHEN** the nix project's test reads `.config/timber.toml` as TOML
- **THEN** it holds the `[[component]]` named `flake`, whose `outputs` are `install.sh` and `versions.json` and whose `prefix` is `v`, and beside it only the `[[component]]` named `policies`

#### Scenario: A second component

- **WHEN** a copy of the policy also declares a `[[component]]` named `runner`, beside `flake` and `policies`
- **THEN** the nix project's publish case names `runner`

#### Scenario: A component with no versions.json

- **WHEN** a copy of the policy gives the component `flake` the outputs `["install.sh"]`
- **THEN** the nix project's publish case names `outputs` and `versions.json`

### Requirement: The component's paths are every path but the site's

The flake's paths SHALL hold every tracked file but the site's, under `site/` and `site-address/` and `.github/workflows/pages.yml`, and the library's, under `policies/`. The library's paths SHALL hold the files under `policies/`, and `cliff.toml`'s `exclude_paths` the site's. Each tracked file SHALL be held by exactly one of the three, and `root:component` SHALL fail naming each file that none or two hold.

#### Scenario: The tree

- **WHEN** `root:component` runs on the tree
- **THEN** it passes

#### Scenario: A file outside the component

- **WHEN** `check-component.sh` runs on a copy of the tree that tracks a new file `notes.txt` at its root, which no path of the component holds
- **THEN** it fails, naming `notes.txt`

#### Scenario: The site in the component

- **WHEN** `check-component.sh` runs on a copy of the tree whose component's paths also hold `site/**`
- **THEN** it fails, naming a file under `site/`

#### Scenario: A workflow of the runner's

- **WHEN** `check-component.sh` runs on a copy of the tree that tracks a new workflow `.github/workflows/audit.yml`, which no path of the component holds
- **THEN** it fails, naming `.github/workflows/audit.yml`

#### Scenario: The library in the flake

- **WHEN** `check-component.sh` runs on a copy of the tree whose component `flake`'s paths also hold `policies/**`
- **THEN** it fails, naming a file under `policies/`

#### Scenario: The library with no paths of its own

- **WHEN** `check-component.sh` runs on a copy of the tree whose `.config/timber.toml` declares no component `policies`
- **THEN** it fails, naming a file under `policies/`

### Requirement: timber's policy keeps the flake's bump

The policy's `[version]` SHALL set `features_always_bump_minor` to true and `breaking_always_bump_major` to false, the bump that `cliff.toml`'s `[bump]` gave before timber's publish named the versions. So a feature bumps the minor version, and while the major version is 0, a breaking change bumps the minor version too. `cliff.toml` SHALL hold no `[bump]`.

#### Scenario: The bump

- **WHEN** the nix project's test reads `.config/timber.toml` as TOML
- **THEN** its `[version]` gives `features_always_bump_minor` true and `breaking_always_bump_major` false

#### Scenario: A breaking change that makes 1.0.0

- **WHEN** a copy of the policy gives `breaking_always_bump_major` true
- **THEN** the nix project's publish case names `breaking_always_bump_major`

### Requirement: A version of the flake counts on main's provenance

The policy SHALL name the signer `main`, the identity of `.github/workflows/publish.yml` on `refs/heads/main`, with the kinds `provenance` and `promotion` alone. Its `[acceptance]` SHALL require a provenance that `main` signed, and nothing else (`timber-signs-in-a-ci-job-by-its-workflow-identity`).

#### Scenario: The signer and the acceptance

- **WHEN** the nix project's test reads `.config/timber.toml` as TOML
- **THEN** `[signers.main]` gives the workflow `https://github.com/boomdrivedev/boomdrive/.github/workflows/publish.yml@refs/heads/main` and the kinds `provenance` and `promotion`, and `[acceptance]` requires the kind `provenance` signed by `main` alone

#### Scenario: A signer of another workflow

- **WHEN** a copy of the policy gives `[signers.main]` the workflow `https://github.com/boomdrivedev/boomdrive/.github/workflows/cache.yml@refs/heads/main`
- **THEN** the nix project's publish case names `signers.main`

### Requirement: Main's publish job publishes and follows each landing

On each push to `main`, the job `publish` SHALL run `nix/publish.sh`: `timber publish` on the pushed commit, then `timber follow --component <name>` with each version the publish named. It SHALL be the only job granted `id-token: write`, and its runs SHALL go one at a time, none cancelled (`mains-ci-job-runs-timber-follow-after-its-publish`).

#### Scenario: The publish job

- **WHEN** the nix project's test reads `.github/workflows/publish.yml` and `nix/publish.sh`
- **THEN** it runs on a push to `main` alone, and its job `publish` reads no trailer of the head, runs no step under an `if`, runs `nix/publish.sh`, which runs `timber publish "$GITHUB_SHA"` and after it `timber follow --component` with each component's name and the version the publish named of it, is granted `contents: write`, `id-token: write` and `packages: write`, and is in a concurrency group with `cancel-in-progress: false`

#### Scenario: A second job with the identity token

- **WHEN** the nix project's test reads `.github/workflows/publish.yml`
- **THEN** no job but `publish` is granted `id-token: write`

#### Scenario: A follow that names no component

- **WHEN** a copy of `nix/publish.sh` runs `timber follow "$version"` with no `--component`
- **THEN** the nix project's publish case names `timber follow` and `--component`

### Requirement: Each published version is followed, whatever another component answered

The step `publish` SHALL follow each version that the publish named, in its answer's order, whatever the publish answered of another component and whatever an earlier follow answered (`every-merge-and-each-deploy-runs-one-timber-workflow@95969dc919b8`).

#### Scenario: The flake published and the library refused

- **WHEN** `nix/publish.sh` runs on timber's answer of run 51117484809, which published the flake's 0.66.2 and refused the library, exiting 1
- **THEN** it follows the flake's 0.66.2 alone, gives the tag `v0.66.2`, prints timber's whole answer and ends with 1

#### Scenario: The flake unreadable and the library published

- **WHEN** `nix/publish.sh` runs on timber's answer of run 51110062046, whose flake is unreadable and which published the library's 0.1.1-pre.4, exiting 3
- **THEN** it follows the library's 0.1.1-pre.4 alone, gives no tag, prints timber's whole answer and ends with 3

#### Scenario: A follow that fails

- **WHEN** the publish named a version of the flake and one of the library, and the follow of either fails
- **THEN** `nix/publish.sh` runs the follow of the other too, and ends with the failed follow's exit code

### Requirement: The publish ends red where any part of it failed

The step `publish` SHALL print timber's whole answer. It SHALL end red where a component was refused or unreadable or a follow failed: with the publish's exit code where that is not 0, else with the first failed follow's, else with 1. An answer that is not one JSON document SHALL be followed by nothing and SHALL end the step red.

#### Scenario: A refused component under an exit code of 0

- **WHEN** timber's answer refuses the library and timber exits 0
- **THEN** `nix/publish.sh` follows the flake's version and ends with 1

#### Scenario: An answer that is no JSON

- **WHEN** timber prints nothing, words, a part of an answer or two answers
- **THEN** `nix/publish.sh` follows nothing, gives no tag, and ends with timber's exit code, or with 1 where that is 0

### Requirement: The publish runs a timber of its own

The job `publish` SHALL run the timber of the flake's input `timber-publish`, read by the lock, and never the set's, `.#timber`. The input SHALL be the file `timber-x86_64-linux.tar.gz` of one of timber's releases, taken with `flake = false`, so `flake.lock` holds its hash. That timber SHALL wait 30 seconds for the signing log, so a slow log does not end the publish.

#### Scenario: The publish's timber

- **WHEN** the nix project's test reads `flake.nix`, `flake.lock` and the step `publish`'s `nix/publish.sh`
- **THEN** `timber-publish` is `timber-x86_64-linux.tar.gz` of a release of timber's, is no flake and is locked by its hash, and the step reads its folder by the lock and runs the timber in it for the publish and each follow

#### Scenario: The publish by the set's timber

- **WHEN** a copy of `nix/publish.sh` runs `nix run .#timber`
- **THEN** the nix project's publish case names `.#timber`

### Requirement: A host takes nothing of the publish's timber

Nothing that a host takes SHALL name the input `timber-publish`: no package of the flake, no list of its store paths, and not `versions.json`, whose timber is the one that the set's lock pins.

#### Scenario: The input taken away

- **WHEN** the flake's outputs are made with the input `timber-publish` taken away
- **THEN** each system's packages and `lib.versionsJson` are the same as with it

### Requirement: The publish caches each release

Where timber's publish names a release of the flake, a version with no prerelease part, and its follow passes, the job `publish` SHALL give the tag `v<version>`, and the workflow `publish` SHALL call the workflow `cache` with it, though the job ended red for another component. For a prerelease of the flake, no version of it, or a follow of it that failed, the job SHALL give no tag, and nothing SHALL call `cache` (`the-set-reaches-a-host-from-the-familys-cache`).

#### Scenario: The call

- **WHEN** the nix project's test reads `.github/workflows/publish.yml`
- **THEN** its job `cache` needs `publish`, runs wherever `publish` gives a tag and the run was not cancelled, by an `if` of `!cancelled()` and the tag, since `needs` alone skips it where `publish` failed, uses `./.github/workflows/cache.yml` and gives it that tag

#### Scenario: A prerelease

- **WHEN** `nix/publish.sh` runs on an answer that published the flake's `0.66.3-pre.1`
- **THEN** it follows that version and gives no tag

#### Scenario: The flake's version alone

- **WHEN** `nix/publish.sh` runs on an answer whose first component is the library, and on one whose flake is unchanged
- **THEN** it gives the tag of the version named of the component `flake` in the first, and no tag in the second

#### Scenario: A follow of the flake that failed

- **WHEN** the publish named a release of the flake and its follow fails
- **THEN** `nix/publish.sh` gives no tag, and ends red

### Requirement: Each output of the flake is a file that its moon task makes

The component `flake` SHALL pack each of its outputs with timber's `file` projection, as its own bytes. `.config/timber.toml` SHALL name the moon task that makes each output: `root:release-install` for `install.sh` and `nix:release-versions` for `versions.json`, and no other task (`each-release-names-each-tools-version-range@d6e9b494e965`).

#### Scenario: The outputs' projections and tasks

- **WHEN** the nix project's test reads `.config/timber.toml` as TOML
- **THEN** the component `flake`'s `projections` give `file` for `install.sh` and for `versions.json`, `[build.outputs."install.sh"]` gives the task `root:release-install`, and `[build.outputs."versions.json"]` gives the task `nix:release-versions`

#### Scenario: An output with no task

- **WHEN** a copy of the policy names no `[build.outputs."versions.json"]`
- **THEN** the nix project's publish case names `versions.json` and `nix:release-versions`

#### Scenario: An output of another projection

- **WHEN** a copy of the policy gives `install.sh` the projection `npm`
- **THEN** the nix project's publish case names `install.sh` and `npm`

### Requirement: The release's install.sh is the tree's

`root:release-install` SHALL copy the tree's `install.sh`, unchanged, to `dist/install.sh`, its one declared output, and read only `install.sh`. So the `install.sh` that a release attaches holds the bytes that `root:install` tested, and names no version.

#### Scenario: The task

- **WHEN** the nix project's test reads `moon.yml`
- **THEN** the task `release-install` copies `install.sh` to `dist/install.sh`, declares `dist/install.sh` as its one output and `install.sh` as its one input, and carries no layer's tag

### Requirement: The release's versions.json is the flake's

`nix:release-versions` SHALL write the text of the flake's `lib.versionsJson`, unchanged, to `dist/versions.json`, its one declared output. So each release's `versions.json` lists each tool of the set, its version and its range, as the flake that the release tags gives them (`each-release-names-each-tools-version-range@d6e9b494e965`).

#### Scenario: The task

- **WHEN** the nix project's test reads `nix/moon.yml`
- **THEN** the task `release-versions` writes `lib.versionsJson` of the workspace's flake to `dist/versions.json`, declares `dist/versions.json` as its one output, reads the flake's files, and carries no layer's tag

### Requirement: git ignores what the output tasks write

`.gitignore` SHALL ignore `/dist`, where the output tasks write, and `root:format`'s inputs SHALL leave it out, so no commit holds a file that a task made and no check hashes one.

#### Scenario: The ignored folder

- **WHEN** the nix project's test reads `.gitignore` and `moon.yml`
- **THEN** `.gitignore` holds the line `/dist`, and the task `format` gives `!/dist/**/*` among its inputs

### Requirement: The publish job runs moon at the tree's pin

The job `publish` of `.github/workflows/publish.yml` SHALL install proto, and then moon at the version that `.prototools` pins, before the step that runs `timber publish`, so timber's publish runs each output's task with the moon that the tree pins (`tools-at-their-pinned-versions`). It SHALL name no version of moon of its own.

#### Scenario: The publish job's moon

- **WHEN** the nix project's test reads `.github/workflows/publish.yml`
- **THEN** a step of the job `publish` before the step that runs `timber publish` installs moon from `.prototools`, and no line of the workflow names a version of moon

#### Scenario: moon after the publish

- **WHEN** a copy of the workflow installs moon in a step after the step that runs `timber publish`
- **THEN** the nix project's publish case names moon and the step that runs `timber publish`

### Requirement: Main's publish job reaches GitHub's registry by its own token

The job `publish` SHALL be the only job granted `packages: write`. Before the publish, it SHALL log in to `ghcr.io` by `docker login` with its own `GITHUB_TOKEN`, which timber's registry profile reads from Docker's configuration at use, since its forge identity token reaches the drive's timber store alone (`timber-keeps-no-credential@450181b543cb`; `a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity@d49745a67d91`).

#### Scenario: The registry's login

- **WHEN** the nix project's test reads `.github/workflows/publish.yml`
- **THEN** the job `publish` has a step `login`, before its step `publish`, that runs at each push, is given `GITHUB_TOKEN` from `github.token`, and runs `docker login ghcr.io --username "$GITHUB_ACTOR" --password-stdin` with that token on standard input, and no job but `publish` is granted `packages: write`

### Requirement: The policy library is a component of timber's policy

`.config/timber.toml` SHALL declare the `[[component]]` `policies`, over the paths `["policies/**"]`, with the tag `prefix` `policies-v` and the one output `recommended.toml`, packed by timber's `file` projection and made by the moon task `policies:release-recommended`. So each landing that changes the library is a version of the library, tagged `policies-v<version>` (`a-policy-is-a-released-file-that-a-repository-extends@1bcc7cb6406b`).

#### Scenario: The library's component

- **WHEN** the nix project's test reads `.config/timber.toml` as TOML
- **THEN** it holds a `[[component]]` named `policies`, whose `paths` are `policies/**`, whose `prefix` is `policies-v`, whose `outputs` are `recommended.toml` and whose `projections` give `file` for it, and `[build.outputs."recommended.toml"]` gives the task `policies:release-recommended`

#### Scenario: The library under the flake's prefix

- **WHEN** a copy of the policy gives the component `policies` the prefix `v`
- **THEN** the nix project's publish case names `policies` and `prefix`

### Requirement: The library's release carries the recommended policy as it is

`policies:release-recommended` SHALL copy `policies/recommended.toml`, unchanged, to `dist/recommended.toml`, its one declared output, and read only `policies/recommended.toml`. It SHALL carry no layer's tag. So the policy that a release carries holds the bytes that `policies:typecheck` read, and names no version of the library.

#### Scenario: The task

- **WHEN** the nix project's test reads `policies/moon.yml`
- **THEN** the task `release-recommended` copies `policies/recommended.toml` to `dist/recommended.toml`, declares `/dist/recommended.toml` as its one output and `/policies/recommended.toml` as its one input, and carries no layer's tag

### Requirement: A library version's notes hold the groups alone

`git cliff --unreleased --tag policies-v<version>`, under `cliff.toml`, SHALL print git-cliff's groups of the commits, headed by the tag, as for a version of the flake, and SHALL hold no section `Moving a host` and no section `Tools`, which are the flake's.

#### Scenario: A library version's notes

- **WHEN** the newest release tag is `v0.1.0`, followed by `feat(policies): a gate`, and `git cliff --unreleased --tag policies-v0.2.0` runs under `cliff.toml`
- **THEN** the notes are headed `policies-v0.2.0`, hold `**policies**: A gate` under Features, and hold no section `Moving a host` and no section `Tools`

### Requirement: The publish passes the cache its service account's token by name

The workflow `publish`'s call of the workflow `cache` SHALL pass the service account's token, `OP_SERVICE_ACCOUNT_TOKEN`, by name, and no other secret: a called workflow gets no secret that its caller does not pass, the environment `cachix`'s among them, and `secrets: inherit` would pass every secret the repository holds (binary-cache).

#### Scenario: The token passed by name

- **WHEN** the nix project's test reads `.github/workflows/publish.yml`
- **THEN** its job `cache` passes `OP_SERVICE_ACCOUNT_TOKEN: ${{ secrets.OP_SERVICE_ACCOUNT_TOKEN }}` under `secrets`, and no other secret, and no job of the workflow passes `secrets: inherit`

### Requirement: timber judges whether sluice landed the head

The job `publish` SHALL read no trailer of the head and run no step under an `if`: timber refuses a head that sluice did not land, and a landing beside the chain is a landing. Such a refusal names no version, so the step `publish` SHALL follow nothing, give no tag and end with timber's exit code (`publish-refuses-a-revision-that-has-not-landed`; `a-landing-beside-names-its-own-verdict-passed-with-nothing-run`).

#### Scenario: A publish job that reads sluice's trailer

- **WHEN** a copy of the job `publish` has a step that reads the head's `Sluice-Tested` trailer
- **THEN** the nix project's publish case names `Sluice-Tested`

#### Scenario: A publish step under an if

- **WHEN** a copy of the job `publish` runs its step `publish` under an `if`
- **THEN** the nix project's publish case names `if:`

#### Scenario: A head that sluice did not land

- **WHEN** `nix/publish.sh` runs on timber's refusal of a head that did not land, `not_landed`, exiting 1
- **THEN** it prints timber's whole answer, follows nothing, gives no tag and ends with 1
