# Verify: each-drive-of-the-runners-configuration-names-its-cloud-drive

Verified on `change/each-drive-of-the-runners-configuration-names-its-cloud-drive` at `5d188b34`, cut from `bolt/each-drives-work-goes-to-its-own-cloud-drive`, on 2026-12-04.

**Verdict: the whole checks pass, every task is done, the change validates strictly, and the work meets every requirement and scenario of its four delta specs. The change is ready to archive.**

## The whole checks

`devenv shell -- sluice exec main -- moon run ':#check-static' ':#check-fast'`, run once, exited 0: `Tasks: 36 completed (13 cached)` in 3 m 36 s.

| Project | Tasks | Outcome |
|---|---|---|
| `boomdrive` | format, lint, typecheck, test | pass, every task run fresh; 807 tests, 807 passed, 0 skipped |
| `boomdrive-control` | format, lint, typecheck, test | pass; 48 tests, 48 passed |
| `boomdrive-crew` | format, lint, typecheck, test | pass; 190 tests, 190 passed |
| `boomdrive-hosted` | format, lint, typecheck, test | pass; 234 tests, 234 passed |
| `nix` | format, lint, typecheck, mac-sh, test | pass, every task run fresh; `nix: test: every case holds` |
| `models` | typecheck | pass (cached) |
| `root` | format, toolchain, specs, changes, commits, releases, versions, install, workflow | pass; `root:changes` run fresh, the change archiving alone into a scratch copy of the specs |
| `site` | install, check, build, test, workflow | pass |

The 13 tasks replayed from moon's cache were the three other crates' format, lint and typecheck, `models:typecheck`, `root:workflow`, `site:check` and `site:workflow`, none of whose inputs this change touches. moon warned that it could not write its output archives from inside sluice's sandbox. That changes no result.

## OpenSpec

- `devenv shell -- openspec instructions apply --change each-drive-of-the-runners-configuration-names-its-cloud-drive --json`: `state` `all_done`, each of the 12 tracked tasks (1.1 to 4.1) `done: true`.
- `devenv shell -- openspec validate each-drive-of-the-runners-configuration-names-its-cloud-drive --strict`: `Change 'each-drive-of-the-runners-configuration-names-its-cloud-drive' is valid`, exit 0.

## The specs against the work

Every test named below passed in the run above. The decision that the change carries out, `a-launch-goes-to-the-cloud-drive-its-repositorys-drive-names`, stands in Boom (`@cccbc8d63380`), and the decision it supersedes, `the-runner-launches-into-the-one-drive-its-host-is-attached-to`, no longer stands for boomdrive.

### configuration

- **A drive may name its drive in the cloud.** `config::Drive` holds `cloud_id: Option<String>`. The managed reading takes `cloud_id` beside `repositories`, and refuses another key with "a drive holds only `repositories` and `cloud_id`". `config::cloud_id` refuses an empty string and a value that is not a string, naming `<path>.cloud_id` and its line, and never its value. Two drives may name one id.
  - "A drive naming its cloud drive", "A drive naming no cloud drive", "A cloud id of nothing" and "Two drives naming one cloud drive": `config::tests::a_drive_naming_its_cloud_drive`, `a_drive_naming_no_cloud_drive`, `a_cloud_id_of_nothing` (both `""` and `7`) and `two_drives_naming_one_cloud_drive`. `a_key_in_a_drive` reads the new refusal words.
- **The local layer sets the repositories, each drive's cloud id and a control plane's partitions alone.** `local_keys` lists `accounts.<account>.drives.<drive>.cloud_id` beside `repositories`. The pin refusal's list names it too.
  - "The local layer's repositories" and "A partition enrolled from the local layer" stand unchanged. "The local layer's cloud id": `the_local_layers_cloud_id` reads the layer as taken, with `home` keeping `agentplot/flume` and naming `drv-a`.
