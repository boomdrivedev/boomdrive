# Design

## Context

See proposal.md, Why. `main` added one reading of a configured drive's target, `target_of` in `crates/boomdrive/src/carry.rs`, which the launch and the hello both call, over `Links::cloud_drive`. The bolt removed `crates/boomdrive/src/links.rs`: a configured drive's cloud drive is `Drive::cloud()`, its `cloud_id`, else the cloud drive it takes from the registered layer, read again at each pass, and `Clones::drive_of` gives it.

Claims this design relies on:

- `a-launch-goes-to-the-cloud-drive-its-repositorys-drive-names`, its newest version: a drive's cloud drive is its `cloud_id`, else the attached drive that registers the most of its repositories, never one of its name.
- `the-runner-reports-the-drive-each-of-its-drives-launches-go-to`: the hello names the drive each drive's launches go to. Its statement names no link, so it holds as written.

The design makes no decision of its own: it reconciles the two changes by the rule that both claims already give.

## Decisions

### 1. One reading, with no links

`target_of` takes the configured drive and the attachments read once, and gives `attached::target_in` the drive's cloud drive, where it names or takes one. It says no line: the bolt's launch said none but `Unattached::read`'s, and the hello says none of an unattached cloud id. The launch and the hello still read the target by it alone.

### 2. `configured()` gives the cloud drive a drive takes

`Configured::configured()` gives each drive's `Drive::cloud()`, as `drive_of` gives it, so the hello and a launch at the same reading agree for a drive that takes its cloud drive. It gives each drive of `Configured`, which holds the drives of the attachments' own beside the configuration's, as the hello's `drives` does.

## Risks / Trade-offs

- A drive that the previous runner linked by name and that no cloud drive registers goes to `local` in the hello, as its launches do. The bolt's own release note names the host's step for it.
