## MODIFIED Requirements

### Requirement: The static tasks are each project's format, lint and type check

The tasks tagged `check-static` SHALL be each crate's `format`, `lint` and `typecheck`; `nix:format`, `nix:lint` and `nix:typecheck`, an evaluation that builds nothing; `root:format`, `root:workflow` and `root:licenses`; `site:check` and `site:workflow`; `site-address:format`, `site-address:lint` and `site-address:typecheck`; and `models:typecheck`, and no other. Each SHALL keep its layer's tag, `check-fast`, so agents and people run every layer by hand.

#### Scenario: The static tasks

- **WHEN** the `moon.yml` of each project `.moon/workspace.yml` lists is read
- **THEN** the tasks tagged `check-static` are exactly the ones this requirement names, each also tagged `check-fast`, and no task that runs a test or a build is among them
