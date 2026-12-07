# Verify

The change at `a001b807` on `change/the-runner-clones-the-repositories-its-attachments-give-each-drive`.

## Outcome

**Not archived.** The whole checks fail: `check-static` passes, and `check-fast` fails on `boomdrive:test`, in the test `boomdrive::no_listener no_listener_in_the_code`. That test fails because `Cargo.lock` holds `hyper`. This change does not write `Cargo.lock`. `hyper` came in with `4a0178c0` (`fix(nix): the set takes flume v0.46.0`), which is already on `main` at this branch's base, `03ce0e98`. So `main` fails the test too. OpenSpec's checks pass, and the work meets every requirement and scenario of the change's specs.

## The whole checks

The whole checks ran once, as the repository's instructions name them, through sluice: `devenv shell -- sluice exec main -- sh -c 'moon run :#check-static --summary; moon run :#check-fast --summary'`.

| layer | exit | outcome |
|---|---|---|
| `check-static` | 0 | every task passes |
| `check-fast` | 1 | `boomdrive:test` fails on `boomdrive::no_listener no_listener_in_the_code`; moon stopped the run there |

`boomdrive:test` fails:

```
FAIL [   0.054s] (613/928) boomdrive::no_listener no_listener_in_the_code
thread 'no_listener_in_the_code' panicked at crates/boomdrive/tests/no_listener.rs:91:5:
assertion `left == right` failed
  left: ["hyper"]
 right: []
Summary [  16.582s] 630/928 tests run: 629 passed, 1 failed, 0 skipped
warning: 298/928 tests were not run due to test failure
```

The test (`no-connection-comes-in-to-a-host`) reads the workspace's `Cargo.lock` and refuses each crate that serves HTTP or WebSockets, `hyper` among them. `Cargo.lock` at `a001b807` names `hyper`. `git log -S'name = "hyper"' -- Cargo.lock` finds `4a0178c0` as the commit that added it. That commit is an ancestor of `03ce0e98`, which is this branch's base and the tip of `origin/main`, and `03ce0e98`'s `Cargo.lock` names `hyper` too. The change does not change `Cargo.lock` or any `Cargo.toml`.

`check-static` passes every task: each crate's format, lint and type check (`boomdrive:lint` among them, which task 3.8 fixed), `nix:format`, `nix:lint`, `nix:typecheck`, `root:format`, `root:workflow`, `site:check`, `site:workflow`, `site-address:format`, `site-address:lint`, `site-address:typecheck` and `models:typecheck`.

In `check-fast`, these pass: `boomdrive-control:test` (48 passed), `boomdrive-crew:test` (190 passed), `boomdrive-hosted:test` (234 passed), `root:changes`, `root:specs` (31 passed, 0 failed), `root:commits`, `root:versions`, `root:toolchain`, `root:releases`, `root:install`, `nix:mac-sh`, `site:build`, `site:test`, `site-address:test`, and every task cached from `check-static`. `nix:test` was running when `boomdrive:test` failed, and gave no outcome.

In `boomdrive:test`, cargo-nextest stopped after the failure, and 298 of 928 tests did not run. Of this change's tests, these pass: every unit test of `src/registered.rs` (the reading, the placement, the naming, the lines, `every_drive_of_its_own_is_named_once_and_in_form` and `the_folder_as_it_was`), `carry::tests::a_registered_repositorys_launch_names_its_cloud_drive`, `pass::a_registered_layer_not_read_holds_back`, `a_registered_repository_is_not_given` and `a_drive_of_the_attachments_own_is_not_given` (in `src/given.rs` and `tests/cloud_drives.rs`), `a_token_for_a_registered_repository` and `a_repository_registered_nowhere` (`tests/forge_tokens.rs`), and `status_cases`. These did not run: every test of `tests/registered.rs` (`cloned_at_the_next_pass` and the other tests of the running runner, the let go, the broken `host.toml` and the written nowhere), `said_once_by_the_runner`, `a_fault_said_once_by_the_runner`, and the change's tests in `tests/status.rs` (`a_clone_the_forge_refuses`, `made_at_a_later_pass`, `no_longer_kept`, `as_json`, `a_repository_not_cloned_printed`).

## OpenSpec

- `openspec instructions apply --change the-runner-clones-the-repositories-its-attachments-give-each-drive --json`: state `all_done`, 18 of 18 tasks complete.
- `openspec validate the-runner-clones-the-repositories-its-attachments-give-each-drive --strict`: `Change 'the-runner-clones-the-repositories-its-attachments-give-each-drive' is valid`.
- `root:changes` in the whole checks: the change archives into a scratch copy of the specs, and each spec it writes passes the strict check.

## The work against the specs

Each scenario of the three delta specs has a test that has its name or the name its task gives it. The verify read each requirement against the code and those tests. Where a test did not run in the whole checks (see above), this is a reading of the code and the test, not a test outcome.

### registered-repositories

