# Spec Delta

## ADDED Requirements

### Requirement: The notes of a version of the site name no host and no tool

The notes that `cliff.toml` renders for a tag that starts with `site-v` SHALL hold the groups of its commits, and neither the section `Moving a host` nor the section `Tools`, since a version of the site moves no host and holds no tool. The notes of a version of the flake, and those with no version, SHALL hold both sections.

#### Scenario: A version of the site

- **WHEN** the newest release tag is `v0.1.0`, followed by `fix(nix): a fix`, and `git cliff --unreleased --tag site-v0.1.1` runs under `cliff.toml`
- **THEN** the notes hold `**nix**: A fix` under Fixes, and hold no section `Moving a host` and no section `Tools`

#### Scenario: A version of the flake

- **WHEN** the same history is rendered by `git cliff --unreleased --tag v0.1.1`
- **THEN** the notes hold the sections `Moving a host` and `Tools`

### Requirement: A commit of the site or the policy library alone is in no notes of the flake

A commit that changes only the site's own path, `site/`, or the policy library's, `policies/`, SHALL be in no group of the flake's notes that `git cliff` makes under `cliff.toml`, whatever its type. A commit that changes one of those paths and any other path SHALL be in the notes as any commit is (core.48; record 0038).

#### Scenario: A change to the site alone

- **WHEN** the newest release tag is `v0.1.0`, followed by `fix(nix): a fix` and by `feat(site): a page`, which changes only a file under `site/`, and `git cliff --unreleased --tag v0.1.1` runs under `cliff.toml`
- **THEN** the notes hold `**nix**: A fix` under Fixes, and nothing of the page

#### Scenario: A change to the policy library alone

- **WHEN** the newest release tag is `v0.1.0`, followed by `fix(nix): a fix` and by `feat(policies): a gate`, which changes only a file under `policies/`, and `git cliff --unreleased --tag v0.1.1` runs under `cliff.toml`
- **THEN** the notes hold `**nix**: A fix` under Fixes, and nothing of the gate

#### Scenario: A change to the site and the runner

- **WHEN** the newest release tag is `v0.1.0`, followed by `fix: both`, which changes a file under `site/` and a file outside it, and `git cliff --unreleased --tag v0.1.1` runs under `cliff.toml`
- **THEN** the notes hold `Both` under Fixes

## MODIFIED Requirements

### Requirement: The flake is one component of timber's policy

`.config/timber.toml` SHALL declare the `[[component]]` `flake`, with the outputs `install.sh` and `versions.json` and the tag `prefix` `v`, and beside it the `[[component]]` `site` alone (`site`). timber's publish SHALL name each version of the flake from this component, from the commits since its newest release tag that touch its paths (`boomdrives-version-is-git-cliffs-from-its-conventional-commits`).

#### Scenario: The component

- **WHEN** the nix project's test reads `.config/timber.toml` as TOML
- **THEN** it holds the `[[component]]` named `flake`, whose `outputs` are `install.sh` and `versions.json` and whose `prefix` is `v`, and no other `[[component]]` but `site`

#### Scenario: A second component

- **WHEN** a copy of the policy also declares a `[[component]]` named `runner`, beside `flake` and `site`
- **THEN** the nix project's publish case names `runner`

#### Scenario: A component with no versions.json

- **WHEN** a copy of the policy gives the component `flake` the outputs `["install.sh"]`
- **THEN** the nix project's publish case names `outputs` and `versions.json`

### Requirement: The component's paths are every path but the site's and the policy library's

The flake's paths SHALL hold every tracked file but the site's, under `site/`, and the policy library's, under `policies/` (`the-policy-library-is-the-core-plugin-boomdrive-in-a-repository-of-its-own`), which `cliff.toml`'s `exclude_paths` SHALL hold. Exactly one of the two SHALL hold each tracked file, and `root:component` SHALL fail naming each file that neither or both hold.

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

### Requirement: A version of the flake counts on main's provenance and the pool's verdicts

The policy SHALL name the signer `main`, `timber.yml`'s identity on `refs/heads/main`, for `provenance` and `promotion` alone, and the signer `forge`, `sluice.yml`'s, for the `verdict` of `root:release-install`, `nix:release-versions` and `site:archive` alone. Its `[acceptance]` SHALL require a provenance that `main` signed and the three verdicts from `forge`, and nothing else (`timber-signs-in-a-ci-job-by-its-workflow-identity`).

#### Scenario: The signer and the acceptance

- **WHEN** the nix project's test reads `.config/timber.toml` as TOML
- **THEN** `[signers.main]` gives the workflow `https://github.com/boomdrivedev/boomdrive/.github/workflows/timber.yml@refs/heads/main` and the kinds `provenance` and `promotion`, `[signers.forge]` gives the workflow `https://github.com/boomdrivedev/boomdrive/.github/workflows/sluice.yml@refs/heads/main`, the kind `verdict` and the three checks, and `[acceptance]` requires the kind `provenance` signed by `main` alone and the kind `verdict` of each check signed by `forge` alone

#### Scenario: A signer of another workflow

- **WHEN** a copy of the policy gives `[signers.main]` the workflow `https://github.com/boomdrivedev/boomdrive/.github/workflows/cache.yml@refs/heads/main`
- **THEN** the nix project's publish case names `signers.main`

#### Scenario: A version with no verdict of its files

- **WHEN** a copy of the policy's `[acceptance]` requires main's provenance alone
- **THEN** the nix project's publish case names `acceptance`

### Requirement: The pool pushes a version's files to timber's store

The run job of `.github/workflows/sluice.yml` SHALL push what `root:release-install`, `nix:release-versions` and `site:archive` built to timber's store, by timber's push action, `boomdrivedev/timber-action/push@v1`. A publish takes each file from there, since `timber.yml`'s job has no Nix (merge-gate).

#### Scenario: The pool pushes the files

- **WHEN** the nix project's test reads `.github/workflows/sluice.yml`
- **THEN** its run job, granted `packages: write`, pushes from the checkout that the checks ran in, to the registry of the repository's variable

### Requirement: Each output of the flake is a file that its moon task makes

The component `flake` SHALL pack each of its outputs with timber's `file` projection, as its own bytes. `.config/timber.toml` SHALL name the moon task that makes each output: `root:release-install` for `install.sh` and `nix:release-versions` for `versions.json`. The one other task it names is the site's, `site:archive` (`each-release-names-each-tools-version-range@d6e9b494e965`).

#### Scenario: The outputs' projections and tasks

- **WHEN** the nix project's test reads `.config/timber.toml` as TOML
- **THEN** the component `flake`'s `projections` give `file` for `install.sh` and for `versions.json`, `[build.outputs."install.sh"]` gives the task `root:release-install`, and `[build.outputs."versions.json"]` gives the task `nix:release-versions`

#### Scenario: An output with no task

- **WHEN** a copy of the policy names no `[build.outputs."versions.json"]`
- **THEN** the nix project's publish case names `versions.json` and `nix:release-versions`

#### Scenario: An output of another projection

- **WHEN** a copy of the policy gives `install.sh` the projection `npm`
- **THEN** the nix project's publish case names `install.sh` and `npm`

## REMOVED Requirements

### Requirement: A commit that changes only the site or the policy library is in no notes

**Reason**: The site's paths are `site/` alone once `site-address/` and the workflow `pages` are gone, and the notes that leave its commits out are the flake's.

**Migration**: "A commit of the site or the policy library alone is in no notes of the flake", with every scenario but the one of `site-address/`.
