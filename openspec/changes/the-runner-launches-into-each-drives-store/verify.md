# Verify: the-runner-launches-into-each-drives-store

The verify stage ran its checks on `change/the-runner-launches-into-each-drives-store` at `6278d69e`, on 2026-12-04.

**Verdict: not archived.** The whole checks fail. One test of `boomdrive:test` fails: `boomdrive::quick_start a_change_the_drive_is_given_lands`. Like task 5.5's test, it runs the set's sluice v0.116.3 with no sluice host running. The change goes back to its code stage.

## The whole checks

The verify stage ran both layers once:
`devenv shell -- sluice exec main -- moon run ':#check-static' ':#check-fast'`. The run exited 1.

| Outcome | Tasks |
|---|---|
| **Failed** | `boomdrive:test` |
| **Not finished** (moon cancelled it when `boomdrive:test` failed) | `nix:test` |
| Passed | `boomdrive:format`, `boomdrive:lint`, `boomdrive:typecheck`; `boomdrive-control:format`, `:lint`, `:typecheck`, `:test` (48 passed); `boomdrive-crew:format`, `:lint`, `:typecheck`, `:test` (190 passed); `boomdrive-hosted:format`, `:lint`, `:typecheck`, `:test` (234 passed); `nix:format`, `nix:lint`, `nix:typecheck`, `nix:mac-sh`; `models:typecheck`; `root:format`, `root:toolchain`, `root:specs` (29 passed, 0 failed), `root:changes`, `root:commits`, `root:releases`, `root:versions`, `root:workflow`, `root:install`; `site:install`, `site:check`, `site:build`, `site:test`, `site:workflow` |

Some passes were replayed from moon's cache.

`boomdrive:test` ran 794 of 794 tests: 793 passed and 1 failed. The failure, as the run gave it (the agent's prompt and the place's whole status are cut):

```
FAIL [ 125.150s] (794/794) boomdrive::quick_start a_change_the_drive_is_given_lands
thread 'a_change_the_drive_is_given_lands' panicked at crates/boomdrive/tests/quick_start.rs:808:9:
the fix is not carried landed within 120s; the agents run: ["cd …/flume/places/32b78bdc596e/fix--main--one && … claude … 'You are the code stage of the fix main--one, …'"]; the last pass: exit: Some(0)
stderr: boomdrive 0.0.0: keeping 1 repository from …/home/.config/boomdrive/config.toml; …
; the runner's branch carries: {… "drive":"local", … "stages":[{"name":"code","state":"delivered", …}], …
  "submission":{"read":{"could_not_read":{"reason":"sluice overview: sluice host answers on no socket at …/sluice/host-634b73c5de.sock (No such file or directory (os error 2))"}},"submits":1,"send_backs":0,"verdict":null,"waiting":null,"held":false},
  "cannot_read":["the merge queue: sluice overview: sluice host answers on no socket at …/sluice/host-634b73c5de.sock (No such file or directory (os error 2))",
                 "the merge queue's inbox: sluice inbox: no sluice host runs, and a read starts none: `sluice daemon` keeps one running, and a command that changes something starts one"],
  … "waits_on":"merge_queue"}
```

The place's code stage delivered, and the fix was submitted once. After that, no sluice host answered on the scratch socket. The runner could not read the submission, so it never carried the fix as held. The test then never appended crew's send, and the fix did not land within 120 seconds.

`a_change_the_drive_is_given_lands` starts the set's flume host (line 793). It starts no sluice host. From sluice v0.116.3, which the set pins, a read starts no sluice host, and `sluice host` ends once it is idle. Task 5.5 found this cause in `a_submission_sluice_has_no_record_of`. There, `Family::sluice_host` now runs `sluice daemon` first. `quick_start.rs` has no such host for this test.

The previous verify run did not reach this test: nextest stopped at its first failure, at test 506 of 794.

These tests of the change pass:
- `family.rs`: `the_sets_flume_takes_the_runner_as_a_recipient`, `a_submission_sluice_has_no_record_of`, `the_runners_link_to_the_sets_flume_host`, `a_place_the_runner_launches_goes_to_the_attached_drives_store`, `a_place_the_runner_launches_goes_to_flume_local`, `the_sets_sluice_takes_each_of_the_runners_asks`
- `quick_start.rs`: `sluices_file_lands_on_main`, `flumes_file_opens_agents_in_herdr`

