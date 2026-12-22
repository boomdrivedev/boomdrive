# Proposal

## Why

crew launches each unit that is not a chore as the kind that `unit_kind` names in its drive's entry of `~/.config/crew/teams.json`, and launches no unit of a drive whose entry names none (`crew-launches-each-unit-as-the-kind-its-drive-entry-names@abcadea5f87c`). On a Mac Nix does not configure, `boomdrive setup` has that entry written by `crew drive set`, which now requires `--unit-kind` and gives it no default, so a setup that does not pass the flag is refused.

## What Changes

- `boomdrive setup` passes `--unit-kind change` to `crew drive set` for each drive it sets up, at a first setup and at each later one, so the drive's entry names the kind crew launches each new unit of the drive as.
- Setup gains no flag, asks no question and reads no `unit_kind` from crew's file.
- The README's account of setup's step names the flag.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `setup`: the arguments setup gives `crew drive set` hold `--unit-kind change`, after `--review`, for every drive set up.

## Impact

- `crates/boomdrive-crew/src/setup.rs`: `drive_set`'s arguments, and its unit tests.
- `crates/boomdrive-crew/tests/setup.rs` and `crates/boomdrive/tests/setup.rs`: the flag in crew's arguments, for each drive set up and through the binary.
- `README.md`: setup's step that names the drive in crew's file.
- crew: the flag is `crew drive set`'s from crew's change `crew-launches-each-unit-as-the-kind-its-drive-entry-names` on. A crew before it refuses the flag, so this change ships in the same set as that crew release.
