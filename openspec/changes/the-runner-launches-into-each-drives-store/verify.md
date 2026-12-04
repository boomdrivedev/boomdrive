# Verify: the-runner-launches-into-each-drives-store

The verify stage ran its checks on `change/the-runner-launches-into-each-drives-store` at `f418ed9e`, on 2026-12-04.

**Verdict: not archived.** The whole checks fail. One test of `boomdrive:test` fails. That test is the family-packages scenario "A submission sluice has no record of", and the change's delta restates it under "The runner's tests pass with the set's own tools". The change goes back to its code stage.

## The whole checks

The verify stage ran both layers once:
`devenv shell -- sluice exec main -- moon run ':#check-static' ':#check-fast'`. The run exited 1.

| Outcome | Tasks |
|---|---|
| **Failed** | `boomdrive:test` |
| **Not finished** (moon cancelled it when `boomdrive:test` failed) | `nix:test` |
| Passed | `boomdrive:format`, `boomdrive:lint`, `boomdrive:typecheck`; `boomdrive-control:format`, `:lint`, `:typecheck`, `:test`; `boomdrive-crew:format`, `:lint`, `:typecheck`, `:test` (cached); `boomdrive-hosted:format`, `:lint`, `:typecheck`, `:test`; `nix:format`, `nix:lint`, `nix:typecheck`, `nix:mac-sh` (cached); `models:typecheck` (cached); `root:format`, `root:toolchain`, `root:specs` (29 passed, 0 failed), `root:changes` (cached), `root:commits`, `root:releases`, `root:versions`, `root:workflow` (cached), `root:install` (cached); `site:install`, `site:check`, `site:build`, `site:test`, `site:workflow` (each cached) |

`boomdrive:test` ran 506 of 794 tests: 505 passed and 1 failed. Nextest stopped at the failure, so 288 tests did not run. The failure, as the run gave it:

```
FAIL [   1.464s] (489/794) boomdrive::family a_submission_sluice_has_no_record_of
thread 'a_submission_sluice_has_no_record_of' panicked at crates/boomdrive/tests/family.rs:441:5:
assertion `left == right` failed: Output { status: ExitStatus(unix_wait_status(768)), stdout: "{\"error\":{\"kind\":\"internal\",\"message\":\"no sluice host runs, and a read starts none: `sluice daemon` keeps one running, and a command that changes something starts one\",\"next\":[\"sluice daemon\"]}}\n", stderr: "sluice: no sluice host runs, and a read starts none: `sluice daemon` keeps one running, and a command that changes something starts one\n" }
  left: Some(3)
 right: Some(1)
```

The test expects exit 1 and an error of kind `not_found`. The set's sluice, asked `status 99 --branch main --json` in the scratch repository, exits 3 with `internal`: "no sluice host runs, and a read starts none". The test sends that read with no sluice host running, so the read cannot answer.

Since the branch's base, `38354a35`, three things are the same: the test, the `Family` helpers it uses, and the set's sluice in `flake.lock`. In `flake.lock`, the change moves only flume, from `v0.38.3` to `v0.41.0`. The change's delta for family-packages still says that this scenario holds, in its MODIFIED "The runner's tests pass with the set's own tools". On the branch, it does not hold.

The four tests that the change adds to `family.rs` pass:
- `the_runners_link_to_the_sets_flume_host`
- `a_place_the_runner_launches_goes_to_flume_local`
- `a_place_the_runner_launches_goes_to_the_attached_drives_store`
- `the_sets_sluice_takes_each_of_the_runners_asks`

## OpenSpec

- `openspec instructions apply --change the-runner-launches-into-each-drives-store --json` reads `state: all_done`, with 21 of 21 tasks done.
- `openspec validate the-runner-launches-into-each-drives-store --strict`: "Change 'the-runner-launches-into-each-drives-store' is valid".
- Task 1.2: `release-preview --config <main's cliff.toml>` lists the four `Host-move` steps of `6d34c4a9` under "Moving a host".

