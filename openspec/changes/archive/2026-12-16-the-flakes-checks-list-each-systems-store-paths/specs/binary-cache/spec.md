## ADDED Requirements

### Requirement: The flake lists each system's store paths

The flake's `lib.setLists` SHALL give, for each system that the flake gives, one text of the store paths of every package that the flake gives for that system: each path once, sorted, one to a line, each line ended by a newline (`a-nix-closure-is-one-artifact-naming-its-roots`; `the-familys-nix-cache-is-installations-of-the-flake-that-timber-applies`).

#### Scenario: Each system's list

- **WHEN** the nix project's test evaluates `lib.setLists` of the flake called with a `self` that names a commit
- **THEN** its names are the flake's three systems, and each system's text is the distinct `outPath`s of that system's packages, sorted, one to a line and ended by a newline, `default` adding no line beside Flume's, and its runner's line is that system's `boomdrive` built at that commit

### Requirement: A tree with no commit has no list

The evaluation of each system's text of `lib.setLists` SHALL fail where the flake's `self` names no commit, as for a tree that holds uncommitted changes, since the runner's store path names its commit, so a list names a path of one commit alone (`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`; `a-gate-check-fails-what-it-cannot-read`).

#### Scenario: No commit

- **WHEN** the nix project's test evaluates `lib.setLists.x86_64-linux` of the flake called with a `self` that names no commit
- **THEN** the evaluation fails, and `lib.setLists.x86_64-linux` of the same flake called with a `self` that names a commit evaluates
