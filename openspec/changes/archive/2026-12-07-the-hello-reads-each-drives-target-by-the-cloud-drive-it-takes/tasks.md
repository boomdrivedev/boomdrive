# Tasks

## 1. The hello reads each drive's target by the cloud drive it takes

- [x] 1.1 `target_of` in `crates/boomdrive/src/carry.rs` takes a `ConfiguredDrive` and the drives the attachments name, read once, and gives `attached::target_in` the drive's cloud drive where it names or takes one, with no links and no line said; the offer's turn and the pull call it, and `Unattached::read` stays at the launch alone. `Configured::configured()` gives each drive's `Drive::cloud()`, as `drive_of` does. A unit of `carry.rs`, `a_configured_drive_with_the_cloud_drive_it_takes`, reads `afterthought`, which names no `cloud_id` and whose repository `drv-b` registers, as going to `drv-b` from both `configured()` and `drive_of` (design Decisions 1 and 2). True when `devenv shell -- cargo test -p boomdrive --lib carry::tests::a_configured_drive_with_the_cloud_drive_it_takes` passes.
- [x] 1.2 `FakeClones::configured()` in `crates/boomdrive/tests/fakes/mod.rs` gives each drive the `cloud_id` set for it, else the cloud drive it took at the last read of the registered layer, as its `drive_of` does. `crates/boomdrive/tests/offers.rs` holds `a_taken_drives_target` and `no_drives_target_is_a_cloud_drive_by_its_name`, covering the work-into-flume scenarios "A taken drive's target" and "No drive's target is a cloud drive by its name" as written, and no test of a drive linked by its name. True when `devenv shell -- cargo test -p boomdrive --test offers` passes.

## 2. The README says it

- [x] 2.1 `README.md`'s control pass says the hello reads each drive's target by its `cloud_id`, else the cloud drive it takes, and says no line of a link. True when `grep -n 'link it makes' README.md` prints nothing, and `sluice exec main -- moon run root:format` passes.

## 3. The change

- [x] 3.1 The change archives alone into a scratch copy of the specs, each spec it writes passing OpenSpec's strict check (`open-changes-archive-cleanly`). True when `sluice exec main -- moon run root:changes` passes.
