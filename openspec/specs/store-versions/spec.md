# store-versions Specification

## Purpose
The set moves a host to a tool's release only once each cloud its hosts sync with speaks each store version that the release offers, at the same tree, and says which release it holds back and why (a-host-takes-a-release-only-once-its-cloud-speaks-its-versions).

## Requirements

### Requirement: The set names the clouds its hosts sync with

`nix/clouds.nix` SHALL name each cloud that the set's hosts sync with, by the origin that a host's `host.toml` gives it. Each cloud SHALL give `commit`, the full id of the commit of boomdrive-cloud's main that the cloud runs, and `stores`: for each store, each version that the commit's pin marks spoken, by its number, with its git tree.

#### Scenario: The tree's clouds

- **WHEN** `nix:typecheck` runs on the tree
- **THEN** `nix/clouds.nix` names `https://app.boomdrive.dev` alone, at `8454a0b7bc765995a1e5ed706574d72dc3595869`, with boom's version 1, flume's versions 1, 2 and 4, millpond's versions 1 and 2, sluice's versions 1 to 5 and timber's version 1, and no case of the store versions fails

### Requirement: A record of a cloud is in its form

The flake's check SHALL fail where a cloud's origin is not `https://` and a host, where its `commit` is not 40 lowercase hexadecimal characters, where a store version is not a whole number above 0, and where a tree is not 40 lowercase hexadecimal characters. Each failure SHALL name the cloud and what it found.

#### Scenario: A short commit

- **WHEN** the check runs on a cloud `https://app.boomdrive.dev` whose `commit` is `8454a0b7`
- **THEN** it fails, naming `https://app.boomdrive.dev` and `8454a0b7`

#### Scenario: An origin with a path

- **WHEN** the check runs on a cloud named `https://app.boomdrive.dev/host`
- **THEN** it fails, naming `https://app.boomdrive.dev/host`

### Requirement: Each tool with a store names what its release offers

`nix/stores.nix` SHALL name each tool of the set that keeps a store: `schema`, the store's folder in the tool's tree; `version`, the set's release of the tool; and `offers`, each store version that the release writes, by its number, with its git tree. The check SHALL fail where `version` is not the version of the set's tool, naming the tool and both versions, so a change that moves a tool's tag restates its record.

#### Scenario: A move that does not restate the record

- **WHEN** the check runs on flume at `0.52.0` in the set, with a record of flume at `0.51.0`
- **THEN** it fails, naming flume, `0.51.0` and `0.52.0`

#### Scenario: The tree's records

- **WHEN** `nix:typecheck` runs on the tree
- **THEN** `nix/stores.nix` names boom at `0.39.0` offering version 1, flume at `0.51.0` offering versions 1, 2 and 4 under `crates/flume-events/schema`, millpond at `0.2.0` offering version 1, sluice at `0.122.0` offering versions 1 to 5, and timber at `0.12.0` offering version 1, and no case of the store versions fails

### Requirement: Every tool with a store has a record

The check SHALL fail where a tool of `lib.versions` whose source holds a folder `schema` at its root has no record in `nix/stores.nix`, naming the tool, and where a record names a tool that the set does not hold, naming it.

#### Scenario: A tool with a store and no record

- **WHEN** the check runs on records that name no timber, while the set's timber holds `schema` at its root
- **THEN** it fails, naming timber

#### Scenario: A record of a tool the set does not hold

- **WHEN** the check runs on records that name `crew`
- **THEN** it fails, naming `crew`

### Requirement: Each recorded tree is the tool's own

The type check SHALL compute the git tree of each offered version's folder, `<schema>/v<N>` in the source of the set's tool, as git names a folder's tree. It SHALL fail where the folder is missing or its tree is not the record's, naming the tool, the store version, the folder and both trees.

#### Scenario: A tree other than the folder's

- **WHEN** the tree check runs on a scratch folder `schema/v1` and a record of boom's version 1 at a tree other than that folder's
- **THEN** it fails, naming boom, version 1, `schema/v1`, the folder's tree and the record's

#### Scenario: A missing folder

- **WHEN** the tree check runs on a record of sluice's version 6 and a scratch source with no `schema/v6`
- **THEN** it fails, naming sluice, version 6 and `schema/v6`

#### Scenario: The folder's own tree

- **WHEN** the tree check runs on a scratch folder `schema/v1` and a record of its tree as `git rev-parse` names it in a repository that commits the folder
- **THEN** it reports no failure

### Requirement: The gate holds each tool to each cloud

The check SHALL fail where a tool of the set offers a store version that a cloud of `nix/clouds.nix` does not speak, or speaks at another tree. Each failure SHALL name the tool, its release, the store version, the cloud, the first seven characters of the cloud's commit and, for another tree, both trees, and SHALL say that the set holds the tool back. `nix:typecheck` SHALL run it on the tree.

#### Scenario: A version the cloud does not speak

- **WHEN** the check runs on sluice at `0.122.0` offering versions 1 to 5, and a cloud `https://app.boomdrive.dev` at `1111111111111111111111111111111111111111` that speaks sluice's versions 1 to 4
- **THEN** it fails, naming sluice, `0.122.0`, version 5, `https://app.boomdrive.dev` and `1111111`, and says that the set holds sluice back

#### Scenario: A version the cloud speaks at another tree

- **WHEN** the check runs on boom at `0.40.0` offering version 1 at a tree that starts `aaaaaaa`, and a cloud that speaks boom's version 1 at a tree that starts `831bc9d`
- **THEN** it fails, naming boom, `0.40.0`, version 1, the cloud, `aaaaaaa` and `831bc9d`

#### Scenario: Two clouds

- **WHEN** the check runs on flume offering version 4, and two clouds, of which one speaks flume's version 4 at its tree and the other does not speak it
- **THEN** it fails once, naming the cloud that does not speak it

#### Scenario: A host that syncs with no cloud

- **WHEN** the check runs on records that name no cloud
- **THEN** no tool is held to a cloud, and the check fails on nothing of the clouds

### Requirement: The set names the release it holds back

`nix/stores.nix` SHALL name, under a tool's `held`, at most one release that the set holds back: its `version`, and its `offers`, each store version that it writes with its tree. The check SHALL fail where a held version is not newer than the set's, and where every cloud speaks each version that the held release offers at its tree, naming the tool and the release, since the set can then move to it.

#### Scenario: A hold that a cloud cannot take

- **WHEN** the check runs on boom at `0.39.0`, held at `0.42.0` offering version 2, and a cloud that does not speak boom's version 2
- **THEN** the check fails on nothing of boom

#### Scenario: A hold that every cloud now speaks

- **WHEN** the check runs on boom held at `0.42.0` offering version 1 at a tree, and every cloud speaks boom's version 1 at that tree
- **THEN** it fails, naming boom and `0.42.0`

#### Scenario: A hold no newer than the set's

- **WHEN** the check runs on boom at `0.39.0` in the set, held at `0.39.0`
- **THEN** it fails, naming boom and `0.39.0`
