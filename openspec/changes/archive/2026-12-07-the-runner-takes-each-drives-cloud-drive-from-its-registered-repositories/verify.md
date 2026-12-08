# Verify

The change at `693233fa` on `change/the-runner-clones-the-repositories-its-attachments-give-each-drive`.

## Outcome

**Archived.** The whole checks pass: `check-static` and `check-fast` pass every task. OpenSpec's checks pass. The work meets every requirement and scenario of the change's four delta specs, and each scenario's test passes. The change is `the-runner-takes-each-drives-cloud-drive-from-its-registered-repositories`, and `openspec archive the-runner-takes-each-drives-cloud-drive-from-its-registered-repositories --yes` archives it (see "The change's name").

## The whole checks

The whole checks ran once, as the repository's instructions name them, through sluice: `devenv shell -- sluice exec main -- sh -c 'moon run :#check-static --summary; moon run :#check-fast --summary'`.

| layer | exit | outcome |
|---|---|---|
| `check-static` | 0 | every task passes (35 actions, 18 cached) |
| `check-fast` | 0 | every task passes (51 actions, 34 cached) |

`check-static` passes each crate's `format`, `lint` and `typecheck` (`boomdrive`, `boomdrive-control`, `boomdrive-crew`, `boomdrive-hosted`), `nix:format`, `nix:lint`, `nix:typecheck`, `root:format`, `root:workflow`, `site:check`, `site:workflow`, `site-address:format`, `site-address:lint`, `site-address:typecheck` and `models:typecheck`.

`check-fast` passes these tasks too, and also:

- `boomdrive:test`: 933 tests run, 933 passed, 0 skipped.
- `boomdrive-control:test`: 48 passed.
- `boomdrive-crew:test`: 190 passed.
- `boomdrive-hosted:test`: 234 passed.
- `nix:test`: "every case holds".
- `nix:mac-sh`.
- `root:changes`: 1 open change, valid under `openspec validate --strict`, and it archives to specs that pass the strict check.
- `root:specs`: 32 passed, 0 failed.
- `root:commits`, `root:versions`, `root:toolchain`, `root:releases` and `root:install`.
- `site:build`, `site:test` and `site-address:test` (32 passed).

### The tests of `tests/registered.rs`

`a_host_toml_broken_while_running`, `a_value_that_is_not_a_list` and `a_fault_said_once_by_the_runner` pass, and so does every other test of the file. The file's runner starts by `Runner::start_with` over the test's keeper `Counted`, which keeps the clones by `Keeping`, as `Runner::start`'s keeper does, and counts each keeping pass it ends. `Running::passes` and `Running::more_passes` wait on that count, not on the asks the stub flume host is given, so a pass that the held-back give leaves without an ask still counts (task 2.3). These tests prove three scenarios of the archived `registered-repositories` spec over the running runner: "A host.toml broken while running" and "A value that is not a list" (requirement "Nothing is let go while the registered repositories do not read"), and "Said once by the runner" (requirement "How the registered repositories were read is said once each way").

## OpenSpec

- `devenv shell -- openspec instructions apply --change the-runner-takes-each-drives-cloud-drive-from-its-registered-repositories --json`: state `all_done`, 11 of 11 tasks complete.
- `devenv shell -- openspec validate the-runner-takes-each-drives-cloud-drive-from-its-registered-repositories --strict`: `Change 'the-runner-takes-each-drives-cloud-drive-from-its-registered-repositories' is valid`.
- `root:changes` in the whole checks: the change archives into a scratch copy of the specs, and each spec it writes passes the strict check.

### The change's name

OpenSpec 1.14.3 names the archive `<the local date>-<the change>` (`formatLocalDate()` in its `core/archive.js`). Before it changes any spec, it refuses a name that is already in use, with `Archive '<name>' already exists.`. `openspec/changes/archive/2026-12-07-the-runner-clones-the-repositories-its-attachments-give-each-drive/` holds the earlier part of this work (`306b052b`). So this amendment, at the planner's word, has a name of its own that says what it builds: `the-runner-takes-each-drives-cloud-drive-from-its-registered-repositories`, the subject of the commit that proposed it (`b147dbbb`). No file of the change named the change but this report. The branch keeps its name, `change/the-runner-clones-the-repositories-its-attachments-give-each-drive`. `root:changes` does not find a collision of archive names, because it archives into a scratch copy that holds no earlier archive.

## The work against the specs

Each scenario of the four delta specs has a test with its name, or with the name that its task gives it. Each of those tests passed in the whole checks. The verify also read each requirement against the code. Since the earlier verify at `b8ec013b`, only `crates/boomdrive/tests/registered.rs` and `tasks.md` changed (`693233fa`).

### registered-repositories

