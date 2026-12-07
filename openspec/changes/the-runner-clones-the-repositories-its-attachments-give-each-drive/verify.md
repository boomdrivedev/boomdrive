# Verify

The change at `52618f8a` on `change/the-runner-clones-the-repositories-its-attachments-give-each-drive`.

## Outcome

**Not archived.** The whole checks fail: `boomdrive:lint` fails in both layers. The change goes back to its code stage.

## The whole checks

The whole checks ran once, as the repository's instructions name them, through sluice: `devenv shell -- sluice exec main -- sh -c 'moon run :#check-static --summary; moon run :#check-fast --summary'`.

| layer | exit | outcome |
|---|---|---|
| `check-static` | 1 | `boomdrive:lint` fails |
| `check-fast` | 1 | `boomdrive:lint` fails; moon stopped the run there |

`boomdrive:lint` (clippy, `-D warnings`) fails on a test this change adds, in commit `c6fc72c5` (`test(boomdrive): flume host is given no registered repository`):

```
error: very complex type used. Consider factoring parts into `type` definitions
  --> crates/boomdrive/tests/cloud_drives.rs:76:18
   |
76 | struct Recording(Arc<Mutex<Vec<Vec<(String, Vec<String>)>>>>);
   |                  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: `-D clippy::type-complexity` implied by `-D warnings`
error: could not compile `boomdrive` (test "cloud_drives") due to 1 previous error
```

Every other task of `check-static` that ran passed: `boomdrive:format`, `boomdrive:typecheck`, each other crate's format, lint and type check, `nix:format`, `nix:lint`, `nix:typecheck`, `root:format`, `root:workflow`, `site:check`, `site:workflow`, `site-address:format`, `site-address:lint` and `models:typecheck`.

In `check-fast`, these passed before moon stopped: `root:changes` (1 open change, valid under `openspec validate --strict` and archiving to specs that pass it), `root:specs` (31 passed, 0 failed), `root:commits`, `root:versions`, `root:toolchain`, `nix:mac-sh`, and every task cached from `check-static`. moon stopped `boomdrive:test`, `boomdrive-control:test`, `boomdrive-crew:test` and `boomdrive-hosted:test` while they compiled, so they gave no outcome. `root:install`, `root:releases`, `nix:test` and the site's and its address's tests also gave none. No test of this change ran in the whole checks, so none is reported here as passing.

## OpenSpec

- `openspec instructions apply --change the-runner-clones-the-repositories-its-attachments-give-each-drive --json`: state `all_done`, 17 of 17 tasks complete.
- `openspec validate the-runner-clones-the-repositories-its-attachments-give-each-drive --strict`: `Change 'the-runner-clones-the-repositories-its-attachments-give-each-drive' is valid`.
- `root:changes` in the whole checks: the change archives into a scratch copy of the specs, and each spec it writes passes the strict check.

## The work against the specs

The work was read against each requirement and scenario of the three delta specs. The tests did not run in the whole checks (see above), so this part is a reading of the code and its tests, not a test outcome.

### registered-repositories

Every scenario has a test of its name or of the task's name for it:

- Reading `host.toml` (`registered::read`): `each_drives_registered_repositories_read` ("A repository picked on the page" in its reading), `a_key_of_a_drive_the_file_does_not_name`, `one_drive_in_two_files` and `no_table` in `src/registered.rs`. `read` takes a key only for a drive the same file's `drives` names, keeps each address once, in order of address, and merges a drive two files name.
- Where each goes (`registered::over`): `a_repository_picked_on_the_page`, `a_repository_the_configuration_keeps_too`, `a_repository_another_configured_drive_keeps`, `a_drive_linked_by_its_name`, `two_configured_drives_naming_one_cloud_drive`, `accounts_pinned` and `a_drive_made_on_the_page`. `over` leaves a repository any drive keeps, then takes the first configured drive by `cloud_id` or, naming none, its link, then the cloud drive's drive of the attachments' own. `Drive::kept()` gives a drive's own repositories, then its registered ones.
- A launch in a drive of its own: `carry::tests::a_registered_repositorys_launch_names_its_cloud_drive`. `Configured::new` and `drive_of` read `kept()`.
- Naming (`registered::name`): `a_name_with_a_space`, `a_name_a_configured_drive_has`, `no_name`, `one_name_for_two_drives`, and the property test `every_drive_of_its_own_is_named_once_and_in_form`.
- Said once under each name, the faults said once each way, an entry that is no address (`registered::Lines`): `said_once`, `a_rename_in_the_cloud`, `a_fault_said_once`, `a_name_of_dots`, and over the running runner `said_once_by_the_runner` and `a_fault_said_once_by_the_runner`.
- Kept as a configured one is: `cloned_at_the_next_pass` (the binary, `boomdrive run --once`), `a_repository_picked_while_the_runner_runs`, `a_landing_on_a_registered_repository` and `the_workspaces` in `tests/registered.rs`. `Runner::once`, `Runner::keep` and `Runner::landed` read the layer by `registered::over` after the links and the give; each control pass's `Host` read does too. `code_workspace::wanted` lists each drive's `kept()` for every drive of `drives()`.
- Let go: `removed_on_the_page`, `removed_while_it_holds_work` and `a_drive_of_its_own_that_leaves` in `tests/registered.rs`.
- Nothing let go while it does not read: `pass::holds_back` is true while `config.registered` is `NotRead`; `a_registered_layer_not_read_holds_back` in `src/pass.rs`, and `a_host_toml_broken_while_running` and `a_value_that_is_not_a_list` in `tests/registered.rs`.
- Written nowhere: `the_folder_as_it_was` in `src/registered.rs`, and `nothing_of_the_configuration_or_of_flumes_written` in `tests/registered.rs`. `over` returns a new `Config` and writes no file.
- Each command serves a registered one: `forge_token::read` reads the layer over both layers with `Attachments::from_env` and no links; `a_token_for_a_registered_repository` and `a_repository_registered_nowhere` in `tests/forge_tokens.rs`.

### running

- "A registered repository is not given" and "A drive of the attachments' own is not given": `given::drives` and `Runner::link` read `configured_drives()` and each drive's `repositories` alone. Tests of both names are in `src/given.rs` and in `tests/cloud_drives.rs`. The test binary `tests/cloud_drives.rs` is the one that fails `boomdrive:lint`.

### status

- `Status::not_cloned` is set by `keep_configured` (`pass::with_not_cloned`), cleared when the clone stands, dropped for a repository no longer kept, and printed by `boomdrive status` after the views' lines. `a_clone_the_forge_refuses`, `made_at_a_later_pass`, `no_longer_kept`, `as_json` and `a_repository_not_cloned_printed` are in `tests/status.rs`.

### Beyond the proposal's Touches

`crates/boomdrive/src/links.rs` (`reading` made `pub(crate)`), `crates/boomdrive/src/enroll.rs` and `crates/boomdrive/src/setup.rs` (each `Drive` literal names `registered`) change, though the proposal's Touches does not list them. Tasks 2.1 and 2.3 ask for each of these changes, so the work follows its tasks; the list is short of three files.

## What goes back to the code stage

1. `boomdrive:lint` fails on `crates/boomdrive/tests/cloud_drives.rs:76`, `struct Recording(Arc<Mutex<Vec<Vec<(String, Vec<String>)>>>>);`, with clippy's `type_complexity` under `-D warnings`. It fails `check-static`, the gate `main` and `bolt/*` require.
2. Once the lint passes, the whole checks run again, `check-fast` among them, so the crates' tests give an outcome. Because moon stopped at the lint, no test of this change has a result from the whole checks.
