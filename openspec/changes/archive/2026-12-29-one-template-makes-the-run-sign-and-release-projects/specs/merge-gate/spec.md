# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: The flake's two files are off in every list, with their reason beside them`
- TO: `### Requirement: The files of the flake and of the pool's template are off in every list, with their reason beside them`

## MODIFIED Requirements

### Requirement: Every branch's gate requires the layers, the flake's lists and the site's file

boomdrive's `.config/sluice.toml` SHALL require `#check-static`, `#check-fast`, `#check-openspec`, `nix:set-lists` and `site:archive` of every branch it names, for the projects a candidate affects (the person, 2026-12-18). Beside them it SHALL require all four tasks that make the files of the flake and of the pool's template, or none of the four, and nothing else. Each branch SHALL require the same (`a-bolts-merge-builds-the-same-files-as-a-merge-into-main`).

#### Scenario: boomdrive's policy

- **WHEN** the boomdrive crate's rules test reads `.config/sluice.toml`
- **THEN** `[branches."bolt/*"]` and `[branches.main]`, and each other branch it names, require those five checks and either all of `root:release-install`, `nix:release-versions`, `aws-codebuild:release-pool` and `aws-codebuild:release-run-machine` or none of them, the same on each branch, and nothing else

#### Scenario: One file's task alone

- **WHEN** the rules test reads a copy of the policy whose branches require `root:release-install` beside the five checks, and none of the other three tasks
- **THEN** it fails, naming the branch

### Requirement: The files of the flake and of the pool's template are off in every list, with their reason beside them

Each branch's list in `.config/sluice.toml` SHALL hold `root:release-install`, `nix:release-versions`, `aws-codebuild:release-pool` and `aws-codebuild:release-run-machine` as comments alone, with the reason: since 28 December 2026, GitHub's jobs can't fetch moon's and proto's plugins at their old address. The four come back together, once a sluice that gives the new address runs in those jobs.

#### Scenario: The flake's two files

- **WHEN** a person reads a branch's list in `.config/sluice.toml`
- **THEN** the flake's two tasks stand in it as comments, under the reason they are off and what brings them back

#### Scenario: The template's two files

- **WHEN** a person reads a branch's list in `.config/sluice.toml`
- **THEN** the template's two tasks stand in it as comments, beside the flake's two and under the same reason

### Requirement: The pool runs the checks that make a version's files, and the hosts run every other

`[pools.forge]`, sluice's one pool, on GitHub, SHALL name the setup `nix` and then `proto`, since `versions.json` reads the versions of ghostty, secretspec and rex from the flake, and no pin of `.prototools` gives them (`a-github-hosted-job-gets-nix-only-from-a-setup-its-policy-names`). Each task that makes a version's file, the flake's two, the template's two and `site:archive`, SHALL run in the pool alone, and every other check on the hosts alone.

#### Scenario: Where each check runs

- **WHEN** the boomdrive crate's rules test reads `.config/sluice.toml`
- **THEN** it names one pool, `forge`, whose workflow is `.github/workflows/sluice.yml`, whose one system is `linux-x64` and whose setup is `["nix", "proto"]`, `[place]` gives `forge` for the five tasks that make a version's files and `hosts` for each other check, and each branch's checks are of `macos-arm64` but for those five, which its `systems_for` puts on `linux-x64`

### Requirement: The static tasks are each project's format, lint and type check

The tasks tagged `check-static` SHALL be each crate's `format` and `lint`; `policies`', `examples`', `site-address`'s and `nix`'s `format`, `lint` and `typecheck`; `aws-codebuild`'s `format`, `lint`, `typecheck`, `templates` and `security`; `root:format`, `root:licenses`, `root:commits` and `root:workflow`; `site:check` and `site:workflow`; `models:typecheck`; and `boomdrive:count`, and no other. Each but the count SHALL carry `check-fast` too.

#### Scenario: A crate's lint is its type check

- **WHEN** the boomdrive crate's rules test reads each crate's `moon.yml`
- **THEN** its `lint` runs Clippy over every target and every feature, with each warning an error, and no task of it runs `cargo check` (`one-task-per-check`)

#### Scenario: The static tasks

- **WHEN** the `moon.yml` of each project `.moon/workspace.yml` lists is read
- **THEN** the tasks tagged `check-static` are exactly the ones this requirement names, each but `boomdrive:count` also tagged `check-fast`, and no task among them but `boomdrive:count` runs a test or a build

#### Scenario: The gate holds the commits to the convention

- **WHEN** the root project's `moon.yml` is read
- **THEN** `root:commits` is tagged `check-static` and `check-fast`, so every branch's gate runs it for each candidate, and a candidate that holds a commit `Add a feature` since the newest release tag fails it (`boomdrives-version-is-git-cliffs-from-its-conventional-commits`)

#### Scenario: The library's static tasks

- **WHEN** the boomdrive crate's rules test reads `policies/moon.yml`
- **THEN** `policies:format`, `policies:lint` and `policies:typecheck` are tagged `check-static` and `check-fast`, and `policies:test` is tagged `check-fast` alone

#### Scenario: The example's static tasks

- **WHEN** the boomdrive crate's rules test reads `examples/moon.yml`
- **THEN** `examples:format`, `examples:lint` and `examples:typecheck` are tagged `check-static` and `check-fast`, and `examples:test`, which signs nothing, is tagged `check-fast` alone

#### Scenario: The template's static tasks

- **WHEN** the boomdrive crate's rules test reads `templates/aws-codebuild/moon.yml`
- **THEN** `aws-codebuild:format`, `aws-codebuild:lint`, `aws-codebuild:typecheck`, `aws-codebuild:templates` and `aws-codebuild:security` are tagged `check-static` and `check-fast`, and `aws-codebuild:test` is tagged `check-fast` alone