## The specs against the work

### work-into-flume

- **A launch names the one drive the host's attachments name.** `attached::Attachments::drives` reads each `host.toml` through `weir_attach::read_attachment`. It gives each drive once, sorted. A file that does not read gives no drive. `Drive::id` gives the one drive, else `local`. The carrier reads the drive at each offer's turn (`carry.rs`, `launch_args`).
  - Unit tests cover each scenario: one drive, none, two accounts that name one drive, two drives, a `host.toml` that does not read, and a file written between two reads.
  - In `offers.rs`, `a_host_attached_to_one_drive`, `a_host_attached_to_two_drives` and `an_attachment_made_while_the_runner_runs` test the argv of the launch.
- **The attachments are read where flume keeps them.** `accounts_from` uses `$XDG_CONFIG_HOME/flume/accounts` where that path is absolute, else `$HOME/.config/flume/accounts`. The runner reads the folder and writes nothing in it. The units `a_scratch_configuration_home` and `no_xdg_config_home` cover this.
- **Several attached drives are said once while they stand.** `attached::Several` keeps what it last said. `run.rs` keeps one `Several` for each part across its passes, beside `Least`. The units `said_once_while_they_stand` and `said_again_once_they_change` cover this.
- **A launch is one `flume launch`.** `--drive` follows `--name`. `flume.rs` `a_launch_with_every_flag` and `offers.rs` `a_units_launch` check this, with `--drive local`.
- **A bolt is a launch.** `bolts.rs` `a_bolt_and_its_unit` checks both launches with `--drive local`.
- **The least Flume.** `flume::LEAST` is `(0, 41, 0)`, and its words name a drive and protocol 4. These tests read `flume 0.38.3` as below the least and `flume 0.41.0` as at it:
  - `offers.rs`: `a_flume_older_than_the_least`, `a_flume_at_the_least` and `said_once_while_it_lasts`
  - `statuses.rs`: `nothing_confirmed_below_the_least`

### running

- **The socket is flume host's own.** `flume_host::PROTOCOL` is 4. `flume_host.rs` `another_protocol` reads protocol 1 as refused, with words that name 1 and 4. `protocol_4` reads the document. The stub `serve` in `fakes/mod.rs` answers with protocol 4.

### family-packages

- **The set's Flume runs in a flume home of the tests' own.** Each family test that asks the set's Flume to launch, confirm or relay first starts `family.flume_host()`.
- **A place the runner launches is in the store of the drive it names.** `a_place_the_runner_launches_goes_to_the_attached_drives_store` and `a_place_the_runner_launches_goes_to_flume_local` pass.
- **The runner's link to the set's flume host holds.** `the_runners_link_to_the_sets_flume_host` passes.
- **The runner's tests pass with the set's own tools. Not met.**
  - "A submission sluice has no record of" fails, as given above.
  - `the_sets_flume_takes_the_runner_as_a_recipient` reads its argv with `--drive local`.
  - Of the other family scenarios, `the_sets_sluice_takes_each_of_the_runners_asks` passed. The 288 tests that did not run include the rest of them.

### Other

- The set pins flume `v0.41.0`, and only flume's entry of `flake.lock` moves.
- The five weir crates are at `4ab932dba7e9e4f0b9631b481fa0da7fd7dc59d3` in `Cargo.toml` and `Cargo.lock`, and `nix/packages/git-crates.nix` holds that revision and its hash.
- `README.md` says that each launch names `--drive`. It also gives the line for several drives, Flume 0.41.0 or later, and protocol 4.
- The decision `the-runner-launches-into-the-one-drive-its-host-is-attached-to` is proposed in Boom and is not yet accepted.

## What the code stage must do

1. Make `boomdrive::family a_submission_sluice_has_no_record_of` pass with the set's sluice. Then the family-packages scenario "A submission sluice has no record of" holds again.
2. Then run `boomdrive:test` and `nix:test` through to their end.
