# Verify: the-runner-launches-into-each-drives-store

The verify stage ran its checks on `change/the-runner-launches-into-each-drives-store` at `a80dba01`, on 2026-12-04.

**Verdict: archived.** The whole checks pass, every task is done, the change validates strictly, and the work meets every requirement and scenario of its specs.

## The whole checks

The verify stage ran both layers once:
`devenv shell -- sluice exec main -- moon run ':#check-static' ':#check-fast'`. The run exited 0: 36 tasks completed, 27 of them replayed from moon's cache.

| Outcome | Tasks |
|---|---|
| Passed | `boomdrive:format`, `boomdrive:lint`, `boomdrive:typecheck`, `boomdrive:test` (794 passed); `boomdrive-control:format`, `:lint`, `:typecheck`, `:test` (48 passed); `boomdrive-crew:format`, `:lint`, `:typecheck`, `:test` (190 passed); `boomdrive-hosted:format`, `:lint`, `:typecheck`, `:test` (234 passed); `nix:format`, `nix:lint`, `nix:typecheck`, `nix:mac-sh`, `nix:test` ("every case holds"); `models:typecheck`; `root:format`, `root:toolchain`, `root:specs` (29 passed, 0 failed), `root:changes`, `root:commits`, `root:releases`, `root:versions`, `root:workflow`, `root:install`; `site:install`, `site:check` (0 errors, 0 warnings, 0 hints), `site:build`, `site:test`, `site:workflow` |
| Failed | none |

`boomdrive:test` and `nix:test` were replayed from moon's cache, at the hashes of this tree's inputs. `boomdrive:test` ran 794 of 794 tests, and all 794 passed. One was slow: `boomdrive::quick_start a_change_the_drive_is_given_lands`, which passed in 66.178s.

## OpenSpec

- `openspec instructions apply --change the-runner-launches-into-each-drives-store --json` reads `state: all_done`, with 24 of 24 tasks done.
- `openspec validate the-runner-launches-into-each-drives-store --strict`: "Change 'the-runner-launches-into-each-drives-store' is valid".

## The specs against the work

The runner's source under `crates/boomdrive/src` has not changed since `f418ed9e`. Every test named below passed in the run above.

### work-into-flume

- **A launch names the one drive the host's attachments name.** `attached::Attachments::drives` reads each `host.toml` through `weir_attach::read_attachment`. It gives each drive once, sorted, from a `BTreeSet`. A file that does not read gives no drive. `Drive::id` gives the one drive, else `local`. The carrier reads the drive at each offer's turn (`carry.rs`, `launch_args`).
  - The units `a_host_attached_to_one_drive`, `a_host_attached_to_none`, `two_accounts_that_name_one_drive`, `a_host_attached_to_two_drives`, `a_host_toml_that_does_not_read` and `an_attachment_written_between_two_reads` cover each scenario.
  - In `offers.rs`, `a_host_attached_to_one_drive`, `a_host_attached_to_two_drives` and `an_attachment_made_while_the_runner_runs` check the launch's argv.
- **The attachments are read where flume keeps them.** `accounts_from` uses `$XDG_CONFIG_HOME/flume/accounts` where that path is absolute, else `$HOME/.config/flume/accounts`. The runner reads the folder and writes nothing in it. The units `a_scratch_configuration_home` and `no_xdg_config_home` cover this.
- **Several attached drives are said once while they stand.** `attached::Several` keeps what it last said. `run.rs` keeps one `Several` for each part across its passes. The units `said_once_while_they_stand` and `said_again_once_they_change` cover this.
- **A launch is one `flume launch`.** `--drive` follows `--name`. `flume.rs`'s `a_launch_with_every_flag` and `offers.rs`'s `a_units_launch` check this with `--drive local`. `a_launch_naming_no_stream_priority_or_intent`, in both `flume.rs` and `offers.rs`, checks the launch that names none of them.
- **A bolt is a launch.** `bolts.rs`'s `a_bolt_and_its_unit` checks both launches with `--drive local`. `a_bolt_counts_against_its_streams_room_within_its_pass` checks the bolt against its stream's room.
- **The least Flume.** `flume::LEAST` is `(0, 41, 0)`. These tests read `flume 0.38.3` as below the least and `flume 0.41.0` as at it:
  - `flume::tests`: `a_flume_older_than_the_least_is_refused` and `versions_taken`
  - `offers.rs`: `a_flume_older_than_the_least`, `a_flume_at_the_least` and `said_once_while_it_lasts`
  - `statuses.rs`: `nothing_confirmed_below_the_least`

### running

- **The socket is flume host's own.** `flume_host::PROTOCOL` is 4.
  - `flume_host::tests::the_socket_of_a_scratch_home` checks the socket's path.
  - `flume_host.rs`'s `another_protocol` reads protocol 1 as refused, with words that name 1 and 4.
  - `protocol_4` reads the document.
  - The stub `serve` in `fakes/mod.rs` answers with protocol 4.

### family-packages

- **The set's Flume runs in a flume home of the tests' own.** Each family test that asks the set's Flume to launch, confirm or relay first starts `family.flume_host()`. `quick_start.rs` starts the set's flume host for `sluices_file_lands_on_main`, `flumes_file_opens_agents_in_herdr` and `a_change_the_drive_is_given_lands`.
- **A place the runner launches is in the store of the drive it names.** `a_place_the_runner_launches_goes_to_the_attached_drives_store` checks the place in `flume_drv-a` alone. `a_place_the_runner_launches_goes_to_flume_local` checks it in `flume_local` alone.
- **The runner's link to the set's flume host holds.** `the_runners_link_to_the_sets_flume_host` checks the status ask and the subscription.
- **The runner's tests pass with the set's own tools.** Each scenario has a test:
  - "Each tool's version": `each_tools_version_is_its_tags`
  - "Flume's status of a scratch host": `flumes_status_of_a_scratch_host`
  - "The set's Flume takes the runner as a recipient": `the_sets_flume_takes_the_runner_as_a_recipient`, with `--drive local`
  - "A submission sluice has no record of": `a_submission_sluice_has_no_record_of`, with the set's `sluice daemon` running
  - "Not the host's tools": `not_the_hosts_tools`

  `the_sets_sluice_takes_each_of_the_runners_asks` also passes. `quick_start.rs`'s `a_change_the_drive_is_given_lands` runs the set's `sluice daemon` beside its flume host. Its fix lands (task 5.7).

### Other

- The set pins flume `v0.41.0` and sluice `v0.116.3` in `flake.nix`.
- The decision `the-runner-launches-into-the-one-drive-its-host-is-attached-to` is proposed in Boom (`675316ca79d6`). No version of it is accepted yet. Accepting it is the person's act.
