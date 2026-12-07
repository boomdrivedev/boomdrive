# Verify: the-runner-reports-the-cloud-drive-each-configured-drive-goes-to

The work on `change/the-runner-reports-the-cloud-drive-each-configured-drive-goes-to`
at `dfae94a3`, cut from `bolt/the-runner-reports-each-drives-cloud-drive`
(`03ce0e98`), passes the whole checks. OpenSpec finds every task done and
the change valid under `--strict`, and the code meets each requirement and
scenario of the three delta specs. The change is archived.

## The whole checks

`devenv shell -- sluice exec main -- moon run :#check-static :#check-fast`,
run once on the branch as it stood: exit 0, "Tasks: 41 completed
(30 cached)", in 3m 45s.

Eleven tasks ran: `boomdrive:lint`, `boomdrive:typecheck`,
`boomdrive:test`, `nix:typecheck`, `nix:test`, `root:changes`,
`root:commits`, `root:format`, `root:toolchain`, `site:install` and
`site-address:install`. moon took the other thirty from its cache, since
their inputs had not changed since an earlier run of them on this branch,
and replayed their outcomes. Every task passed.

- `boomdrive`: format, lint (clippy -D warnings) and type check passed.
  Tests: 878 run, 878 passed. Among them:
  `parts each_part_on_its_own_timer` (0.232s), `offers each_drives_target`,
  `a_linked_drives_target`, `the_hello_and_the_launch_agree`,
  `an_attachment_made_while_the_runner_runs_names_its_target_at_the_next_pull`,
  `no_listener no_listener_in_the_code`, `no_listener a_listener_is_seen`
  and `carry::tests::each_configured_drive_with_its_cloud_id`.
- `boomdrive-control`: format, lint, type check, tests: 48 run, 48 passed.
- `boomdrive-crew`: format, lint, type check, tests: 197 run, 197 passed.
- `boomdrive-hosted`: format, lint, type check, tests: 234 run, 234 passed.
- `nix`: format, lint, type check, Mac scripts (`mac-sh`) and tests
  ("every case holds") passed.
- `root`: format, toolchain, specs (31 passed, 0 failed), changes,
  commits, releases, install, versions and workflow passed.
- `site`: install, check, build, tests and workflow passed.
- `site-address`: install, format, lint, type check and tests passed.
- `models`: type check passed.

moon warned that it could not store blobs in its shared local cache, and
could not package seven tasks' outputs, from sluice's sandbox. That
affects only the cache. No task failed because of it.

## OpenSpec

- `devenv shell -- openspec instructions apply --change the-runner-reports-the-cloud-drive-each-configured-drive-goes-to --json`:
  state `all_done`, 12 of 12 tasks done.
- `devenv shell -- openspec validate the-runner-reports-the-cloud-drive-each-configured-drive-goes-to --strict`:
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
  "Carrying the control plane's work" (lines 1301 to 1587).
- 5.2: `no_listener_in_the_code` holds that the lock names no crate that
  only serves, and that no package takes `hyper`, `hyper-util` or
  `hyper-rustls` unless it is one of the HTTP clients `reqwest`,
  `hyper-util` and `hyper-rustls`. `a_listener_is_seen` finds
  `a-server takes hyper` in a lock of its own. Both passed. This reads
  `running`'s scenario "No listener in the code" as that scenario says it,
  and the spec does not change.
- 5.3: `each_part_on_its_own_timer` holds `home`'s first pull until
  `work`'s pass has ticked its inbox, and only then moves the paused
  clock: half an hour for `work`'s hastened pass, and two hours for
  `home`'s. `work`'s lease expires an hour on by the wall clock. The test
  passed under the whole checks' load in 0.232s. The runner's code does
  not change.

## The specs

### control-plane-interface

| Requirement | Scenario | Met by |
|---|---|---|
| A hello names the drive each drive's launches go to, and reads with none where it names none | A hello naming each drive's target | `tests/json.rs` `a_hello` (`home` to `drv-a`, `work` to `local`, round-trips): passed |
| | A hello from before its targets | `a_report_from_before_reads` (`targets` empty): passed |

`Hello::targets` is `#[serde(default)]` and always written.
`INTERFACE_VERSION` stays 1.

### work-into-flume

| Requirement | Scenario | Met by |
|---|---|---|
| Every pull's hello names the drive each drive's launches go to | Each drive's target | `tests/offers.rs` `each_drives_target` (`home` to `drv-a`, `work` to `local`, `garden` with no clone made to `local`, no line naming `drv-b`): passed |
| | A linked drive's target | `a_linked_drives_target` (`afterthought` to `drv-b`): passed |
| | The hello and the launch agree | `the_hello_and_the_launch_agree` (hello `home` to `drv-a`, launch `--drive drv-a`): passed |
| | An attachment made while the runner runs | `an_attachment_made_while_the_runner_runs_names_its_target_at_the_next_pull` (`local`, then `drv-a`): passed |

The pull sets `hello.targets` from `Clones::configured()`, which gives
every drive of the configuration in its order, whether its clones are
made or not (`carry::tests::each_configured_drive_with_its_cloud_id`:
passed). It reads the attachments once and calls `target_of` with the
pass's `say`.

### crew-control-plane

| Requirement | Scenario | Met by |
|---|---|---|
| drive.rec names the drive the partition's launches go to | A drive's target | `tests/write.rs` `a_drives_target` (descriptor byte for byte, `Drive: home`, `Target: drv-a`, no `work`, `recfix --check`): passed |
| | A target that changes | `a_target_that_changes` (subject `drive home`, then `Target: drv-a`): passed |
| | A claim names the drive's target | `tests/claims.rs` `a_claim_names_the_drives_target`: passed |
| A partition whose label names no drive names no target | A label no drive has, and no target | `a_label_no_drive_has_and_no_target` (descriptor alone; the one line naming `home`'s drive): passed |

`Texts::drive` is written at every write, after `repositories.rec`.
`what` names `drive <label>` after `repositories` and before `previews`
(`write::tests::a_target_that_changes_is_named_drive`: passed), and
`read::FILES` names `drive.rec`.

## Outcome

The whole checks pass, every task is done, the change is valid under
`--strict`, and every requirement and scenario of its specs is met. The
change is archived with `openspec archive --yes`.
