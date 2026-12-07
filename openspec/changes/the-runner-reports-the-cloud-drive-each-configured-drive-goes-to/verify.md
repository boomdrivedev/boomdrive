# Verify: the-runner-reports-the-cloud-drive-each-configured-drive-goes-to

The work on `change/the-runner-reports-the-cloud-drive-each-configured-drive-goes-to`
at `7922b584`, cut from `bolt/the-runner-reports-each-drives-cloud-drive`
(`03ce0e98`), does not pass the whole checks. One test of the runner's
crate fails, `boomdrive::parts each_part_on_its_own_timer`, which waited
60 seconds for a pull and got none. The run stopped there. Every other test
of every crate passed, and so did the runner's four new hello tests and its
lock check. OpenSpec finds every task done and the change valid under
`--strict`, and the code meets each requirement and scenario of the three
delta specs. The change is not archived.

## The whole checks

`devenv shell -- sluice exec main -- moon run :#check-static :#check-fast`,
run once on the branch as it stood: exit 1, `boomdrive:test` failed
("Process cargo failed: exit code 100"), and moon stopped the run.

The failure, as nextest gave it:

```
SLOW [> 60.000s] (───────) boomdrive::parts each_part_on_its_own_timer
FAIL [  60.036s] (878/878) boomdrive::parts each_part_on_its_own_timer
thread 'each_part_on_its_own_timer' panicked at crates/boomdrive/tests/held/mod.rs:287:43:
a pull made: Timeout
thread '<unnamed>' panicked at .../tokio-1.54.1/src/runtime/time/entry.rs:534:9:
A Tokio 1.x context was found, but it is being shutdown.
Summary [  75.198s] 878 tests run: 877 passed, 1 failed, 0 skipped
```

`Heard::pull` waits `PATIENCE`, 60 seconds, for a part's next pull. The
test runs both parts on a paused clock and moves it a second at a time.
This change touches neither `tests/parts.rs` nor `tests/held/`. Run alone
afterwards, the test passed in 0.25 seconds
(`devenv shell -- cargo nextest run -p boomdrive --test parts each_part_on_its_own_timer`).
It fails only under the whole run's load, with `nix:test` running beside it.
That single run is not part of the whole checks, and it does not change
their outcome.

Each other task's outcome in the same run:

- `boomdrive`: format, lint (clippy -D warnings) and type check passed.
  Tests: all 878 ran, 877 passed and 1 failed. Among those that passed:
  `offers each_drives_target`, `a_linked_drives_target`,
  `the_hello_and_the_launch_agree`,
  `an_attachment_made_while_the_runner_runs_names_its_target_at_the_next_pull`,
  `no_listener no_listener_in_the_code`, `no_listener a_listener_is_seen`
  and `carry::tests::each_configured_drive_with_its_cloud_id`.
- `boomdrive-control`: format, lint, type check, tests: 48 passed.
- `boomdrive-crew`: format, lint, type check, tests: 197 passed.
- `boomdrive-hosted`: format, lint, type check, tests: 234 passed.
- `nix`: format, lint, type check and Mac scripts (`mac-sh`) passed.
  `nix:test` was still running when moon stopped the run, so it has no
  outcome.
- `root`: format, toolchain, specs, changes, commits, releases, install,
  versions and workflow passed.
- `site`: check, build, tests and workflow passed.
- `site-address`: format, lint, type check and tests passed.
- `models`: type check passed.

moon warned that it could not store blobs in its shared local cache from
sluice's sandbox. That affects only the cache. No task failed because of
it.

## OpenSpec

- `openspec instructions apply --change the-runner-reports-the-cloud-drive-each-configured-drive-goes-to --json`:
  state `all_done`, 11 of 11 tasks done.
- `openspec validate the-runner-reports-the-cloud-drive-each-configured-drive-goes-to --strict`:
  `Change 'the-runner-reports-the-cloud-drive-each-configured-drive-goes-to' is valid`.
