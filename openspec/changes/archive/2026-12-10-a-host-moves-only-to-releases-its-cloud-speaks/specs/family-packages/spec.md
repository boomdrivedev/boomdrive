# Spec Delta

## MODIFIED Requirements

### Requirement: The flake gives each tool's version and least version

For each of its three systems, the flake SHALL give `lib.versions.<system>`. It names boom, flume, ghostty, headwater, herdr, millpond, rex, sluice, timber and worktrunk, and no other tool. Each gives `version`, the version of the set's package of that name for the system, `least`, the least version that `nix/least-versions.nix` names for the tool, and `held`, the release that the set holds back and why, or null.

#### Scenario: Every system's versions

- **WHEN** the flake's outputs are evaluated for each of the three systems
- **THEN** `lib.versions.<system>` names the ten tools and no other, and each tool's `version` is the `version` of `packages.<system>.<tool>`, and its `least` is the one `nix/least-versions.nix` names

#### Scenario: The runner and the plugins are not tools of the versions

- **WHEN** `lib.versions.<system>` is read for any system
- **THEN** it names no `boomdrive`, `default`, plugin, launcher or marketplace

#### Scenario: The tree's holds

- **WHEN** `lib.versions.<system>` is read for any system of the tree
- **THEN** each tool's `held` is null

## ADDED Requirements

### Requirement: The set says why it holds a release back

Where `nix/stores.nix` names a held release of a tool, the tool's `held` in `lib.versions.<system>` SHALL give `version`, the held release, and `why`: one clause for each cloud and each store version that the cloud does not speak, or speaks at another tree, naming the cloud, the first seven characters of its commit, the version and, for another tree, both trees, the clauses joined by `; `.

#### Scenario: A version that no cloud speaks

- **WHEN** boom is held at `0.42.0` offering version 2, and the one cloud `https://app.boomdrive.dev` runs `8454a0b7bc765995a1e5ed706574d72dc3595869` and speaks no version 2 of boom's store
- **THEN** boom's `held` is `{ "version": "0.42.0", "why": "https://app.boomdrive.dev, at boomdrive-cloud 8454a0b, does not speak version 2 of boom's store" }`

#### Scenario: A version at another tree

- **WHEN** boom is held at `0.40.0` offering version 1 at a tree that starts `aaaaaaa`, and the one cloud `https://app.boomdrive.dev` runs `8454a0b7bc765995a1e5ed706574d72dc3595869` and speaks boom's version 1 at a tree that starts `831bc9d`
- **THEN** boom's `held.why` is `https://app.boomdrive.dev, at boomdrive-cloud 8454a0b, speaks version 1 of boom's store at tree 831bc9d, not aaaaaaa`
