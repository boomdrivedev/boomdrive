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

No workflow line of the tree SHALL run `git commit`, `git tag`, `git push` or `gh release`. Only timber's publish, which the workflow `timber` runs, SHALL name and tag a version of the set (`a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it`).

#### Scenario: The tree's workflows

- **WHEN** the workflows under `.github/workflows/` are read
- **THEN** none makes a commit, a tag or a release, or pushes, and the tree holds no `release.sh` and no `set-version.sh`

### Requirement: cliff.toml names no output and no bump

`cliff.toml` SHALL name no `output` under `[changelog]`, so Boomdrive takes no release commit and keeps no changelog file (`a-release-commit-is-an-option-that-writes-only-git-cliffs-outputs`). It SHALL hold no `[bump]`, since timber's version rule gives the bump.

#### Scenario: The tree's cliff.toml

- **WHEN** `cliff.toml` is read
- **THEN** it names no `output` and holds no `[bump]`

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

`.config/timber.toml` SHALL declare the `[[component]]` `flake`, with the outputs `install.sh` and `versions.json` and the tag `prefix` `v`, and beside it the `[[component]]`s `site` (`site`) and `aws-codebuild` alone. timber's publish SHALL name each version of the flake from this component, from the commits since its newest release tag that touch its paths (`boomdrives-version-is-git-cliffs-from-its-conventional-commits`).

#### Scenario: The component

- **WHEN** the nix project's test reads `.config/timber.toml` as TOML
- **THEN** it holds the `[[component]]` named `flake`, whose `outputs` are `install.sh` and `versions.json` and whose `prefix` is `v`, and no other `[[component]]` but `site` and `aws-codebuild`

#### Scenario: A second component

- **WHEN** a copy of the policy also declares a `[[component]]` named `runner`, beside `flake`, `site` and `aws-codebuild`
- **THEN** the nix project's publish case names `runner`

#### Scenario: A component with no versions.json

- **WHEN** a copy of the policy gives the component `flake` the outputs `["install.sh"]`
- **THEN** the nix project's publish case names `outputs` and `versions.json`

### Requirement: The flake's paths are every path but the site's, the policy library's and the pool's template's

The flake's paths SHALL hold every tracked file but the site's, under `site/` and `site-address/` and `.github/workflows/pages.yml`, the policy library's, under `policies/`, and the pool's template's, under `templates/` and `.github/workflows/pool-images.yml`, which `cliff.toml`'s `exclude_paths` SHALL hold. Exactly one of the two SHALL hold each tracked file, and `root:component` SHALL fail naming each file that neither or both hold.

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

#### Scenario: The library in neither

- **WHEN** `check-component.sh` runs on a copy of the tree whose `cliff.toml`'s `exclude_paths` do not hold `policies/**`
- **THEN** it fails, naming a file under `policies/`

#### Scenario: The template in the flake

- **WHEN** `check-component.sh` runs on a copy of the tree whose component `flake`'s paths also hold `templates/**`
- **THEN** it fails, naming a file under `templates/`

#### Scenario: The images' workflow in neither

- **WHEN** `check-component.sh` runs on a copy of the tree whose `cliff.toml`'s `exclude_paths` do not hold `.github/workflows/pool-images.yml`
- **THEN** it fails, naming `.github/workflows/pool-images.yml`

### Requirement: timber's policy keeps the flake's bump

The policy's `[version]` SHALL set `features_always_bump_minor` to true and `breaking_always_bump_major` to false, the bump that `cliff.toml`'s `[bump]` gave before timber's publish named the versions. So a feature bumps the minor version, and while the major version is 0, a breaking change bumps the minor version too. `cliff.toml` SHALL hold no `[bump]`.

#### Scenario: The bump

- **WHEN** the nix project's test reads `.config/timber.toml` as TOML
- **THEN** its `[version]` gives `features_always_bump_minor` true and `breaking_always_bump_major` false

#### Scenario: A breaking change that makes 1.0.0

- **WHEN** a copy of the policy gives `breaking_always_bump_major` true
- **THEN** the nix project's publish case names `breaking_always_bump_major`

### Requirement: One bump holds for every component

The policy SHALL hold one `[version]` for the flake, the site and the pool's template, and no component SHALL have a bump of its own. So a breaking change of a component at 0.x makes its next minor version, and one of a component at 1.0.0 or later its next major version (`a-breaking-change-bumps-the-minor-version-while-the-major-is-0`).

#### Scenario: A breaking change of a 0.x component

- **WHEN** the newest version of the pool's template is `0.3.1`, and a breaking change of the template lands
- **THEN** timber's publish names the template's next version `0.4.0`

### Requirement: A version of the flake counts on main's provenance and the pool's verdicts

The policy SHALL name the signer `main`, `timber.yml`'s identity on `refs/heads/main`, for `provenance` and `promotion` alone, and the signer `forge`, `sluice.yml`'s, for the `verdict` of each task that makes an output of a component, and of no other. Its `[acceptance]`, one for every component, SHALL require a provenance that `main` signed and each of those verdicts from `forge`, and nothing else (`timber-signs-in-a-ci-job-by-its-workflow-identity`).

