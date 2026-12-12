# merge-gate Specification

## Purpose
The gate sluice holds each candidate to as it lands on `main` or into a bolt: which tasks each branch of boomdrive's `.config/sluice.toml` requires, and which tasks carry the moon tag `check-static`, so no test and no build runs in a gate and agents and people run every layer by hand (the user, 2026-12-03).

## Requirements

### Requirement: Every branch's gate requires check-static alone

boomdrive's `.config/sluice.toml` SHALL require `#check-static` alone of every branch it names, for the projects a candidate affects, so no test, and no cargo, nix or site build, runs in any gate (the user, 2026-12-03).

#### Scenario: boomdrive's policy

- **WHEN** `.config/sluice.toml` is read
- **THEN** `[branches."bolt/*"]` and `[branches.main]`, and each other branch it names, require `#check-static` and nothing else

### Requirement: The static tasks are each project's format, lint and type check

The tasks tagged `check-static` SHALL be each crate's `format`, `lint` and `typecheck`; `nix:format`, `nix:lint` and `nix:typecheck`, an evaluation that builds nothing; `root:format`, `root:workflow` and `root:licenses`; `site:check` and `site:workflow`; `site-address:format`, `site-address:lint` and `site-address:typecheck`; and `models:typecheck`, and no other. Each SHALL keep its layer's tag, `check-fast`, so agents and people run every layer by hand.

#### Scenario: The static tasks

- **WHEN** the `moon.yml` of each project `.moon/workspace.yml` lists is read
- **THEN** the tasks tagged `check-static` are exactly the ones this requirement names, each also tagged `check-fast`, and no task that runs a test or a build is among them
