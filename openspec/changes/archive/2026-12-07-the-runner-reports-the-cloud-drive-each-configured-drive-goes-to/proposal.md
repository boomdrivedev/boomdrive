# Proposal

## Why

The runner chooses the drive each launch goes to: the cloud drive that the configured drive of the launch's repository names, by its `cloud_id` or by its link, where an attachment of the host names it, and `local` otherwise (`a-launch-goes-to-the-cloud-drive-its-repositorys-drive-names`). The runner tells no other tool that choice. A tool that must find a drive's places, such as crew reading a partition's runner branch, has to repeat the runner's rule from the configuration, the links file and `host.toml`, and can choose differently. With this change the runner's report on its branch names the drive that each drive's launches go to, so other tools read the runner's choice and make no choice of their own.

## What Changes

- **The hello names the drive that each drive's launches go to.** At each pull, the runner's hello names each drive of the configuration with the drive that its launches name to Flume: the cloud drive's id where the drive's `cloud_id`, else its link, names a drive that an attachment of the host names, and `local` otherwise. The runner reads it by the one rule that a launch reads it by, so the hello and a launch at the same reading agree.
- **The interface carries it.** `boomdrive-control`'s hello gains the field, which round-trips through JSON. A hello's JSON that names no such field reads as naming none. The hosted control plane's hello does not carry it, so the hosted protocol does not change.
- **crew's implementation writes it on the runner's branch.** At every write of `<label>/runner/<host>`, crew's implementation writes a new file, `drive.rec`, under a descriptor that this repository proposes for crew to hold: one `Drive` record that names the drive whose name is the partition's label and the drive that its launches go to. Where no drive of the configuration has the label, the file holds the descriptor alone. A write's commit names the drive whose record it adds, changes or removes.
- **The README says it**: the hello's new field and `drive.rec` on the runner's branch.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `control-plane-interface`: a hello names, for each drive, the drive that its launches go to, and a hello of before reads as naming none.
- `work-into-flume`: every pull's hello names each drive of the configuration with the drive that its launches go to, read by the rule that a launch reads it by.
- `crew-control-plane`: the runner's branch holds `drive.rec`, which names the partition's drive and the drive that its launches go to, at every write of the branch.

## Impact

- `crates/boomdrive-control/src/lib.rs`: the hello's new field.
- `crates/boomdrive/src/carry.rs`: one reading of a configured drive's target, which the launch and the hello both use; `Clones` gives each drive of the configuration with its `cloud_id`.
- `crates/boomdrive-crew/src/write.rs`, `crates/boomdrive-crew/src/read.rs`, `crates/boomdrive-crew/src/lib.rs`: `drive.rec`, its descriptor, its text, its part in a write's commit, and the targets of the latest hello kept for each partition's write.
- Tests: `crates/boomdrive-control/tests/json.rs`, `crates/boomdrive/tests/offers.rs`, `crates/boomdrive/tests/fakes/mod.rs`, `crates/boomdrive-crew/tests/write.rs`, `crates/boomdrive-crew/tests/claims.rs`.
- `README.md`: the control pass's hello and the runner's branch.
- crew: crew reads `drive.rec` once crew holds its descriptor. Until then, crew reads the branch as before, and a branch that holds no `drive.rec`, as an earlier runner writes it, names no drive's target.
- Hosts: on the first report after the upgrade, each runner branch gains `drive.rec` in one commit. A host takes no step by hand.
- Boom: the change carries out `a-launch-goes-to-the-cloud-drive-its-repositorys-drive-names` and proposes the decision `the-runner-reports-the-drive-each-of-its-drives-launches-go-to`.

## Touches

```
crates/boomdrive-control/src/lib.rs
crates/boomdrive-control/tests/json.rs
crates/boomdrive/src/carry.rs
crates/boomdrive/tests/fakes/mod.rs
crates/boomdrive/tests/offers.rs
crates/boomdrive-crew/src/write.rs
crates/boomdrive-crew/src/read.rs
crates/boomdrive-crew/src/lib.rs
crates/boomdrive-crew/tests/write.rs
crates/boomdrive-crew/tests/claims.rs
README.md
openspec/specs/control-plane-interface/spec.md
openspec/specs/work-into-flume/spec.md
openspec/specs/crew-control-plane/spec.md
```