- **A local layer that sets any other key is not taken.** A drive's keys besides `repositories` and `cloud_id` still leave the layer not taken. `a_key_in_a_local_drive` still names `accounts.own.drives.home.stream` and `accounts.own.state_repository`. The other four scenarios are unchanged and pass.
- **The local layer's cloud id replaces the managed layer's, on a drive the managed layer names.** `over` sets each local `cloud_id` through `set_cloud_id` after `add_drives`. It looks the drive up in the managed layer's accounts alone, so a drive that only the local layer declares takes none. A fault names the key's dotted path and the drive, and leaves the whole local layer not taken. A unit under a pin is passed over before it is set.
  - "A cloud id the local layer replaces": `a_cloud_id_the_local_layer_replaces`, `drv-b` over `drv-a`.
  - "A cloud id on a drive only the local layer names": `a_cloud_id_on_a_drive_only_the_local_layer_names` names `accounts.own.drives.work.cloud_id` and the drive `work`, and keeps `agentplot/flume` alone.
  - "A cloud id under another account": `a_cloud_id_under_another_account` names `accounts.client.drives.home.cloud_id` and the drive `home`.
  - "A local cloud id of nothing": `a_local_cloud_id_of_nothing` refuses `""` and `7`, naming the key, and `home` keeps `drv-a`.
  - "A cloud id pinned": `a_cloud_id_pinned` keeps `drv-a` and adds `agentplot/sluice`, and names the key passed over by `accounts.own.drives.home.cloud_id`. A pin of `accounts.own.drives.home` and a pin of `accounts` each pass it over too.

### work-into-flume

- **A launch is one `flume launch` naming what the launch gives.** At each offer's turn, `carry.rs` reads `clones.cloud_drive(repository)` and `attachments.target(..)`, hands the target to `Unattached::read`, and gives `target.id()` to `launch_args` as `--drive`. "A unit's launch" and "A launch naming no stream, priority or intent": `offers.rs`'s `a_units_launch` (`--drive local`, no attachment) and `a_launch_naming_no_stream_priority_or_intent`, with `flume.rs`'s of the same name.
- **A launch names the cloud drive its repository's drive names** (added). `Configured::cloud_drive` gives the name and `cloud_id` of the configured drive that keeps the address, and none where that drive names none or no drive keeps the address. `Attachments::target` gives `Cloud` where an attachment names the id, `Unattached` where none does, and `Local` where the drive names none. `Target::id` is `local` for the last two, so a launch never names a cloud drive its own drive does not name.
  - "A drive whose cloud drive is attached": `attached::tests::a_drive_whose_cloud_drive_is_attached`, and `offers.rs`'s of the same name, whose argv names `--drive drv-a` after `--name`.
  - "Each drive to its own cloud drive": `attached::tests::each_drive_to_its_own_cloud_drive`, and `offers.rs`'s, `drv-a` and `drv-b` in one pass.
  - "A drive that names no cloud drive on an attached host": `attached::tests::` and `offers.rs`'s `a_drive_that_names_no_cloud_drive_on_an_attached_host`.
  - "A host attached to none", "Two accounts that name one drive" and "A host.toml that does not read": `attached::tests::a_host_attached_to_none` (a missing folder and an empty one), `two_accounts_that_name_one_drive` and `a_host_toml_that_does_not_read`.
  - "An attachment made while the runner runs": `attached::tests::` and `offers.rs`'s `an_attachment_made_while_the_runner_runs`.
  - "A cloud id written while the runner runs": `carry::tests::a_cloud_id_written_while_the_runner_runs` reads `Configured` over `config::parse_layers` without and then with a local `cloud_id = "drv-a"`. `offers.rs`'s `a_cloud_id_set_between_two_passes` reads `local` and then `drv-a` over two bench passes.
