# Proposal

## Why

A member picks a repository for a drive on the cloud's page, and no host clones it. The cloud sends each connected host the repositories registered to each of its drives, and flume host keeps them in each account's `host.toml`, in the table `registered_repositories`, keyed by the drive's id (flume's `registered-repositories` spec). The runner keeps the host's clones and views, but it reads only its own configuration. So a repository picked on the page reaches no clone, and a drive made on the page that the runner's configuration does not list reaches none either.

The accepted invariant `a-connected-host-clones-each-repository-registered-to-its-drives` asks that each host whose `host.toml` names a drive keep a clone of each repository registered to that drive, also where the host's own configuration does not name the drive. The user, 2026-12-07: "The whole point is that adding configuration like this was supposed to sync to a local configuration that got merged with the Boomdrive config. Boomdrive already clones, sets up a bare repo, and all of that". So the runner keeps each registered repository as if its local layer listed it.

## What Changes

- **The runner reads each drive's registered repositories.** It reads `registered_repositories` from each `host.toml` of flume's accounts folder, through weir's attachment reader at the runner's pin, for each drive that the same file's `drives` names. It writes nothing there.
- **It keeps them as a layer over its configuration.** The registered layer is read over the managed and the local layer, in memory, at each read of the configuration that keeps repositories. It is written to no file. A registered repository that a configured drive keeps stays in that drive. Else it goes to the configured drive that names its cloud drive by `cloud_id` or link. Else the runner keeps the cloud drive as a drive of its own, named from its name in `host.toml`.
- **A registered repository is kept as a configured one is.** It has a bare clone and a view, is fetched on the timer and at a landing, is packed, and is a folder of its drive's workspace where workspaces are asked for. Once it leaves the drive's registration and no layer keeps it, it is let go as a dropped repository is.
- **What does not read lets nothing go.** While a `host.toml` or its table does not read, the runner keeps what it reads and lets go of nothing, as while a local layer is not taken. It says so once each way. An entry that is no repository's address is passed over and named.
- **The runner gives flume host only what its configuration gives.** A registered repository is never given back, so a repository that a member removes on the page leaves the drive.
- **Every command that serves a repository serves a registered one.** Each control pass reads the registered layer, and `boomdrive forge-token` gives a token for a registered repository.
- **The status names each clone that could not be made.** `<data>/status.json` names each kept repository whose clone the last try could not make, with git's words, and `boomdrive status` prints it.
- **The README says it.**

## Capabilities

### New Capabilities

- `registered-repositories`: the repositories that the cloud registers to each drive the host's attachments name, which the runner reads from `host.toml` and keeps as a layer over its configuration: where each one goes, the drives that only the attachments give, what is let go, what holds back and what is said.

### Modified Capabilities

- `running`: the keeping pass gives flume host the configuration's repositories alone, never a registered one.
- `status`: the status names each repository whose clone could not be made, and `boomdrive status` prints it.

## Impact

- `crates/boomdrive/src/registered.rs`, new: the registered layer's reading from the attachments and its reading over the configuration.
- `crates/boomdrive/src/attached.rs`: the walk of the accounts folder gives each file's registered repositories beside its drives.
- `crates/boomdrive/src/config.rs`: `Drive::registered`, `Drive::kept`, `Config::cloud_drives` and how the registered layer was read; `repositories()`, `drives()` and `drive_of()` read them.
- `crates/boomdrive/src/given.rs`, `crates/boomdrive/src/run.rs`: the give reads the configured drives' own repositories; each keeping pass, landing and control pass reads the registered layer, and says how it read it.
- `crates/boomdrive/src/pass.rs`, `crates/boomdrive/src/code_workspace.rs`, `crates/boomdrive/src/carry.rs`: a registered layer not read holds back; a workspace lists each kept repository; a launch's drive is found among them.
- `crates/boomdrive/src/forge_token.rs`: the served repositories hold the registered ones.
- `crates/boomdrive/src/status.rs`: `not_cloned`.
- `crates/boomdrive/tests/`: `registered.rs`, new; `status.rs`, `forge_tokens.rs`, `cloud_drives.rs`; `no_listener.rs`, which reads `hyper` in the lock as a client's.
- `README.md`.
- No configuration key, no protocol message, no field of `report.json` and no dependency is added. The pin of weir stays: its attachment reader already gives each tool's own key.
- Hosts: a host whose `host.toml` holds registered repositories clones each at its next keeping pass. A host's flume writes the table from the flume release that carries flume's `registered-repositories` spec; until it runs that release, the runner reads no table and keeps what it kept.
- Boom: the change carries out the runner's part of `a-connected-host-clones-each-repository-registered-to-its-drives`, and keeps `a-connected-host-registers-the-repositories-its-configuration-gives-each-drive` true.

## Touches

```
crates/boomdrive/src/registered.rs
crates/boomdrive/src/lib.rs
crates/boomdrive/src/attached.rs
crates/boomdrive/src/config.rs
crates/boomdrive/src/given.rs
crates/boomdrive/src/run.rs
crates/boomdrive/src/pass.rs
crates/boomdrive/src/code_workspace.rs
crates/boomdrive/src/carry.rs
crates/boomdrive/src/forge_token.rs
crates/boomdrive/src/status.rs
crates/boomdrive/tests/registered.rs
crates/boomdrive/tests/status.rs
crates/boomdrive/tests/forge_tokens.rs
crates/boomdrive/tests/cloud_drives.rs
crates/boomdrive/tests/fakes/mod.rs
crates/boomdrive/tests/no_listener.rs
README.md
openspec/specs/registered-repositories/spec.md
openspec/specs/running/spec.md
openspec/specs/status/spec.md
```
