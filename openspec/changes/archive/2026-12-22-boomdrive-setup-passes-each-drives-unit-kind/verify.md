# Verify

The verify stage of `boomdrive-setup-passes-each-drives-unit-kind`, on `change/boomdrive-setup-passes-each-drives-unit-kind` at `3a6aeb2a`, against `bolt/boomdrive-setup-names-each-drives-unit-kind` at `9bee90aa`, on 2026-12-22.

**Verdict: the work holds.** The repository's checks pass on this head, OpenSpec's checks pass, and the work meets every requirement and scenario of the change's specs.

## The checks

`sluice exec bolt/boomdrive-setup-names-each-drives-unit-kind`, with no command, exited 0: `passed: 16 tasks (2 replayed)`, `recorded 14 results under their keys for 3a6aeb2`.

- `boomdrive-crew:test`: 201 tests run, 201 passed. `boomdrive:test`: 1003 tests run, 1003 passed, 1 skipped. `boomdrive:count`: 20 tests run, 20 passed.
- `nix:test`, `nix:typecheck`, `nix:set-lists`, `root:format`, `root:changes`, `site:build` and `site:test` passed, with the format, lint and type check of `boomdrive` and `boomdrive-crew`.
- sluice ran again the 4 tasks it had replayed with no recorded result, the format and lint of `boomdrive` and `boomdrive-crew`, and all 4 passed.

The command was called twice. The first call was made from the change's own folder by this stage's mistake: sluice exited 3, `does not appear to be a git repository`, before it ran any check. The second, from the place's root, is the one run of the checks.

## OpenSpec

- `openspec validate boomdrive-setup-passes-each-drives-unit-kind --strict`: `Change 'boomdrive-setup-passes-each-drives-unit-kind' is valid`.
- `openspec instructions apply --change boomdrive-setup-passes-each-drives-unit-kind --json`: `state` is `all_done`, with 6 of 6 tasks complete.

## The specs against the work

### setup

| Requirement | Met by |
|---|---|
| Each drive set up names change as its unit kind (added) | `drive_set` in `crates/boomdrive-crew/src/setup.rs` puts `--unit-kind` and the constant `UNIT_KIND`, `change`, once and with no condition. `set_up` is its only caller outside tests, so each setup of a drive, first or later, gives it. The value is in no flag, question or field of `Settled`, and nothing reads `unit_kind` from crew's file. |
| Scenario: Each drive names its unit kind | `each_drive_set_up_names_its_unit_kind` in `crates/boomdrive-crew/tests/setup.rs` sets up `home`, `work` and `home`, and holds three calls of crew, each with `--unit-kind change` once. Passed. |
| crew names the drive by its own command (modified) | `drive_set` puts the flag after `--review` and before the first `--repositories`. `crews_flags_are_the_drives_answers` holds the whole list of arguments in order. Passed. |
| Scenario: crew's flags | `crews_flags_through_setup` in `crates/boomdrive/tests/setup.rs` holds crew's one call through the binary, with ` --unit-kind change` right after ` --review 5 4`. Passed. |

The README's item 3 of what `boomdrive setup` does names `--unit-kind change`, as task 2.1 asks.

## For the release

The `crew` on this host's `PATH` names no `--unit-kind` in `crew drive set --help`, so it is older than the flag, and by the design's Decision 3 a setup with it is refused. The tests run a stand-in for crew. The design's first risk covers this: the runner ships in the same set as the crew release that takes the flag.
