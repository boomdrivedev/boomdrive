## MODIFIED Requirements

### Requirement: The static tasks are each project's format, lint and type check

The tasks tagged `check-static` SHALL be each crate's, `policies`' and `examples`' `format`, `lint` and `typecheck`; `nix:format`, `nix:lint` and `nix:typecheck`, an evaluation that builds nothing; `root:format`, `root:licenses` and `root:commits`; `site:check` and `site:workflow`; `site-address:format`, `site-address:lint` and `site-address:typecheck`; `models:typecheck`; and `boomdrive:count`, and no other. Each but `boomdrive:count` SHALL keep its layer's tag, `check-fast`.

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
