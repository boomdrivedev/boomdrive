# Verify: the-runner-reports-the-cloud-drive-each-configured-drive-goes-to

The work on `change/the-runner-reports-the-cloud-drive-each-configured-drive-goes-to`
at `dfc77984`, cut from `bolt/the-runner-reports-each-drives-cloud-drive`
(`03ce0e98`), does not pass the whole checks. One test of the runner's
crate fails, `boomdrive::no_listener no_listener_in_the_code`, and the run
stops there. OpenSpec finds every task done and the change valid under
`--strict`. The code meets each requirement and scenario of the three
delta specs, but the runner's four new hello tests in `tests/offers.rs`
did not run. The change is not archived.

## The whole checks

`devenv shell -- sluice exec main -- moon run :#check-static :#check-fast`,
run once on the branch as it stood: exit 1, `boomdrive:test` failed
("Process cargo failed: exit code 100"), and moon stopped the run.

The failure, as nextest gave it:

```
FAIL [   0.043s] (574/878) boomdrive::no_listener no_listener_in_the_code
thread 'no_listener_in_the_code' panicked at crates/boomdrive/tests/no_listener.rs:91:5:
assertion `left == right` failed
  left: ["hyper"]
 right: []
Summary [  17.354s] 591/878 tests run: 590 passed (1 leaky), 1 failed, 0 skipped
warning: 287/878 tests were not run due to test failure
```

The test holds `no-connection-comes-in-to-a-host`: the workspace's
`Cargo.lock` names no HTTP or WebSocket server crate. `Cargo.lock` now
names `hyper` 1.13.1. This change does not touch `Cargo.lock` or any
`Cargo.toml`. `hyper` came in with the bolt's base, at `4a0178c0`
("fix(nix): the set takes flume v0.46.0"). That commit moved the weir
crates to `5d17713`, and with them it added `reqwest`, `hyper`,
`hyper-util`, `hyper-rustls`, `tower` and `tower-http` to the lock.
`4a0178c0` is also on `main`. No gate runs a test, so the failure
landed there.

Each other task's outcome in the same run:

- `boomdrive`: format, lint (clippy -D warnings) and type check passed.
  Tests: 591 of 878 ran, 590 passed and 1 failed. The other 287 were
  cancelled, among them every test of `tests/offers.rs` this change
  adds. `carry::tests::each_configured_drive_with_its_cloud_id` passed.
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

moon warned that it could not package task outputs into
`.moon/cache/outputs` from sluice's sandbox. That affects only the cache's
archive. No task failed because of it.

## OpenSpec

- `openspec instructions apply --change the-runner-reports-the-cloud-drive-each-configured-drive-goes-to --json`:
  state `all_done`, 10 of 10 tasks done.
- `openspec validate the-runner-reports-the-cloud-drive-each-configured-drive-goes-to --strict`:
  `Change 'the-runner-reports-the-cloud-drive-each-configured-drive-goes-to' is valid`.
- `root:changes` passed in the run above, so the change archives cleanly
  into a scratch copy of the specs.

## Tasks

- 1.2: against `03ce0e98`, the branch changes nothing under
  `crates/boomdrive-hosted/protocol`, `crates/boomdrive-hosted/src/protocol`
  or `protocol/`. Of `crates/boomdrive-hosted`, it changes only
  `tests/plane.rs`, whose `Hello` names `targets` empty.
- 2.2: the offer's turn and the pull both read a drive's target by
  `carry::target_of`, which calls `Links::cloud_drive` and then
  `attached::target_in`. `Unattached::read` stays at the launch alone.
  The comment at the pull's call names
  `a-launch-goes-to-the-cloud-drive-its-repositorys-drive-names`. A
  repository that no drive keeps still goes to `local`:
  `map_or(Target::Local, …)` gives what `target_in(named, None)` gave.
- 4.1: `grep -n 'drive.rec' README.md` lists lines 1548 and 1567, in
  "Carrying the control plane's work". The control pass's hello list
  (lines 1386-1395) names each drive's target.
- The design's decision is proposed to Boom as
  `the-runner-reports-the-drive-each-of-its-drives-launches-go-to`
  (`f3288e30cdf2`, proposed, not yet accepted).

## The specs

### control-plane-interface

| Requirement | Scenario | Met by |
|---|---|---|
| A hello names the drive each drive's launches go to, and reads with none where it names none | A hello naming each drive's target | `tests/json.rs` `a_hello` (`home` to `drv-a`, `work` to `local`, round-trips): passed |
| | A hello from before its targets | `a_report_from_before_reads` (`targets` empty): passed |

### work-into-flume

| Requirement | Scenario | Met by |
|---|---|---|
| Every pull's hello names the drive each drive's launches go to | Each drive's target | `tests/offers.rs` `each_drives_target`: cancelled, not run |
| | A linked drive's target | `a_linked_drives_target`: cancelled, not run |
| | The hello and the launch agree | `the_hello_and_the_launch_agree`: cancelled, not run |
| | An attachment made while the runner runs | `an_attachment_made_while_the_runner_runs_names_its_target_at_the_next_pull`: cancelled, not run |
| | (a drive none of whose clones is made, in configuration order) | `carry::tests::each_configured_drive_with_its_cloud_id`: passed |

The code meets each scenario. The pull sets `hello.targets` from
`Clones::configured()`, which gives every drive of `config.drives()`,
whether its clones are made or not. It reads the attachments once, calls
`target_of` with the pass's `say`, and so says each link's line and no
line of `Unattached`. Each test above asserts its scenario as written,
but none of the four ran in this verify.

### crew-control-plane

| Requirement | Scenario | Met by |
|---|---|---|
| drive.rec names the drive the partition's launches go to | A drive's target | `tests/write.rs` `a_drives_target` (descriptor byte for byte, `Drive: home`, `Target: drv-a`, no `work`, `recfix --check`): passed |
| | A target that changes | `a_target_that_changes` (subject `drive home`, then `Target: drv-a`): passed |
| | A claim names the drive's target | `tests/claims.rs` `a_claim_names_the_drives_target`: passed |
| | (the text, and `what` naming `drive home` alone) | `write::tests` `a_drives_target_text`, `a_target_that_changes_is_named_drive`: passed |
| A partition whose label names no drive names no target | A label no drive has, and no target | `a_label_no_drive_has_and_no_target` (descriptor alone; one line names `home`'s drive): passed; `write::tests::a_label_with_no_target_is_the_descriptor_alone`: passed |

`read::FILES` names `drive.rec`. `Texts::by_path` writes it after
`repositories.rec`, and `what` names `drive <label>` after `repositories`
and before `previews`. `the_first_report` now expects
`…, repositories example/crew example/kit, drive home`. Both a claim's
write and a withdrawal's write call `claim_texts`, which writes
`drive.rec` from the hello the pull was handed.

## Outcome

The whole checks fail: `boomdrive::no_listener no_listener_in_the_code`
finds `hyper` in `Cargo.lock`. The cause is the bolt's base (`4a0178c0`,
the weir crates at `5d17713`), not this change. The run stopped there, so
287 of the runner's tests did not run, the four new hello tests of
`tests/offers.rs` among them, and `nix:test` did not finish. The change is
not archived, and goes back with this report.
