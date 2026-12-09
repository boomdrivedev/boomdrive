# Proposal

## Why

The runner leaves a repository of its drives unkept, and only its own lines on the host say so. A folder at the repository's container that is no clone the runner made is left, and no clone is made over it. A repository that moved on GitHub keeps its old address in its clone, so a clone moved to the new address's folder is such a folder. A clone the forge refuses is named not cloned. On 2026-12-07 a bolt of madswan's waited a day with no launch, because its repository had moved, and nothing that crew or the rail reads said why. The accepted decision `the-runner-reports-each-repository-it-leaves-and-why` asks that the runner's hello and its records on its runner branch name each repository of its drives that it does not keep, and why.

## What Changes

- **A left folder says why.** A pass that finds a folder at a configured repository's container that is not that repository's clone names one of two causes. Where the folder's bare repository records, under `boomdrive.address`, another repository's address, the line says that the folder is a clone the runner made of that repository. Otherwise the line stays as it is: the folder is not a clone the runner made. The runner still leaves the folder as it is and follows no move.
- **The runner's status names each folder it leaves.** `<data>/status.json` gains `folders_left`: for each kept repository whose container holds a folder the runner leaves, its address, the folder, and the repository that the folder's clone records, where it records another. The entry leaves once the repository's clone stands, its clone fails to be made, or the repository is no longer kept. `boomdrive status` prints one line for each, in the pass's words, after the repositories not cloned.
- **The hello names each repository it does not keep, and why.** At each pull, the hello names each drive of the configuration with each repository of it whose clone is not made and that the runner's status names: not cloned, with the words the pass named the failure with, or left, with the folder and why. A repository whose clone is made is never named. The `why` is the words of the pass's own line after the address, so the hello, the lines and `boomdrive status` never name one repository differently.
- **The interface carries it.** `boomdrive-control`'s hello gains `unkept`, which round-trips through JSON. A hello's JSON that lacks it reads as naming none. The hosted control plane's hello does not carry it, so the hosted protocol does not change.
- **crew's implementation writes it on the runner's branch.** At every write of `<label>/runner/<host>`, crew's implementation writes a new file, `unkept.rec`, under a descriptor that this repository proposes for crew to hold: one `Unkept` for each repository of the partition's drive that the latest hello names, with its `Why`. Where none is named, the file holds its descriptor alone. A write's commit names `unkept <address>` where it adds, changes or removes a record.
- **The README says it**: the left folder's two causes, `folders_left` in the status, the hello's new field, and `unkept.rec` on the runner's branch.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `clones`: a folder at a configured repository's container whose clone records another repository's address is named as a clone of that repository.
- `status`: the status names each folder the runner leaves at a kept repository's container, and `boomdrive status` prints each.
- `control-plane-interface`: a hello names, for each drive, each repository that the runner does not keep, with why, and a hello of before reads as naming none.
- `work-into-flume`: every pull's hello names each drive's repositories that the runner does not keep, with why, as the runner's status names them.
- `crew-control-plane`: the runner's branch holds `unkept.rec`, which names each repository of the partition's drive that the runner does not keep, with why, at every write of the branch.

## Impact

- `crates/boomdrive/src/clone.rs`: the address that a folder's bare repository records, where it records another repository's.
- `crates/boomdrive/src/pass.rs`: the left folder's line by its cause, and its entry in the status, set and removed as the keep finds the repository.
- `crates/boomdrive/src/status.rs`: `folders_left`, its line, the words each entry's line gives after its address, and `boomdrive status`'s printing of it.
- `crates/boomdrive/src/carry.rs` and `crates/boomdrive/src/run.rs`: `Clones::unkept`, which `Configured` gives from the runner's status read at the control pass, and the hello's `unkept`.
- `crates/boomdrive-control/src/lib.rs`: the hello's new field and its type.
- `crates/boomdrive-crew/src/write.rs`, `crates/boomdrive-crew/src/read.rs`, `crates/boomdrive-crew/src/lib.rs`: `unkept.rec`, its descriptor, its text, its part in a write's commit, and the unkept repositories of the latest hello kept for each partition's write.
- Every `Hello` literal of `crates/boomdrive-hosted` names `unkept`. The hosted protocol and its schemas do not change.
- Tests: `crates/boomdrive/tests/clones.rs`, `crates/boomdrive/tests/status.rs`, `crates/boomdrive/tests/status-cases/`, `crates/boomdrive/tests/offers.rs`, `crates/boomdrive/tests/fakes/mod.rs`, `crates/boomdrive/tests/control.rs`, `crates/boomdrive-control/tests/json.rs`, `crates/boomdrive-crew/tests/write.rs`, `crates/boomdrive-crew/tests/claims.rs`, `crates/boomdrive-crew/tests/common/mod.rs`.
- `README.md`: the keeping pass, the runner's status, and the runner's branch.
- crew: crew's bolts name an unkept repository once crew holds the descriptor of `unkept.rec` and reads it, in a change of crew's own. Until then crew reads the branch as before, and a branch with no `unkept.rec`, as an earlier runner writes it, names none.
- Hosts: on the first report after the upgrade, each runner branch gains `unkept.rec` in one commit. A host takes no step by hand. On a rollback, an earlier release reads a status that holds `folders_left` as not the runner's status, names it, and writes it whole again at its next pass.
- Boom: the change carries out the decision `the-runner-reports-each-repository-it-leaves-and-why`.

## Touches

```
crates/boomdrive/src/clone.rs
crates/boomdrive/src/pass.rs
crates/boomdrive/src/status.rs
crates/boomdrive/src/carry.rs
crates/boomdrive/src/run.rs
crates/boomdrive/tests/clones.rs
crates/boomdrive/tests/status.rs
crates/boomdrive/tests/status-cases/
crates/boomdrive/tests/offers.rs
crates/boomdrive/tests/fakes/mod.rs
crates/boomdrive/tests/control.rs
crates/boomdrive-control/src/lib.rs
crates/boomdrive-control/tests/json.rs
crates/boomdrive-hosted/src/
crates/boomdrive-hosted/tests/
crates/boomdrive-crew/src/write.rs
crates/boomdrive-crew/src/read.rs
crates/boomdrive-crew/src/lib.rs
crates/boomdrive-crew/tests/write.rs
crates/boomdrive-crew/tests/claims.rs
crates/boomdrive-crew/tests/common/mod.rs
README.md
openspec/specs/clones/spec.md
openspec/specs/status/spec.md
openspec/specs/control-plane-interface/spec.md
openspec/specs/work-into-flume/spec.md
openspec/specs/crew-control-plane/spec.md
```
