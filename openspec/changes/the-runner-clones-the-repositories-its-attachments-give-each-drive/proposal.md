# Proposal

## Why

The runner reads each drive's registered repositories from `host.toml` as a layer over its configuration, but still finds a configured drive's cloud drive by its name: a drive with no `cloud_id` is linked once to the attached drive of its name, the link kept in `<data>/drive-links.json`.

The amended unit, which the user approved (proposal 248): "The runner takes each drive the cloud gives this machine, with its cloud id and its repositories, as if its local config listed them … Its link of drives by name, drive-links.json, goes." Its why: "bring each drive's cloud id down with them, so the runner stops matching drives by name and drive-links.json goes."

## What Changes

- **A drive takes the cloud drive that registers its repositories.** A configured drive that names no `cloud_id` in either layer takes, as if its local layer set it, the id of the drive in the cloud that registers the most of its own repositories in `host.toml`, among the drives an attachment names. Where two or more register as many, it takes none. A `cloud_id` that a layer sets wins.
- **Its registered repositories and its launches follow.** A registered repository that no drive keeps goes to the first drive that names its cloud drive by its `cloud_id` or by the cloud drive it takes, and each launch in a drive's repositories names the cloud drive its `cloud_id`, else the one it takes, names, where an attachment names it.
- **The give reads the layer first.** Each keeping pass reads the registered layer, then gives flume host each configured drive's own repositories under the cloud drive it names or takes, so a drive that was linked by name keeps its registration. The give asks nothing while a `host.toml` does not read or a drive's cloud drive is tied, so no registration is withdrawn for what the runner could not read or could not choose.
- **BREAKING: the link by name goes.** The runner matches no drive by its name, and reads and writes no `<data>/drive-links.json`; a file that an earlier runner left is read by none. A drive that names no `cloud_id` and keeps no repository the cloud registers launches into `local` and is given to no cloud drive. `crates/boomdrive/src/links.rs` goes, and the reading of a name in `host.toml`, which names a drive of the attachments' own, stays with the registered layer.
- **Said once.** The runner says when a drive takes a cloud drive, when it takes it no more, and when two or more tie for it, each once while it stands.
- **The README says it.**

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `configuration`: a drive that names no `cloud_id` names a drive in the cloud only by the one the registered layer gives it, never by a link.
- `registered-repositories`: a drive that names no `cloud_id` takes the cloud drive that registers the most of its repositories, a tie takes none, and each is said; a registered repository goes to the drive that names its cloud drive by `cloud_id` or by the cloud drive it takes.
- `running`: the keeping pass reads the registered layer before the give, gives each drive under the cloud drive it names or takes, and holds the give back while a `host.toml` does not read or a drive ties.
- `work-into-flume`: a launch names the cloud drive its drive's `cloud_id`, else the one it takes, names; the four requirements of the link by name and its file are removed.

## Impact

- `crates/boomdrive/src/config.rs`: `Drive::registered_cloud_id`, `Drive::tied` and `Drive::cloud()`.
- `crates/boomdrive/src/registered.rs`: `over` brings each drive's cloud id down and takes no links; `reading`, from `links.rs`; `Lines` says each take and tie.
- `crates/boomdrive/src/given.rs`: the give reads `Drive::cloud()` and holds back.
- `crates/boomdrive/src/carry.rs`: `ConfiguredDrive`, from `links.rs`; a launch's cloud drive is its drive's `cloud()`; the carrier holds no links.
- `crates/boomdrive/src/run.rs`: the keeping pass reads the layer, then gives; no link, no links file, no start's line of it.
- `crates/boomdrive/src/links.rs` removed; `crates/boomdrive/src/lib.rs`.
- `crates/boomdrive/tests/`: `registered.rs`, `cloud_drives.rs`, `offers.rs`, `fakes/mod.rs`, `pass.rs`, `family.rs`.
- `README.md`.
- No configuration key, no protocol message, no field of `report.json` or `status.json` and no dependency is added.
- Hosts: a drive the runner linked by name keeps its cloud drive where the host's flume writes `registered_repositories`, since the host registered the drive's repositories through the link. A host whose flume does not yet write the table moves its flume first, or sets each such drive's `cloud_id`, else that drive's launches go to `local` and its registration is withdrawn; the commit that removes the link names that step in its `Host-move` footer.
- Boom: a new version of `a-launch-goes-to-the-cloud-drive-its-repositorys-drive-names` and of `the-runner-keeps-each-drives-registered-repositories-as-a-layer-over-its-configuration`, each proposed.

## Touches

```
crates/boomdrive/src/config.rs
crates/boomdrive/src/registered.rs
crates/boomdrive/src/given.rs
crates/boomdrive/src/carry.rs
crates/boomdrive/src/run.rs
crates/boomdrive/src/links.rs
crates/boomdrive/src/lib.rs
crates/boomdrive/tests/registered.rs
crates/boomdrive/tests/cloud_drives.rs
crates/boomdrive/tests/offers.rs
crates/boomdrive/tests/fakes/mod.rs
crates/boomdrive/tests/pass.rs
crates/boomdrive/tests/family.rs
README.md
openspec/specs/configuration/spec.md
openspec/specs/registered-repositories/spec.md
openspec/specs/running/spec.md
openspec/specs/work-into-flume/spec.md
```