- **A drive that names no cloud id takes the cloud drive that registers its repositories** (`registered::over`, `registered::take`): `a_drive_the_runner_linked_by_its_name`, `the_most_of_its_repositories`, `no_drive_is_matched_by_its_name`, `a_cloud_id_wins` and `a_drive_whose_repositories_no_cloud_drive_registers` pass, and so does the property test `the_cloud_drive_a_drive_takes_registers_the_most_of_its_repositories`. `take` counts the drive's own `repositories`, both layers' as read, that each drive of `registered.drives` registers. `Address` compares them without case. A drive that names a `cloud_id` takes none. No name is read.
- **A drive that two cloud drives tie for takes none**: `a_tie` and `a_tie_broken_by_a_pick` pass. Tied ids are in order of id, because `registered.drives` is in order of id.
- **What a drive takes is said once** (`registered::Lines::pass`): `a_take_said_once`, `a_take_that_ends` and `nothing_of_a_take_said_while_a_file_does_not_read` pass. While `config.registered` is `NotRead`, `pass` returns before the take's lines and forgets none of them.
- **A tie is said once while it stands**: `a_tie_said_once` and `a_third_drive_ties` pass. The words are those of the requirement (`tied_line`).
- **A registered repository goes to the drive that names or takes its cloud drive**: `a_repository_the_configuration_keeps_too`, `a_repository_another_configured_drive_keeps`, `a_drive_that_takes_its_cloud_drive`, `two_configured_drives_naming_one_cloud_drive` and `accounts_pinned` pass. `over` finds the first configured drive by `Drive::cloud()`.
- **A cloud drive that no configured drive names is kept as a drive of its own** (modified): `a_drive_made_on_the_page` and `carry::tests::a_registered_repositorys_launch_names_its_cloud_drive` pass.
- **A registered repository goes to the configured drive that names its cloud drive** (removed): `registered::over` takes no links, and `links.rs` is gone.

### configuration

- **A drive may name its drive in the cloud** (modified): `config::tests::the_files_read_alone_take_no_cloud_drive` and `a_cloud_id_comes_before_the_one_a_drive_takes` pass. `Drive::cloud()` is `cloud_id`, else `registered_cloud_id`. `over` returns a new `Config` and writes no file. The configuration's earlier scenarios pass as before.

### running

- **The give is held back while the registered layer does not read or a drive ties** (`given::holds_back`, `Runner::give`): `given::tests::held_back_while_a_host_toml_does_not_read`, `held_back_while_a_drive_ties`, and over the stub flume host `cloud_drives::a_host_toml_broken_while_running` and `a_tie_holds_the_give_back` pass. `Runner::give` returns before any ask while `holds_back` is true.
- **Each keeping pass gives flume host each drive's repositories** (modified): `Runner::once` and `Runner::keep` call `registered_saying` and then `give`. `given::tests::a_drives_repositories_given`, `a_drive_the_runner_linked_keeps_its_registration` and `cloud_drives::a_drive_the_runner_linked_by_its_name_keeps_its_registration` pass, the last one reading `drive-links.json` back byte for byte. The requirement's other scenarios pass as before.
- **The runner hears Flume's status from flume host** (modified): `control::passes_read_the_subscription`, `a_change_heard_wakes_the_parts` and `cloud_drives::a_runner_that_carries_no_part` pass.
- **An ask naming no drive follows the last drive given, once** (modified): `given::tests::the_last_cloud_id_removed` passes.
- **The give holds no registered repository** (modified): `given::drives` reads each drive's own `repositories` alone. `a_registered_repository_is_not_given` and `a_drive_of_the_attachments_own_is_not_given`, both the unit and the stub flume host's, pass.

### work-into-flume

- **A launch names the cloud drive its repository's drive names or takes** (`carry::Configured::drive_of`, `ConfiguredDrive` in `carry.rs`): `carry::tests::a_launch_into_the_cloud_drive_its_drive_takes`, and in `tests/offers.rs` `a_launch_into_the_cloud_drive_its_drive_takes`, `no_launch_goes_to_a_cloud_drive_by_its_name`, `a_tied_drives_launch` and `a_cloud_id_wins_over_the_cloud_drive_a_drive_takes` pass. The requirement's other scenarios pass as before. `Carrier` holds no links.
- **A cloud drive no attachment names is said once while it stands**: `a_taken_cloud_drive_whose_attachment_is_gone` passes, and the requirement's other scenarios pass as before.
- **The four removed requirements of the link**: `crates/boomdrive/src/links.rs` is gone. `grep -rni 'links::\|mod links' crates/boomdrive` prints nothing. `run.rs` reads and writes no `drive-links.json`.

### The tasks' own conditions

- Task 2.3: `tests/registered.rs` waits on its keeper's count, and the file's tests pass in the whole checks.
- Task 4.1: the commit `25fb3ab2` carries the `Host-move` footer word for word.
- Task 5.1: `grep -c 'is linked to the cloud drive' README.md` prints `0`, and `root:format` passes.
- The tasks say that nothing outside the proposal's Touches changes. `code_workspace.rs`, `enroll.rs`, `setup.rs` and `forge_token.rs` change too. Each change only names the two new fields in a `Drive` literal (task 1.1: "Every struct literal of `Drive` in the sources names the new fields") or drops the links argument of `registered::over` (task 1.2). These changes do what the tasks ask, so the verify finds no fault in them.
- A word only: the doc comment of `cloud_drives::a_runner_that_carries_no_part_gives_a_linked_drives_repositories`, and the test's name, still say "a linked drive" for a drive that names `cloud_id = "drv-a"`.
