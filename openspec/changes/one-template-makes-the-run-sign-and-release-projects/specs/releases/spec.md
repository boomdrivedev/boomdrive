# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: A commit of the site or the policy library alone is in no notes of the flake`
- TO: `### Requirement: A commit of the site, the policy library or the pool's template alone is in no notes of the flake`
- FROM: `### Requirement: The component's paths are every path but the site's and the policy library's`
- TO: `### Requirement: The flake's paths are every path but the site's, the policy library's and the pool's template's`

## MODIFIED Requirements

### Requirement: A commit of the site, the policy library or the pool's template alone is in no notes of the flake

A commit that changes only the site's paths, `site/`, `site-address/` and `.github/workflows/pages.yml`, the policy library's, `policies/`, or the pool's template's, `templates/`, SHALL be in no group of the flake's notes that `git cliff` makes under `cliff.toml`, whatever its type. A commit that changes one of those paths and any other path SHALL be in the notes as any commit is.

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

The flake's paths SHALL hold every tracked file but the site's, under `site/` and `site-address/` and `.github/workflows/pages.yml`, the policy library's, under `policies/`, and the pool's template's, under `templates/`, which `cliff.toml`'s `exclude_paths` SHALL hold. Exactly one of the two SHALL hold each tracked file, and `root:component` SHALL fail naming each file that neither or both hold.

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

### Requirement: The pool pushes a version's files to timber's store

The run job of `.github/workflows/sluice.yml` SHALL push what `root:release-install`, `nix:release-versions`, `aws-codebuild:release-pool`, `aws-codebuild:release-run-machine` and `site:archive` built to timber's store, by timber's push action, `boomdrivedev/timber-action/push@v1`. A publish takes each file from there, since `timber.yml`'s job has no Nix (merge-gate).

#### Scenario: The pool pushes the files

- **WHEN** the nix project's test reads `.github/workflows/sluice.yml`
- **THEN** its run job, granted `packages: write`, pushes from the checkout that the checks ran in, to the registry of the repository's variable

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

## ADDED Requirements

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
