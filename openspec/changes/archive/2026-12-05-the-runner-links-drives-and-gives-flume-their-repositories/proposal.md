# Proposal

## Why

A person makes a drive on the cloud's page with the name of a drive of the host's configuration, attaches the host, and expects that drive's places and repositories to show in the cloud. Today the runner sends a drive's places to the cloud only where the drive names the cloud drive's id as `cloud_id`, which the person copies by hand, and it tells no tool which repositories the configuration gives each drive. The accepted decision `a-launch-goes-to-the-cloud-drive-its-repositorys-drive-names` adds a link made once by name and kept by id, and the accepted invariant `a-connected-host-registers-the-repositories-its-configuration-gives-each-drive` has the runner give flume host each such drive's repositories. The narrative `where-each-drives-work-goes` gives the example that this change makes true.

## What Changes

- **A configured drive with no `cloud_id` is linked once, by name.** Where neither layer sets the drive's `cloud_id`, the runner links it to the one attached drive whose name in `host.toml` matches the drive's key, compared in lower case with each space and each `_` read as `-`. It says one line naming the drive and the id when it links.
- **The link is kept by id, in the runner's own state.** The runner keeps each link in its data directory, never in a file of the configuration or of flume. A rename of the drive in the cloud changes no link, and a later start keeps it.
- **`cloud_id` wins.** A `cloud_id` that a layer sets wins over a link.
- **Two matches link none.** Where two or more attached drives match one configured drive, the runner links none of them, and says one line naming the drive and each match, once while they stand.
- **Each launch names the linked drive.** A launch in a repository of a linked drive names `--drive <id>` where an attachment names the id, and `--drive local` with the line that exists for an unattached `cloud_id` otherwise.
- **The runner gives flume host each drive's repositories.** At each keeping pass, the runner gives flume host, on flume host's socket, the repositories that the configuration gives each drive with a `cloud_id` or a link, by that drive's id. flume host sends them to the drive. The runner writes no file of flume's. The ask is flume host's, from the flume release that carries flume's change `a-connected-host-keeps-its-drives-and-reports-their-repositories`, which the set takes.
- **The README says it**: the link, where it is kept and how to undo it, and the repositories the runner gives flume host.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `configuration`: a drive that holds no `cloud_id` names its drive in the cloud only by a link that the runner makes.
- `work-into-flume`: a drive with no `cloud_id` is linked once by its name and the link is kept by id; two matches link none; a launch names the id of its drive's `cloud_id` or link.
- `running`: each keeping pass gives flume host the repositories of each drive with a `cloud_id` or a link; a runner with such a drive talks to flume host's socket even where it carries no part.

## Impact

- `crates/boomdrive/src/attached.rs`: each attached drive with its name; the links, their file and their lines.
- `crates/boomdrive/src/carry.rs`, `crates/boomdrive/src/run.rs`: the launch's drive from a `cloud_id` or a link; the runner holds the links across its passes and parts; each keeping pass links and gives flume host the repositories.
- `crates/boomdrive/src/flume_host.rs`, `crates/boomdrive/src/flume.rs`: the ask that gives flume host the repositories, and the protocol and least Flume of the release that carries it.
- `flake.nix`, `flake.lock`, `nix/least-versions.nix`: the set takes that flume release.
- `crates/boomdrive/tests/`: `fakes/mod.rs`, `offers.rs`, `loop.rs`.
- `README.md`: the configuration's `cloud_id`, the control pass and running on a host.
- Hosts: a drive whose name matches one attached drive's sends its new places to that drive with no step by hand. Each move that the flume release asks is named in the release's notes.
- Boom: the change carries out `a-launch-goes-to-the-cloud-drive-its-repositorys-drive-names` and `a-connected-host-registers-the-repositories-its-configuration-gives-each-drive`. It proposes no new claim.

## Touches

```
crates/boomdrive/src/attached.rs
crates/boomdrive/src/carry.rs
crates/boomdrive/src/run.rs
crates/boomdrive/src/flume_host.rs
crates/boomdrive/src/flume.rs
crates/boomdrive/tests/
flake.nix
flake.lock
nix/least-versions.nix
README.md
openspec/specs/configuration/spec.md
openspec/specs/work-into-flume/spec.md
openspec/specs/running/spec.md
```