#### Scenario: The signer and the acceptance

- **WHEN** the nix project's test reads `.config/timber.toml` as TOML
- **THEN** `[signers.main]` gives the workflow `https://github.com/boomdrivedev/boomdrive/.github/workflows/timber.yml@refs/heads/main` and the kinds `provenance` and `promotion`, `[signers.forge]` gives the workflow `https://github.com/boomdrivedev/boomdrive/.github/workflows/sluice.yml@refs/heads/main`, the kind `verdict` and the five checks `root:release-install`, `nix:release-versions`, `aws-codebuild:release-pool`, `aws-codebuild:release-run-machine` and `site:archive`, and `[acceptance]` requires the kind `provenance` signed by `main` alone and the kind `verdict` of each check signed by `forge` alone

#### Scenario: A signer of another workflow

- **WHEN** a copy of the policy gives `[signers.main]` the workflow `https://github.com/boomdrivedev/boomdrive/.github/workflows/cache.yml@refs/heads/main`
- **THEN** the nix project's publish case names `signers.main`

#### Scenario: A version with no verdict of its files

- **WHEN** a copy of the policy's `[acceptance]` requires main's provenance alone
- **THEN** the nix project's publish case names `acceptance`

### Requirement: One timber workflow publishes and follows each landing

`.github/workflows/timber.yml` SHALL be as `timber init actions` writes it, with the line `registry`, which timber's action requires. It SHALL run on each push of `main`, which the action publishes and follows, and on each dispatch of the cloud. Its one job SHALL hold one step, `boomdrivedev/timber-action@v1`, and cancel no run in progress (`every-merge-and-each-deploy-runs-one-timber-workflow`; `mains-ci-job-runs-timber-follow-after-its-publish`).

#### Scenario: The timber workflow

- **WHEN** the nix project's test reads `.github/workflows/timber.yml`
- **THEN** it runs on a push to `main` alone and on `workflow_dispatch`, grants its jobs nothing by default, and its one job `timber` is granted `contents: write`, `deployments: write`, `id-token: write` and `packages: write` alone, is in a concurrency group with `cancel-in-progress: false`, and has as its one step timber's action with the registry and the drive of the repository's variables and the two lines of credentials

#### Scenario: A step beside timber's

- **WHEN** a copy of the job `timber` holds a second step, which runs a script
- **THEN** the nix project's publish case names the job's steps

### Requirement: The pool pushes a version's files to timber's store

The run job of `.github/workflows/sluice.yml` SHALL push what `root:release-install`, `nix:release-versions`, `aws-codebuild:release-pool`, `aws-codebuild:release-run-machine` and `site:archive` built to timber's store, by timber's push action, `boomdrivedev/timber-action/push@v1`. A publish takes each file from there, since `timber.yml`'s job has no Nix (merge-gate).

#### Scenario: The pool pushes the files

- **WHEN** the nix project's test reads `.github/workflows/sluice.yml`
- **THEN** its run job, granted `packages: write`, pushes from the checkout that the checks ran in, to the registry of the repository's variable

### Requirement: Each published release is cached

The workflow `cache` SHALL start at the end of each run of the workflow `timber` on `main`. Where a push started that run and the run passed, so that each version the publish named was followed, its job `release` SHALL give the tag `v<version>` at the run's head, and the cache SHALL be built from it. For a prerelease, no version, or a run that failed or was cancelled, it SHALL build nothing (`the-set-reaches-a-host-from-the-familys-cache`).

#### Scenario: The start

- **WHEN** the nix project's test reads `.github/workflows/cache.yml`
- **THEN** it starts at each completed run of `timber` on `main`, its job `release` runs by hand or where a push started that run and it passed, and gives the newest tag `v<x.y.z>` at the run's head, and each other job needs `release` and runs only where it gives one

### Requirement: Each output of the flake is a file that its moon task makes

The component `flake` SHALL pack each of its outputs with timber's `file` projection, as its own bytes. `.config/timber.toml` SHALL name the moon task that makes each output of the flake: `root:release-install` for `install.sh` and `nix:release-versions` for `versions.json` (`each-release-names-each-tools-version-range@d6e9b494e965`).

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

### Requirement: The notes of a version of the site name no host and no tool

The notes that `cliff.toml` renders for a tag that starts with `site-v` SHALL hold the groups of its commits, and neither the section `Moving a host` nor the section `Tools`, since a version of the site moves no host and holds no tool. The notes of a version of the flake, and those with no version, SHALL hold both sections.

#### Scenario: A version of the site

- **WHEN** the newest release tag is `v0.1.0`, followed by `fix(nix): a fix`, and `git cliff --unreleased --tag site-v0.1.1` runs under `cliff.toml`
- **THEN** the notes hold `**nix**: A fix` under Fixes, and hold no section `Moving a host` and no section `Tools`

#### Scenario: A version of the flake

