# Proposal

## Why

Two changes met at the merge of `main` into the bolt `the-runner-clones-each-drives-registered-repositories`. On `main`, every pull's hello names each drive of the configuration with the drive its launches go to, read as a launch reads it: by the drive's `cloud_id`, else by its link. On the bolt, the runner links no drive by its name: a drive that names no `cloud_id` takes the cloud drive that registers the most of its repositories, and `drive-links.json` goes. The merge reads the hello's targets as the bolt's launch does, but the spec's requirement of the hello still says "else its link", and one of its scenarios is a drive linked by its name. With this change the spec says what the merged runner does.

## What Changes

- **The hello reads each drive's target by the cloud drive it takes.** The requirement "Every pull's hello names the cloud drive each drive names or takes" replaces "Every pull's hello names the drive each drive's launches go to": it names the drive's `cloud_id`, else the cloud drive it takes, with the scenarios "A taken drive's target" and "No drive's target is a cloud drive by its name", which holds a drive that no cloud drive registers going to `local`.
- **The code.** `target_of` in `crates/boomdrive/src/carry.rs` reads a configured drive's target from its cloud drive and the attachments alone, with no links and no line said, and `Configured::configured()` gives each drive's `Drive::cloud()`, as `drive_of` does. The merge commit made both, since the bolt had no links left to call.
- **The README** says no line of a link at the hello.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `work-into-flume`: the requirement "Every pull's hello names the drive each drive's launches go to" is replaced by "Every pull's hello names the cloud drive each drive names or takes", which reads a drive's target by its `cloud_id`, else the cloud drive it takes, never by a link.

## Impact

- `crates/boomdrive/src/carry.rs`: `target_of`, `Configured::configured()`, a unit of `configured()` over the registered layer.
- `crates/boomdrive/tests/offers.rs`, `crates/boomdrive/tests/fakes/mod.rs`: the hello's test of a taken drive, and of a drive that no cloud drive registers; the fake's `configured()` gives the cloud drive a drive took.
- `README.md`: the control pass's hello.
- Hosts: none. No host takes a step by hand.
- Boom: the change carries out the newest version of `a-launch-goes-to-the-cloud-drive-its-repositorys-drive-names`, which takes no drive by its name, and `the-runner-reports-the-drive-each-of-its-drives-launches-go-to`, whose statement holds as written.

## Touches

```
crates/boomdrive/src/carry.rs
crates/boomdrive/tests/fakes/mod.rs
crates/boomdrive/tests/offers.rs
README.md
openspec/specs/work-into-flume/spec.md
```
