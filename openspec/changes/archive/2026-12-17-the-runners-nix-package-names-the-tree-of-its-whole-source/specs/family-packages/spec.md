## MODIFIED Requirements

### Requirement: The runner's package names no version and gives its build the revision

The `boomdrive` package SHALL name no version and read nothing of `Cargo.toml`'s. It SHALL give its build `BOOMDRIVE_REVISION`, the root tree of the flake's whole tracked source: git's id of the tree of the source's files, which a derivation of that whole source computes with git. It SHALL give its build no version, commit, dirty revision, date or digest of a filtered source (`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`).

#### Scenario: Every system's runner

- **WHEN** the nix project's test evaluates the flake for each system it gives
- **THEN** the `boomdrive` package is named `boomdrive`, gives no `version` and sets no `BOOMDRIVE_REVISION` while the flake evaluates, its `tree` is a derivation named `boomdrive-tree` of the flake's whole source, and its build gives `BOOMDRIVE_REVISION` the text of that `tree`

#### Scenario: The tree is git's

- **WHEN** `nix:tree` builds the runner's `tree` at the commit that a scratch clone of the checkout is at, and at a commit of that clone that changes `README.md`
- **THEN** each built tree is git's `rev-parse <commit>^{tree}` of its commit, and the two differ

## ADDED Requirements

### Requirement: Two commits with one tree give one runner

The runner's store path SHALL be the same for two commits that hold one tree, and SHALL differ where any tracked file differs, in `crates/` or outside it. So the runner that the gate's list names at the tested commit is the cache's build of the landed commit (`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`).

#### Scenario: Two commits over one source

- **WHEN** the nix project's test evaluates the flake with a `self` that names one commit, and with a `self` that names another commit, another dirty revision and another date over the same source
- **THEN** each system's `boomdrive` package has one store path for both

#### Scenario: Another source

- **WHEN** the nix project's test evaluates the flake with a `self` over another source
- **THEN** each system's `boomdrive` package and its `tree` each have another store path

#### Scenario: Built at two commits with one tree

- **WHEN** `nix:tree` builds the runner for the host's system at the commit that a scratch clone of the checkout is at and at a second commit with the same tree, and evaluates it at a commit that changes `README.md`
- **THEN** the two builds give one store path, the commit that changes `README.md` gives another, and the built runner's `boomdrive --version` names the clone's tree
