# Proposal

## Why

A host serves several drives, and the runner names the drive of each launch. No drive of the runner's configuration names a drive in the cloud, so today the runner names the one drive that the host's attachments name, and `local` where they name several. A host attached to one drive sends the places of every one of its drives to that one drive. A host attached to several drives sends every place to `local`. The accepted decision `a-launch-goes-to-the-cloud-drive-its-repositorys-drive-names` replaces that rule: each drive of the configuration names its own drive in the cloud, and each place goes only to the cloud drive that its own drive names, or stays on the host. The narrative `where-each-drives-work-goes` gives the example configurations that this change makes true.

## What Changes

- **A drive of the configuration can name its drive in the cloud.** `[accounts.<account>.drives.<drive>]` can hold `cloud_id`, the drive's id as `host.toml` names it, beside `repositories`. A drive with no `cloud_id` names no drive in the cloud.
- **The local layer can set a drive's `cloud_id`**, on a drive that the managed layer names under the same account, with no rebuild. The local layer's `cloud_id` replaces the managed layer's. A `pin` that holds the key passes it over. A local layer that sets `cloud_id` on a drive that the managed layer does not name is not taken.
- **The Nix module writes `cloud_id`.** `services.boomdrive.accounts.<account>.drives.<drive>.cloud_id` is written into the drive's table of the runner's file where the host sets it, and is absent otherwise.
- **Each launch names the cloud drive of its repository's drive.** At each launch, the runner finds the configured drive that keeps the launch's repository. Where that drive names a `cloud_id` that an attachment of the host names, the launch names `--drive <cloud_id>`. Otherwise the launch names `--drive local`. The runner never names a cloud drive that the launch's own drive does not name. **BREAKING**: a host attached to one drive no longer sends every place to that drive. Each place of a drive with no `cloud_id` stays on the host.
- **A `cloud_id` that no attachment names is said once.** Where a launch's drive names a `cloud_id` that no attachment of the host names, the launch names `local`, and the runner says one line that names the drive and the id, once while they stand. The line for several attached drives goes, since several attached drives are no longer a reason for `local`.
- **The release names the host's move.** Each host that wants its places to keep reaching a drive in the cloud writes that drive's id as `cloud_id` on its own drive, in the Nix module or in `config.local.toml`. The implementing commit carries this as a `Host-move:` footer.
- **The README says it**: the drive's `cloud_id` in the configuration and its local layer, the module's option, and the drive that each launch names.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `configuration`: a drive can hold `cloud_id`, and the local layer can set it on a drive that the managed layer names.
- `work-into-flume`: a launch names the `cloud_id` of its repository's configured drive where an attachment names it, and `local` otherwise; a `cloud_id` that no attachment names is said once while it stands.
- `service-modules`: the module's drive option `cloud_id` is written to the runner's file where it is set.
- `family-packages`: the test that shows a place in an attached drive's store names that drive as the `cloud_id` of the repository's configured drive.

## Impact

- `crates/boomdrive/src/config.rs`: `Drive` holds `cloud_id`; the managed reading takes it; the local layer may set it on a drive that the managed layer names, and a pin can hold it.
- `crates/boomdrive/src/attached.rs`: the drive that a launch names, from the repository's configured drive and the drives that the attachments name, and the line for a `cloud_id` that no attachment names, which replaces `Drive` and `Several`.
- `crates/boomdrive/src/carry.rs`, `crates/boomdrive/src/run.rs`: `Clones` gives the `cloud_id` of the drive that keeps an address; the carrier reads it at each launch's turn.
- `crates/boomdrive/tests/`: `fakes/mod.rs`, `offers.rs`, `family.rs` and `module_files.rs`.
- `nix/modules/options.nix`, `nix/modules/accounts.nix`: the drive option `cloud_id`, and the runner's file written with it. `nix/tests/settings.nix`, `nix/tests/file.nix` and a new rendered file `nix/tests/files/cloud.toml`.
- `README.md`: the configuration, its local layer, the install with nix and the control pass.
- Hosts: the release's notes name the move above. A host that writes no `cloud_id` keeps every new place on the host, in `local`.
- `boomdrive setup` is unchanged: a host that it set up names a drive's `cloud_id` in `config.local.toml`.
- Boom: the change carries out `a-launch-goes-to-the-cloud-drive-its-repositorys-drive-names`, which supersedes `the-runner-launches-into-the-one-drive-its-host-is-attached-to`. It proposes no new claim.

## Touches

```
crates/boomdrive/src/config.rs
crates/boomdrive/src/attached.rs
crates/boomdrive/src/carry.rs
crates/boomdrive/src/run.rs
crates/boomdrive/tests/
nix/modules/options.nix
nix/modules/accounts.nix
nix/tests/settings.nix
nix/tests/file.nix
nix/tests/files/cloud.toml
README.md
openspec/specs/configuration/spec.md
openspec/specs/work-into-flume/spec.md
openspec/specs/service-modules/spec.md
openspec/specs/family-packages/spec.md
```
