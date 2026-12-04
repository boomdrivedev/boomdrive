# Proposal

## Why

flume v0.41.0 keeps a store for each drive its host serves, and commits each place's events in the store of the drive its launch names (flume's change `a-place-goes-to-the-store-of-the-drive-its-launch-names`; `a-places-drive-is-the-one-its-launch-names`). The set pins flume v0.38.3, which keeps one store, `flume_local`. The runner speaks protocol 1 with flume host, and v0.41.0's flume host speaks protocol 4, so the runner would lose its link to flume host and read no status. The runner names no drive at a launch, so on an attached host every place it launches would go to `flume_local`, and nothing of it would reach the drive's store in the cloud.

## What Changes

- **The set takes flume v0.41.0.** `flake.nix` and `flake.lock` pin flume at `v0.41.0`. Its herdr, 0.9.5, and Rex, 0.1.0-preview.14, are the set's already. The set's sluice, 0.116.3, is newer than 0.114.0, the least that flume v0.41.0 hands work to.
- **The runner keeps its link to flume host.** It takes flume host's answer to its hello only where it names protocol 4, and asks `status` and `subscribe` as before. **BREAKING**: a flume host that speaks protocol 1 gives the runner no status.
- **The least Flume the runner launches with is 0.41.0**, the first whose launch takes a drive and whose flume host speaks protocol 4.
- **Each launch names its drive.** The runner reads the drives that the host's attachments name, each account's `host.toml` in flume's configuration folder, through `weir-attach`. Where they name one drive, every launch names it: `flume launch --drive <id>`. Where they name none, every launch names `--drive local`. Where they name more than one, every launch names `--drive local`, and the runner says one line naming them, once while they stand.
- **The runner reads each place back as Flume gives it.** Flume reads a place's status from the store of its drive, and the runner carries that status as Flume gave it, the place's `drive` and `store_id` among it.
- **weir's crates move to the revision flume v0.41.0 takes**, `4ab932d`, and the runner takes `weir-attach` there, the one reader of `host.toml` that each tool of the host reads it through.
- **No code reads the runner's records from before the upgrade.** The runner holds no code that reads, migrates or rewrites its records of the places of an earlier flume: its report, `<data>/control/report.json`, and, where its control plane is crew's, `places.rec`, `previews.rec`, `unleased.rec` and `answers.rec` on each `<label>/runner/<host>` branch of the drive's state repository. **BREAKING**: the release's notes name the host's move, one `Host-move:` footer for each step: once no work is in flight, stop the runner and flume host; remove flume's state as flume's release asks, only once no submission is queued and no place is open on the host; on each `<label>/runner/<host>` branch, remove those four files in one commit, pushed without force while the runner is stopped, and move `report.json` aside; then start flume host, then the runner; and every host that serves the same repositories through sluice moves with it, by the same steps.
- **This is shown against flume v0.41.0 before the change is submitted.** The runner's tests of the set run the set's flume in a flume home of their own, under a flume host of their own, on a scratch host. That host's attachment names one drive, and the runner's launch of a place goes to that drive's store. On a host with no attachment, it goes to `flume_local`. The host's own flume is never run.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `work-into-flume`: a launch names the drive that the host's attachments name, or `local`; the least Flume is 0.41.0.
- `running`: flume host's answer to the runner's hello names protocol 4.
- `family-packages`: the runner's tests of the set run the set's flume under a flume host of their own, and show a place the runner launches in the store of the attached drive, or in `flume_local`.

## Impact

- `flake.nix`, `flake.lock`: flume's pin at `v0.41.0`.
- `Cargo.toml`, `Cargo.lock`, `crates/boomdrive/Cargo.toml`: weir's crates at `4ab932d`, and `weir-attach`. `nix/packages/git-crates.nix`: each git crate's revision and hash at `4ab932d`.
- `crates/boomdrive/src/flume.rs`: `LaunchArgs` holds a drive, `flume launch` names it, and `LEAST` is 0.41.0.
- `crates/boomdrive/src/attached.rs`, new: the drives that the host's attachments name, read through `weir-attach`, and the drive a launch names.
- `crates/boomdrive/src/flume_host.rs`: protocol 4.
- `crates/boomdrive/src/carry.rs`, `crates/boomdrive/src/run.rs`: the carrier reads the attachments at each launch, and says one line where they name more than one drive.
- `crates/boomdrive/tests/`: `flume.rs`, `flume_host.rs`, `offers.rs`, `fakes/mod.rs`, `inboxes.rs` and `family.rs`.
- `README.md`: the paragraph on launches names the drive.
- Hosts: the release's notes name the move above. A host whose flume is older than 0.41.0 launches nothing.
- Boom: the change relies on the claims that design.md names, and proposes one decision, `the-runner-launches-into-the-one-drive-its-host-is-attached-to`.

## Touches

```
flake.nix
flake.lock
Cargo.toml
Cargo.lock
crates/boomdrive/Cargo.toml
crates/boomdrive/src/attached.rs
crates/boomdrive/src/lib.rs
crates/boomdrive/src/flume.rs
crates/boomdrive/src/flume_host.rs
crates/boomdrive/src/carry.rs
crates/boomdrive/src/run.rs
crates/boomdrive/tests/
nix/packages/git-crates.nix
README.md
openspec/specs/work-into-flume/spec.md
openspec/specs/running/spec.md
openspec/specs/family-packages/spec.md
```
