## RENAMED Requirements

- FROM: `### Requirement: Every branch's gate requires check-static alone`
- TO: `### Requirement: Every branch's gate requires check-static and the flake's lists`

## MODIFIED Requirements

### Requirement: Every branch's gate requires check-static and the flake's lists

boomdrive's `.config/sluice.toml` SHALL require `#check-static` and `nix:set-lists` of every branch it names, and nothing else, for the projects a candidate affects (the user, 2026-12-03; `the-flakes-merge-gate-builds-each-system-and-boots`). So no test but the count of a crew part's passes, and no nix or site build, runs in any gate (`a-host-fetches-only-for-an-act-even-under-load`), and a bolt's gate requires what main's requires (`a-bolts-merge-builds-the-same-files-as-a-merge-into-main`).

#### Scenario: boomdrive's policy

- **WHEN** the boomdrive crate's rules test reads `.config/sluice.toml`
- **THEN** `[branches."bolt/*"]` and `[branches.main]`, and each other branch it names, require `#check-static` and `nix:set-lists` and nothing else

#### Scenario: Each check runs on a host

- **WHEN** the boomdrive crate's rules test reads `.config/sluice.toml`
- **THEN** it names no `[pools]` and no `[place]`, so every check that a gate requires, `nix:set-lists` among them, runs on a host

## ADDED Requirements

### Requirement: One gate task writes the flake's lists and builds nothing

`nix:set-lists` SHALL write the flake's `lib.setLists.<system>`, unchanged, to `dist/set-<system>` for each of `x86_64-linux`, `aarch64-linux` and `aarch64-darwin`, by Nix's own evaluation of the flake at the checkout, and build nothing. Its key SHALL name the checkout's revision, so no run replays another commit's lists. It SHALL carry no layer's tag, since the gate requires it by its name (`the-flakes-merge-gate-builds-each-system-and-boots`).

#### Scenario: The task

- **WHEN** the nix project's test reads `nix/moon.yml`
- **THEN** the task `set-lists` evaluates `.#lib.setLists.<system>` of the workspace's flake into `dist/set-<system>` for each of the three systems, declares those three files as its outputs, reads `flake.nix`, `flake.lock`, `nix/**`, `Cargo.toml`, `Cargo.lock`, `.prototools` and `crates/**`, gives its environment moon's `$vcsRevision`, and carries no layer's tag

#### Scenario: A run on a checkout

- **WHEN** `nix:set-lists` runs through sluice on a checkout that holds no uncommitted change
- **THEN** it passes, and `dist/set-x86_64-linux`, `dist/set-aarch64-linux` and `dist/set-aarch64-darwin` each hold one store path to a line, the runner's `-boomdrive` path among them

#### Scenario: Not one of the static tasks

- **WHEN** the boomdrive crate's rules test reads the tasks tagged `check-static`
- **THEN** `nix:set-lists` is not among them, and the static tasks are still exactly the ones that the requirement *The static tasks are each project's format, lint and type check* names
