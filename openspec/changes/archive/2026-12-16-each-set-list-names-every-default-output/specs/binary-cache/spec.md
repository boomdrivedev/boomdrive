## MODIFIED Requirements

### Requirement: The flake lists each system's store paths

The flake's `lib.setLists` SHALL give, for each system that the flake gives, one text of the paths that timber's `nix_cache` target makes of every package that the flake gives for that system, as timber's spec `nix-cache-target` states a list's paths: each path once, sorted, one to a line, each line ended by a newline (`a-nix-closure-is-one-artifact-naming-its-roots`; `the-familys-nix-cache-is-installations-of-the-flake-that-timber-applies`).

#### Scenario: Each system's list

- **WHEN** the nix project's test evaluates `lib.setLists` of the flake called with a `self` that names a commit
- **THEN** its names are the flake's three systems, and each system's text is `nix/set-list.nix`'s list of that system's packages, sorted, one to a line and ended by a newline, each line a path of an output of a package, `default` adding no line beside Flume's, and its runner's line is that system's `boomdrive` built at that commit

#### Scenario: A package of several default outputs

- **WHEN** the nix project's test makes the list of a package of nixpkgs' stdenv whose outputs are `bin`, `out`, `man` and `dev`, of which the stdenv names `bin` and `man` to install
- **THEN** the list names the paths of `bin` and of `man`, and no path of another output

#### Scenario: A package that names one output, and one that names none

- **WHEN** the nix project's test makes the list of that package's `dev`, and the list of a bare derivation of the outputs `lib` and `out`
- **THEN** the first names the path of `dev` alone, and the second the path of `out` alone