- `root:changes` passed in the run above, so the change archives cleanly
  into a scratch copy of the specs.

## Tasks

- 1.2: against `03ce0e98`, the branch changes nothing under
  `crates/boomdrive-hosted/protocol`, `crates/boomdrive-hosted/src/protocol`
  or `protocol/`.
- 2.2: the offer's turn and the pull both read a drive's target by
  `carry::target_of`, which calls `Links::cloud_drive` and then
  `attached::target_in`. `Unattached::read` stays at the launch alone, so
  the pull says no line of an unattached `cloud_id`. The comment at the
  pull's call names
  `a-launch-goes-to-the-cloud-drive-its-repositorys-drive-names`. A
  repository that no drive keeps still goes to `local`.
- 4.1: `grep -n 'drive.rec' README.md` lists lines 1548 and 1567, in
  "Carrying the control plane's work" (from line 1301).
- 5.2: `no_listener_in_the_code` still holds that the lock names no crate
  that only serves, and now also holds `served(&lock)` empty: no package
  takes `hyper`, `hyper-util` or `hyper-rustls` unless it is one of the
  HTTP clients `reqwest`, `hyper-util` and `hyper-rustls`.
  `a_listener_is_seen` finds `a-server takes hyper` in a lock of its own.
  Both passed. This reads `running`'s scenario "No listener in the code"
  ("the crate depends on no HTTP or WebSocket server") as that scenario
  says it, and the spec does not change.

## The specs

### control-plane-interface

| Requirement | Scenario | Met by |
|---|---|---|
| A hello names the drive each drive's launches go to, and reads with none where it names none | A hello naming each drive's target | `tests/json.rs` `a_hello` (`home` to `drv-a`, `work` to `local`, round-trips): passed |
| | A hello from before its targets | `a_report_from_before_reads` (`targets` empty): passed |

### work-into-flume

| Requirement | Scenario | Met by |
|---|---|---|
| Every pull's hello names the drive each drive's launches go to | Each drive's target | `tests/offers.rs` `each_drives_target` (`home` to `drv-a`, `work` to `local`, `garden` with no clone made to `local`, no line naming `drv-b`): passed |
| | A linked drive's target | `a_linked_drives_target` (`afterthought` to `drv-b`): passed |
| | The hello and the launch agree | `the_hello_and_the_launch_agree` (hello `home` to `drv-a`, launch `--drive drv-a`): passed |
| | An attachment made while the runner runs | `an_attachment_made_while_the_runner_runs_names_its_target_at_the_next_pull` (`local`, then `drv-a`): passed |
| | (a drive none of whose clones is made, in configuration order) | `carry::tests::each_configured_drive_with_its_cloud_id`: passed |

The pull sets `hello.targets` from `Clones::configured()`, which gives
every drive of the configuration, whether its clones are made or not. It
reads the attachments once and calls `target_of` with the pass's `say`.

### crew-control-plane

| Requirement | Scenario | Met by |
|---|---|---|
| drive.rec names the drive the partition's launches go to | A drive's target | `tests/write.rs` `a_drives_target` (descriptor byte for byte, `Drive: home`, `Target: drv-a`, no `work`, `recfix --check`): passed |
| | A target that changes | `a_target_that_changes` (subject `drive home`, then `Target: drv-a`): passed |
| | A claim names the drive's target | `tests/claims.rs` `a_claim_names_the_drives_target`: passed |
| A partition whose label names no drive names no target | A label no drive has, and no target | `a_label_no_drive_has_and_no_target` (descriptor alone; the one line naming `home`'s drive): passed |

## Outcome

The whole checks fail: `boomdrive::parts each_part_on_its_own_timer`
panicked at `crates/boomdrive/tests/held/mod.rs:287:43` with
"a pull made: Timeout". The test passes alone and this change does not
touch it, but it failed in the one run of the whole checks. The run
stopped there, so `nix:test` did not finish. The work otherwise holds:
every task is done, the change is valid, and every scenario's test passed.
The change is not archived, and goes back with this report.
