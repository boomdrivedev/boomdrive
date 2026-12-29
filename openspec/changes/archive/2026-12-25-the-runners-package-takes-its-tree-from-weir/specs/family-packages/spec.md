# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: The runner's package names no version and gives its build the revision`
- TO: `### Requirement: The runner's package names no version and gives its build the root tree`

## MODIFIED Requirements

### Requirement: The runner's package names no version and gives its build the root tree

The `boomdrive` package SHALL name no version and read nothing of `Cargo.toml`'s. It SHALL give its build `BOOMDRIVE_TREE`, the id that the script of weir's crate `weir-git-tree` prints for the flake's whole tracked source, and hold no git step of its own (`a-rule-two-tools-apply-has-one-owner`). It SHALL give its build no version, commit, dirty revision or date (`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`).

#### Scenario: Every system's runner

- **WHEN** the nix project's test evaluates the flake for each system it gives
- **THEN** the `boomdrive` package is named `boomdrive`, gives no `version` and no `tree`, sets no `BOOMDRIVE_TREE` while the flake evaluates, and its build gives `BOOMDRIVE_TREE` what the vendored `weir-git-tree-0.0.0/source-tree.sh` prints for the flake's whole source

#### Scenario: The tree is git's

- **WHEN** `nix:tree` builds the runner at the commit that a scratch clone of the checkout is at
- **THEN** the tree id that the built runner's `boomdrive --version` names is git's `rev-parse <commit>^{tree}` of that commit

### Requirement: Two commits with one tree give one runner

The runner's store path SHALL be the same for two commits that hold one tree, and SHALL differ where any tracked file differs, in `crates/` or outside it. So the runner that the gate's list names at the tested commit is the cache's build of the landed commit (`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`).

#### Scenario: Two commits over one source

- **WHEN** the nix project's test evaluates the flake with a `self` that names one commit, and with a `self` that names another commit, another dirty revision and another date over the same source
- **THEN** each system's `boomdrive` package has one store path for both

#### Scenario: Another source

- **WHEN** the nix project's test evaluates the flake with a `self` over another source
- **THEN** each system's `boomdrive` package has another store path

#### Scenario: Built at two commits with one tree

- **WHEN** `nix:tree` builds the runner for the host's system at the commit that a scratch clone of the checkout is at and at a second commit with the same tree, and evaluates it at a commit that changes `README.md`
- **THEN** the two builds give one store path, the commit that changes `README.md` gives another, and the built runner's `boomdrive --version` names the clone's tree

## ADDED Requirements

### Requirement: The task that builds the runner is in no gate

`nix:tree`, which builds the runner's package with Nix, SHALL carry no layer's tag, so no gate runs it, since no gate builds a package of the flake (`the-flakes-merge-gate-builds-each-system-and-boots`). It SHALL be run by its name.

#### Scenario: The task's tags

- **WHEN** the boomdrive crate's rules test reads `nix/moon.yml`
- **THEN** `nix:tree` runs `sh nix/tree.sh` and carries no tag
