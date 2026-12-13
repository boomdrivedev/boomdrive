# Spec Delta

## ADDED Requirements

### Requirement: The runner's package names no version and gives its build the revision

The `boomdrive` package SHALL name no version and read nothing of `Cargo.toml`'s. It SHALL give its build `BOOMDRIVE_REVISION`, the flake's revision, else its dirty revision for a tree with changes, else `unknown`, and no version (`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`).

#### Scenario: Every system's runner

- **WHEN** the flake is evaluated for each system it gives
- **THEN** the `boomdrive` package is named `boomdrive`, gives no `version`, and gives its build `BOOMDRIVE_REVISION`, the tested flake's `rev`, else its `dirtyRev`, else `unknown`

### Requirement: The flake gives the tag that a lock pins an input at

The flake SHALL give `lib.pinnedTag`, which takes a lock file and the name of one of its root's inputs. It SHALL give the release tag `v<major>.<minor>.<patch>` that the lock pins the input at, or `null` where it pins the input by a branch, a revision or any other ref. A name that is no input of the lock's root SHALL fail its evaluation, naming the input.

#### Scenario: An input pinned at a release tag

- **WHEN** `lib.pinnedTag` reads a lock whose input `boomdrive` is pinned from `github:boomdrivedev/boomdrive/v0.56.0`
- **THEN** it gives `v0.56.0`

#### Scenario: An input pinned by a branch or a revision

- **WHEN** `lib.pinnedTag` reads a lock whose input `boomdrive` is pinned from `github:boomdrivedev/boomdrive/main`, then one pinned from `github:boomdrivedev/boomdrive` with no ref
- **THEN** it gives `null` for each

#### Scenario: A name that is no input

- **WHEN** `lib.pinnedTag` is asked for `boomdriv` of a lock whose root has no such input
- **THEN** the evaluation fails, naming `boomdriv`

### Requirement: A tool's package names no version but its pin's

Where the set's package of a tool that the set's lock pins at a release tag gives a version, the flake's test SHALL fail unless it is the tag's without the `v`, naming the tool and both versions. A package that gives no version SHALL pass.

#### Scenario: The tree's packages

- **WHEN** `nix:test` runs on the tree
- **THEN** no case of the packages' versions fails

#### Scenario: A package of another version than its pin

- **WHEN** the check runs on flume pinned at `v0.52.0` and a package of flume that gives `0.51.0`
- **THEN** it fails, naming flume, `0.51.0` and `0.52.0`

#### Scenario: A package that names no version

- **WHEN** the check runs on flume pinned at `v0.52.0` and a package of flume that gives no version
- **THEN** it passes

## MODIFIED Requirements

### Requirement: The set's herdr plugins are one package a profile holds

The `herdr-plugins` package SHALL hold each of the set's herdr plugins at `share/herdr/plugins/<tool>`: `flume`, the `flume-herdr-plugin` package, and `sluice`, the `sluice-herdr-plugin` package, and nothing else, so one Nix profile holds both beside the set's other packages, and herdr's own `herdr plugin link` links each from the profile. It SHALL name no version, since no file of this tree carries one.

#### Scenario: The plugins in one package

- **WHEN** the flake's `herdr-plugins` is evaluated for each of the three systems
- **THEN** it holds `share/herdr/plugins/flume`, the system's `flume-herdr-plugin`, and `share/herdr/plugins/sluice`, the system's `sluice-herdr-plugin`, and no `bin`, and it gives no `version`

### Requirement: The flake gives each tool's version and least version

For each of its three systems, the flake SHALL give `lib.versions.<system>`. It names boom, flume, ghostty, headwater, herdr, millpond, rex, sluice, timber and worktrunk, and no other tool. Each gives `least`, the least version that `nix/least-versions.nix` names, and `version`: the tag without the `v` that `lib.pinnedTag` reads for the tool's input in the set's lock, or, where it reads none, the version of the set's package of that name.

#### Scenario: Every system's versions

- **WHEN** the flake's outputs are evaluated for each of the three systems
- **THEN** `lib.versions.<system>` names the ten tools and no other, each tool's `least` is the one `nix/least-versions.nix` names, and its `version` is the tag the lock pins its input at, without the `v`, for boom, flume, headwater, herdr, millpond, sluice, timber and worktrunk, and the `version` of `packages.<system>.<tool>` for ghostty and rex

#### Scenario: The runner and the plugins are not tools of the versions

- **WHEN** `lib.versions.<system>` is read for any system
- **THEN** it names no `boomdrive`, `default`, plugin, launcher or marketplace

## REMOVED Requirements

### Requirement: The runner's version is its tree's

**Reason**: No file of the tree carries a version, and a build names its revision (`no-file-of-a-tree-carries-a-version`, `a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`).
**Migration**: The requirement `The runner's package names no version and gives its build the revision`.
