# Verify

The change at `f79532fd` on `change/the-runner-clones-the-repositories-its-attachments-give-each-drive`.

## Outcome

**Archived.** The whole checks pass: `check-static` and `check-fast` pass every task. OpenSpec's checks pass. The work meets every requirement and scenario of the change's specs, and each scenario's test passes.

## The whole checks

The whole checks ran once, as the repository's instructions name them, through sluice: `devenv shell -- sluice exec main -- sh -c 'moon run :#check-static --summary; moon run :#check-fast --summary'`.

| layer | exit | outcome |
|---|---|---|
| `check-static` | 0 | every task passes (35 actions, 18 cached) |
| `check-fast` | 0 | every task passes (51 actions, 34 cached) |

`check-static` passes each crate's `format`, `lint` and `typecheck` (`boomdrive`, `boomdrive-control`, `boomdrive-crew`, `boomdrive-hosted`), `nix:format`, `nix:lint`, `nix:typecheck`, `root:format`, `root:workflow`, `site:check`, `site:workflow`, `site-address:format`, `site-address:lint`, `site-address:typecheck` and `models:typecheck`.

`check-fast` passes these tasks too, and also:

- `boomdrive:test`: 928 tests run, 928 passed, 0 skipped.
- `boomdrive-control:test`: 48 passed.
- `boomdrive-crew:test`: 190 passed.
- `boomdrive-hosted:test`: 234 passed.
- `nix:test`: "every case holds".
- `nix:mac-sh`.
- `root:changes`: 1 open change, valid under `openspec validate --strict`, and it archives to specs that pass the strict check.
- `root:specs`: 31 passed, 0 failed.
- `root:commits`, `root:versions`, `root:toolchain`, `root:releases` and `root:install`.
- `site:build`, `site:test` and `site-address:test`.

`boomdrive::no_listener no_listener_in_the_code` and `a_listener_is_seen` pass (task 3.9, design Decision 10). In `Cargo.lock`, only `reqwest`, `hyper-rustls` and `hyper-util` take `hyper` or `hyper-util`, and the lock holds no server crate. This change does not change `Cargo.lock` or any `Cargo.toml`.

## OpenSpec

- `openspec instructions apply --change the-runner-clones-the-repositories-its-attachments-give-each-drive --json`: state `all_done`, 19 of 19 tasks complete.
- `openspec validate the-runner-clones-the-repositories-its-attachments-give-each-drive --strict`: `Change 'the-runner-clones-the-repositories-its-attachments-give-each-drive' is valid`.
- `root:changes` in the whole checks: the change archives into a scratch copy of the specs, and each spec it writes passes the strict check.

## The work against the specs

Each scenario of the three delta specs has a test with its name, or with the name that its task gives it. Each of those tests passed in the whole checks. The verify also read each requirement against the code.

### registered-repositories

- **The runner reads each drive's registered repositories from host.toml** (`registered::read`): `a_repository_picked_on_the_page`, `a_key_of_a_drive_the_file_does_not_name`, `one_drive_in_two_files` and `no_table` pass. `read` takes a key only for a drive that the same file's `drives` names. It keeps each address once, in order of address, and merges a drive that two files name.
- **A registered repository goes to the configured drive that names its cloud drive** (`registered::over`): `a_repository_the_configuration_keeps_too`, `a_repository_another_configured_drive_keeps`, `a_drive_linked_by_its_name`, `two_configured_drives_naming_one_cloud_drive` and `accounts_pinned` pass.
- **A cloud drive that no configured drive names is kept as a drive of its own**: `a_drive_made_on_the_page` and `carry::tests::a_registered_repositorys_launch_names_its_cloud_drive` pass.
- **A drive that only the attachments give is named from host.toml** (`registered::name`): `a_name_with_a_space`, `a_name_a_configured_drive_has`, `no_name`, `one_name_for_two_drives` and the property test `every_drive_of_its_own_is_named_once_and_in_form` pass.
- **A drive of the attachments' own is said once under each name**: `said_once` and `a_rename_in_the_cloud` pass, and over the running runner `said_once_by_the_runner` passes.
- **A registered repository is kept as a configured one is**: `cloned_at_the_next_pass` (`boomdrive run --once`), `a_repository_picked_while_the_runner_runs`, `a_landing_on_a_registered_repository` and `the_workspaces` in `tests/registered.rs` pass. `Runner::once`, `Runner::keep`, `Runner::landed` and each control pass's `Host` read the layer with `registered::over`, after the links and the give. `code_workspace::wanted` lists each drive's `kept()`.
- **A registered repository that leaves is let go**: `removed_on_the_page`, `removed_while_it_holds_work` and `a_drive_of_its_own_that_leaves` pass.
- **Nothing is let go while the registered repositories do not read**: `a_host_toml_broken_while_running` and `a_value_that_is_not_a_list` in `tests/registered.rs` pass. These unit tests pass too: `pass::workspaces::a_registered_layer_not_read_holds_back`, `registered::tests::a_value_that_is_not_a_list`, `a_host_toml_that_does_not_read`, `a_file_not_read_leaves_the_layer_not_read` and `a_table_that_is_not_a_table`. `pass::holds_back` is true while `config.registered` is `NotRead`.
- **How the registered repositories were read is said once each way**: `a_fault_said_once` passes, and over the running runner `a_fault_said_once_by_the_runner` passes.
- **An entry that is no repository's address is passed over**: `a_name_of_dots` and `an_entry_that_is_no_address` pass.
- **The registered repositories are written nowhere**: `the_folder_as_it_was` and `nothing_of_the_configuration_or_of_flumes_written` pass. `over` returns a new `Config` and writes no file.
- **Each command that serves a repository serves a registered one**: `forge_token::main` reads the layer over both layers, with `Attachments::from_env` and no links. `a_token_for_a_registered_repository` and `a_repository_registered_nowhere` in `tests/forge_tokens.rs` pass.

### running

- **The give holds no registered repository**: `given::drives` and `Runner::link` read `configured_drives()` and each drive's `repositories` alone. `a_registered_repository_is_not_given` and `a_drive_of_the_attachments_own_is_not_given` pass in `src/given.rs` and over the stub flume host in `tests/cloud_drives.rs`.
- The running spec's "the crate depends on no HTTP or WebSocket server" holds. `no_listener_in_the_code` refuses each server crate, and it refuses `hyper` and `hyper-util` wherever a package other than `reqwest`, `hyper-rustls` or `hyper-util` takes them. `a_listener_is_seen` holds a lock where a workspace crate takes `hyper`, and the test refuses that lock.

### status

- **The runner's status names each repository whose clone it could not make**: `a_clone_the_forge_refuses`, `made_at_a_later_pass`, `no_longer_kept` and `as_json` in `tests/status.rs` pass. `keep_configured` sets `Status::not_cloned` (`pass::with_not_cloned`) and clears it when the clone is made. The pass drops the entry of a repository that is not kept. The JSON leaves out an empty `not_cloned`.
- **boomdrive status prints the runner's status** (modified): `status_cases`, with its cases `one-view-left` and `no-view-left`, passes, and `a_repository_not_cloned_printed` passes. `status::answer` prints each entry as `<address>: not cloned: <why>`, after the views' lines.

### Beyond the proposal's Touches

These files change, but the proposal's Touches does not list them: `crates/boomdrive/src/links.rs` (`reading` made `pub(crate)`), `crates/boomdrive/src/enroll.rs` and `crates/boomdrive/src/setup.rs` (each `Drive` literal names `registered`). Tasks 2.1 and 2.3 ask for these changes, so the work follows its tasks.

## What fails

Nothing.
