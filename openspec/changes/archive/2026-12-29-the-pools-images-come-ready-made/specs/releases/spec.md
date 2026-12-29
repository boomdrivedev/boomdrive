# Spec Delta

## MODIFIED Requirements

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