- Reading `host.toml` (`registered::read`): `a_repository_picked_on_the_page`, `a_key_of_a_drive_the_file_does_not_name`, `one_drive_in_two_files` and `no_table` pass. `read` takes a key only for a drive that the same file's `drives` names. It keeps each address once, in order of address, and merges a drive that two files name.
- Where each goes (`registered::over`): `a_repository_the_configuration_keeps_too`, `a_repository_another_configured_drive_keeps`, `a_drive_linked_by_its_name`, `two_configured_drives_naming_one_cloud_drive`, `accounts_pinned` and `a_drive_made_on_the_page` pass. `over` leaves each repository that a drive keeps. Then it takes the first configured drive by `cloud_id`, or by its link if the drive names no `cloud_id`, then the drive of the attachments' own. `Drive::kept()` gives a drive's own repositories, then its registered ones.
- A launch in a drive of its own: `carry::tests::a_registered_repositorys_launch_names_its_cloud_drive` passes.
- Naming (`registered::name`): `a_name_with_a_space`, `a_name_a_configured_drive_has`, `no_name`, `one_name_for_two_drives` and the property test `every_drive_of_its_own_is_named_once_and_in_form` pass.
- Said once under each name, the faults said once each way, an entry that is no address (`registered::Lines`): `said_once`, `a_rename_in_the_cloud`, `a_fault_said_once`, `a_value_that_is_not_a_list` and `a_name_of_dots` pass. `said_once_by_the_runner` and `a_fault_said_once_by_the_runner` read the running runner, and did not run.
- Kept as a configured one is: `cloned_at_the_next_pass` (`boomdrive run --once`), `a_repository_picked_while_the_runner_runs`, `a_landing_on_a_registered_repository` and `the_workspaces` in `tests/registered.rs`, which did not run. `Runner::once`, `Runner::keep` and `Runner::landed` read the layer with `registered::over` after the links and the give, and each control pass's `Host` read does the same. `code_workspace::wanted` lists each drive's `kept()` for every drive of `drives()`.
- Let go: `removed_on_the_page`, `removed_while_it_holds_work` and `a_drive_of_its_own_that_leaves` in `tests/registered.rs`, which did not run.
- Nothing let go while it does not read: `pass::holds_back` is true while `config.registered` is `NotRead`. `a_registered_layer_not_read_holds_back` and `registered::tests::a_value_that_is_not_a_list` pass. `a_host_toml_broken_while_running` and `a_value_that_is_not_a_list` in `tests/registered.rs` did not run.
- Written nowhere: `the_folder_as_it_was` passes. `over` returns a new `Config` and writes no file. `nothing_of_the_configuration_or_of_flumes_written` did not run.
- Each command serves a registered one: `forge_token::main` reads the layer over both layers with `Attachments::from_env` and no links. `a_token_for_a_registered_repository` and `a_repository_registered_nowhere` pass.

### running

- "A registered repository is not given" and "A drive of the attachments' own is not given": `given::drives` and `Runner::link` read `configured_drives()` and each drive's `repositories` alone. The tests of both names pass, in `src/given.rs` and over the stub flume host in `tests/cloud_drives.rs`.

### status

- `Status::not_cloned` is set by `keep_configured` (`pass::with_not_cloned`) and cleared when the clone is made. An entry of a repository that is not kept is dropped. `boomdrive status` prints each entry as `<address>: not cloned: <why>` after the views' lines (`status::answer`, `status::not_cloned_line`). An empty `not_cloned` is left out of the JSON. `a_clone_the_forge_refuses`, `made_at_a_later_pass`, `no_longer_kept`, `as_json` and `a_repository_not_cloned_printed` in `tests/status.rs` did not run.
- The modified requirement's "One view left, printed" and "No view left, printed": `status_cases`, with its cases `one-view-left` and `no-view-left`, passes.

### Beyond the proposal's Touches

These files change, but the proposal's Touches does not list them: `crates/boomdrive/src/links.rs` (`reading` made `pub(crate)`), `crates/boomdrive/src/enroll.rs` and `crates/boomdrive/src/setup.rs` (each `Drive` literal names `registered`). Tasks 2.1 and 2.3 ask for these changes, so the work follows its tasks. The Touches list does not name these three files.

## What fails

1. `boomdrive:test` fails on `boomdrive::no_listener no_listener_in_the_code`: `Cargo.lock` names `hyper`, which the test refuses (`no-connection-comes-in-to-a-host`). `4a0178c0` (`fix(nix): the set takes flume v0.46.0`) added it, and that commit is on `main` at this branch's base. `main` fails the test too, so the fix is not in this change's own code. It fails `check-fast`, not `check-static`.
2. When that test passes, the whole checks must run again. Then `boomdrive:test` runs the 298 tests that nextest did not run, among them every test of `tests/registered.rs` and this change's tests of `tests/status.rs`, and `nix:test` gives its outcome.