## OpenSpec

- `openspec instructions apply --change the-runner-launches-into-each-drives-store --json` reads `state: all_done`, with 23 of 23 tasks done.
- `openspec validate the-runner-launches-into-each-drives-store --strict`: "Change 'the-runner-launches-into-each-drives-store' is valid".

## The specs against the work

The runner's source under `crates/boomdrive/src` has not changed since `f418ed9e`. The two commits since then, `906af46b` and `6278d69e`, change only `family.rs`, `quick_start.rs` and `tasks.md`.

### work-into-flume

- **A launch names the one drive the host's attachments name.** `attached::Attachments::drives` reads each `host.toml` through `weir_attach::read_attachment`. It gives each drive once, sorted, from a `BTreeSet`. A file that does not read gives no drive. `Drive::id` gives the one drive, else `local`. The carrier reads the drive at each offer's turn (`carry.rs`, `launch_args`).
  - Unit tests cover each scenario: one drive, none, two accounts that name one drive, two drives, a `host.toml` that does not read, and a file written between two reads.
  - In `offers.rs`, `a_host_attached_to_one_drive`, `a_host_attached_to_two_drives` and `an_attachment_made_while_the_runner_runs` test the argv of the launch.
- **The attachments are read where flume keeps them.** `accounts_from` uses `$XDG_CONFIG_HOME/flume/accounts` where that path is absolute, else `$HOME/.config/flume/accounts`. The runner reads the folder and writes nothing in it. The units `a_scratch_configuration_home` and `no_xdg_config_home` cover this.
- **Several attached drives are said once while they stand.** `attached::Several` keeps what it last said. `run.rs` keeps one `Several` for each part across its passes. The units `said_once_while_they_stand` and `said_again_once_they_change` cover this.
- **A launch is one `flume launch`.** `--drive` follows `--name`. `flume.rs` `a_launch_with_every_flag` and `offers.rs` `a_units_launch` check this, with `--drive local`.
- **A bolt is a launch.** `bolts.rs` `a_bolt_and_its_unit` checks both launches with `--drive local`.
- **The least Flume.** `flume::LEAST` is `(0, 41, 0)`. These tests read `flume 0.38.3` as below the least and `flume 0.41.0` as at it:
  - `offers.rs`: `a_flume_older_than_the_least`, `a_flume_at_the_least` and `said_once_while_it_lasts`
  - `statuses.rs`: `nothing_confirmed_below_the_least`

### running

- **The socket is flume host's own.** `flume_host::PROTOCOL` is 4. `flume_host.rs` `another_protocol` reads protocol 1 as refused, with words that name 1 and 4. `protocol_4` reads the document. The stub `serve` in `fakes/mod.rs` answers with protocol 4.

### family-packages

- **The set's Flume runs in a flume home of the tests' own.** Each family test that asks the set's Flume to launch, confirm or relay first starts `family.flume_host()`. `quick_start.rs` starts the set's flume host for `sluices_file_lands_on_main` too.
- **A place the runner launches is in the store of the drive it names.** `a_place_the_runner_launches_goes_to_the_attached_drives_store` and `a_place_the_runner_launches_goes_to_flume_local` pass.
- **The runner's link to the set's flume host holds.** `the_runners_link_to_the_sets_flume_host` passes.
- **The runner's tests pass with the set's own tools. Not met.**
  - `boomdrive::quick_start a_change_the_drive_is_given_lands` fails, as given above. It runs the set's Flume and sluice, and with no sluice host running, its fix does not land.
  - "A submission sluice has no record of" now holds: `a_submission_sluice_has_no_record_of` passes with the set's sluice daemon running.
  - `the_sets_flume_takes_the_runner_as_a_recipient` reads its argv with `--drive local`, and it passes.

### Other

- The set pins flume `v0.41.0` and sluice `v0.116.3`. In `flake.lock`, only flume's entry moves from the branch's base, `38354a35`.
- The decision `the-runner-launches-into-the-one-drive-its-host-is-attached-to` is proposed in Boom and is not yet accepted.

## What the code stage must do

1. Make `boomdrive::quick_start a_change_the_drive_is_given_lands` pass with the set's sluice v0.116.3. Keep a sluice host running on the scratch host for the whole test, so the runner can read the fix's submission. Task 5.5 does this for `family.rs` with `sluice daemon`.
2. Then run `boomdrive:test` and `nix:test` through to their end.
