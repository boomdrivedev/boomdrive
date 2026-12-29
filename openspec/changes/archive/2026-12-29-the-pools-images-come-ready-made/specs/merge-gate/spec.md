# Spec Delta

## MODIFIED Requirements

### Requirement: The static tasks are each project's format, lint and type check

The tasks tagged `check-static` SHALL be each crate's `format` and `lint`; `policies`', `examples`', `site-address`'s and `nix`'s `format`, `lint` and `typecheck`; `aws-codebuild`'s `format`, `lint`, `typecheck`, `templates`, `security`, `size` and `workflow`; `root:format`, `root:licenses`, `root:commits` and `root:workflow`; `site:check` and `site:workflow`; `models:typecheck`; and `boomdrive:count`, and no other. Each but the count SHALL carry `check-fast` too.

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
- **THEN** `aws-codebuild:format`, `aws-codebuild:lint`, `aws-codebuild:typecheck`, `aws-codebuild:templates`, `aws-codebuild:security`, `aws-codebuild:size` and `aws-codebuild:workflow` are tagged `check-static` and `check-fast`, and `aws-codebuild:test` is tagged `check-fast` alone
