# Tasks

Work through the tasks in order. A task is done once the check it names passes, run as it names it. The groups are headings for reading.

- **Commits.** Both groups commit as `feat(boomdrive-crew): setup names each drive's unit kind`.
- **What no task changes.** `Asked`, `Held`, `Settled`, `held`, `settle` and setup's own flags.

## 1. The flag in crew's arguments

- [x] 1.1 `drive_set` in `crates/boomdrive-crew/src/setup.rs` puts `--unit-kind` and the constant `UNIT_KIND`, `change`, after `--review` and before the first `--repositories`, for every drive (design Decisions 1 and 2). The constant's comment names `crew-launches-each-unit-as-the-kind-its-drive-entry-names`, and the file's header and `drive_set`'s comment name the flag. The unit test `crews_flags_are_the_drives_answers` holds the two words in that place. True when `devenv shell -- cargo test -p boomdrive-crew --lib crews_flags_are_the_drives_answers` passes.
- [x] 1.2 `crates/boomdrive-crew/tests/setup.rs` gains the test `each_drive_set_up_names_its_unit_kind`: with the stand-ins, `home` is set up, then `work`, then `home` again, and `crew` has three calls, for `home`, `work` and `home`, each holding `--unit-kind change` exactly once, written out in the test and not taken from `drive_set` (the setup delta, "Each drive names its unit kind"). True when `devenv shell -- cargo test -p boomdrive-crew --test setup each_drive_set_up_names_its_unit_kind` passes.
- [x] 1.3 `crates/boomdrive/tests/setup.rs`'s `crews_flags_through_setup` expects ` --unit-kind change` right after ` --review 5 4` in crew's one call, through the binary (the setup delta, "crew's flags"). True when `devenv shell -- cargo test -p boomdrive --test setup crews_flags_through_setup` passes.
- [x] 1.4 The Rust that tasks 1.1 and 1.2 write is rustfmt's and passes clippy. True when `sluice exec main -- moon run boomdrive-crew:format` and `sluice exec main -- moon run boomdrive-crew:lint` pass.
- [x] 1.5 The Rust that task 1.3 writes is rustfmt's and passes clippy. True when `sluice exec main -- moon run boomdrive:format` and `sluice exec main -- moon run boomdrive:lint` pass.

## 2. The README

- [x] 2.1 The README's item 3 of what `boomdrive setup` does, "names the drive in crew's file", says `crew drive set` is given `--unit-kind change` too, the kind crew launches each new unit of the drive as. True when `grep -n -e '--unit-kind change' README.md` names a line of that item and `sluice exec main -- moon run root:format` passes.