- **A cloud id no attachment names is said once while it stands** (added). `Unattached` keeps, for each drive, the id it last said. It says `boomdrive: <label>: the drive <drive> names the cloud drive <id>, which no attachment of the host names, so each place of it goes to the drive local` for a new id, and forgets the drive at a `Cloud` target. `run.rs` keeps one `Unattached` for each part across its passes, where it kept `Several`.
  - "Said once while it stands": `attached::tests::` and `offers.rs`'s `said_once_while_it_stands`.
  - "Said again once it changes": `said_again_once_it_changes`, over files as they stand at each read, and again for another id.
  - "Each drive said of its own" and "A drive with no cloud id says nothing": `each_drive_said_of_its_own` and `a_drive_with_no_cloud_id_says_nothing`. `offers.rs`'s `a_drive_that_names_no_cloud_drive_on_an_attached_host` says nothing of `garden`.
- **The attachments are read where flume keeps them** (kept). "A scratch configuration home" and "No XDG_CONFIG_HOME" pass as `attached::tests::a_scratch_configuration_home` and `no_xdg_config_home`.
- **Removed:** "A launch names the one drive the host's attachments name" and "Several attached drives are said once while they stand". `attached::Drive`, `Several`, `offers.rs`'s `SEVERAL` and `a_host_attached_to_two_drives` are gone. `grep -n 'attachments name the' README.md` prints nothing.

### service-modules

- **A drive's cloud id is written to the runner's file where the host sets it.** `options.nix`'s drive declares `cloud_id = unset types.nonEmptyStr …`. `accounts.nix`'s `fileOf` writes it into the drive's table where it is not null, and `drivesOf` carries none.
  - "A drive with its cloud id beside a drive with none": `nix/tests/file.nix` holds the value `cloud` of `settings.nix` to `nix/tests/files/cloud.toml` byte for byte, in which `[accounts.own.drives.home]` holds `cloud_id = "drv-a"` and its repositories, and `[accounts.own.drives.garden]` holds its repositories alone.
  - "A cloud id of nothing": `file.nix` holds `cloud_id = ""` to fail evaluation.
  - "The runner reads the cloud id": `module_files.rs`'s `the_runner_reads_the_cloud_id` reads `home` naming `drv-a` and `garden` naming none, refusing no key. `each_rendered_file_is_one_read_here` lists `cloud.toml`.

### family-packages

- **A place the runner launches through the set's Flume is in the store of the drive it names.** `family.rs`'s `launch_note` reads the drive from `Configured` over a configuration whose drive `home` keeps `example/widgets` and says `cloud_id = "drv-a"`, through `Clones::cloud_drive` and `Attachments::target`.
  - "A place in the attached drive's store": `a_place_the_runner_launches_goes_to_the_attached_drives_store`, with `acct-1/host.toml` naming `drv-a`. The place is in `flume_drv-a` alone.
  - "A place in the host's own store": `a_place_the_runner_launches_goes_to_flume_local`, with no attachment, names `local`.

## The tasks against the tree

- 1.3, 2.5, 3.3 (README): `grep -n 'cloud_id' README.md` lists "The configuration" (the example at line 44, the drive's words at 81 to 90, the local layer at 122 to 166), the install with nix (774 and 800 to 808) and the control pass (1533 to 1545). `grep -n 'drives.<drive>.cloud_id' README.md` lists the install with nix at 800. `crates/boomdrive/tests/examples/` holds README's copies of the configuration and its local layer, each naming a `cloud_id`.
- 2.3: commit `85bba155` carries the footer `Host-move: Write each drive's id in the cloud as cloud_id on its drive, in services.boomdrive.accounts.<account>.drives.<drive>.cloud_id or in config.local.toml; a drive that names none keeps each new place on the host.`
- `setup.rs` and `enroll.rs` keep a held drive's `cloud_id` where they rewrite that drive's repositories, and `runner_file` writes it where it is set. `boomdrive setup` takes no cloud id, as the proposal says.
- 4.1: `root:changes` passed in the run above.