- **WHEN** the same history is rendered by `git cliff --unreleased --tag v0.1.1`
- **THEN** the notes hold the sections `Moving a host` and `Tools`

### Requirement: A commit of the site, the policy library or the pool's template alone is in no notes of the flake

A commit that changes only the site's paths, `site/`, `site-address/` and `.github/workflows/pages.yml`, the policy library's, `policies/`, or the pool's template's, `templates/` and `.github/workflows/pool-images.yml`, SHALL be in no group of the flake's notes that `git cliff` makes under `cliff.toml`, whatever its type. A commit that changes one of those paths and any other path SHALL be in the notes as any commit is.

#### Scenario: A change to the site alone

- **WHEN** the newest release tag is `v0.1.0`, followed by `fix(nix): a fix` and by `feat(site): a page`, which changes only a file under `site/`, and `git cliff --unreleased --tag v0.1.1` runs under `cliff.toml`
- **THEN** the notes hold `**nix**: A fix` under Fixes, and nothing of the page

#### Scenario: A change to the site's address alone

- **WHEN** the newest release tag is `v0.1.0`, followed by `fix(nix): a fix` and by `feat(site-address): a record`, which changes only a file under `site-address/`, and `git cliff --unreleased --tag v0.1.1` runs under `cliff.toml`
- **THEN** the notes hold `**nix**: A fix` under Fixes, and nothing of the record

#### Scenario: A change to the policy library alone

- **WHEN** the newest release tag is `v0.1.0`, followed by `fix(nix): a fix` and by `feat(policies): a gate`, which changes only a file under `policies/`, and `git cliff --unreleased --tag v0.1.1` runs under `cliff.toml`
- **THEN** the notes hold `**nix**: A fix` under Fixes, and nothing of the gate

#### Scenario: A change to the site and the runner

- **WHEN** the newest release tag is `v0.1.0`, followed by `fix: both`, which changes a file under `site/` and a file outside it, and `git cliff --unreleased --tag v0.1.1` runs under `cliff.toml`
- **THEN** the notes hold `Both` under Fixes

#### Scenario: A change to the pool's template alone

- **WHEN** the newest release tag is `v0.1.0`, followed by `fix(nix): a fix` and by `feat(aws-codebuild): a door`, which changes only a file under `templates/`, and `git cliff --unreleased --tag v0.1.1` runs under `cliff.toml`
- **THEN** the notes hold `**nix**: A fix` under Fixes, and nothing of the door

#### Scenario: A change to the images' workflow alone

- **WHEN** the newest release tag is `v0.1.0`, followed by `fix(nix): a fix` and by `feat(aws-codebuild): a job`, which changes only `.github/workflows/pool-images.yml`, and `git cliff --unreleased --tag v0.1.1` runs under `cliff.toml`
- **THEN** the notes hold `**nix**: A fix` under Fixes, and nothing of the job

### Requirement: The pool's template is a component of its own

`.config/timber.toml` SHALL declare the `[[component]]` `aws-codebuild` with the paths `templates/aws-codebuild/**`, the tag `prefix` `aws-codebuild-v`, and the outputs `pool.yaml` and `run-machine.yaml`, each packed as a file of its own bytes. So a deploy tool includes the template at a fixed version, by that version's tag, and a landing that changes only the flake makes no version of the template.

#### Scenario: The component aws-codebuild

- **WHEN** the nix project's test reads `.config/timber.toml` as TOML
- **THEN** the component has those paths, that prefix and those outputs, its `projections` give `file` for each, `[build.outputs."pool.yaml"]` gives the task `aws-codebuild:release-pool`, and `[build.outputs."run-machine.yaml"]` gives `aws-codebuild:release-run-machine`

#### Scenario: The template under the flake's prefix

- **WHEN** a copy of the policy gives `aws-codebuild` the prefix `v`
- **THEN** the nix project's publish case names `aws-codebuild` and `prefix`

### Requirement: The template's files are the tree's

`aws-codebuild:release-pool` and `aws-codebuild:release-run-machine` SHALL each copy the tree's template of that name, unchanged, to `dist/`, as its one declared output, and read only that file. So a version holds the bytes that the project's checks read, and the file at the version's tag is the same.

#### Scenario: The tasks

- **WHEN** the nix project's test reads `templates/aws-codebuild/moon.yml`
- **THEN** each of the two tasks copies its template to `dist/`, declares that file as its one output and the template as its one input, and carries no layer's tag

### Requirement: A template version's notes hold the groups alone

The notes of a version tagged `aws-codebuild-v<version>` SHALL hold git-cliff's groups, and neither `Moving a host` nor `Tools`, which are the flake's.

#### Scenario: The notes of a template's version

- **WHEN** the newest release tag is `v0.1.0`, followed by `feat(aws-codebuild): a door`, which changes a file that no path leaves out, and `git cliff --unreleased --tag aws-codebuild-v0.2.0` runs under `cliff.toml`
- **THEN** the notes are headed `aws-codebuild-v0.2.0`, hold the door under Features, and hold no other section
