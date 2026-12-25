# Verify

The checks pass, every task is done, and the work meets every requirement and scenario of the change's specs. The change is ready to archive.

Verified at `d116b41b0`, against `bolt/the-runners-package-names-its-whole-sources-tree` at `24d26c4`.

## The checks

`sluice exec bolt/the-runners-package-names-its-whole-sources-tree` ran once, with no command, and exited 0: 49 tasks passed and are recorded for `d116b41`. No task was red. They are:

- `boomdrive`: `format`, `lint`, `count` (25 tests), `test` (1028 passed; the one skipped is a helper process marked `#[ignore]`, there before the change).
- `boomdrive-program`: `format`, `lint`, `test` (1 test).
- `boomdrive-control`, `boomdrive-crew`, `boomdrive-hosted`, `boomdrive-versions`: `format`, `lint`, `test` (49, 214, 235 and 11 tests).
- `nix`: `format`, `lint`, `typecheck`, `test`, `mac-sh`, `set-lists`.
- `root`: `format`, `licenses`, `commits`, `component`, `install`, `releases`, `workflow`.
- `policies` and `examples`: `format`, `lint`, `typecheck`, `test`. `models`: `typecheck`.
- `site`: `check`, `build`, `test`, `workflow`. `site-address`: `format`, `lint`, `typecheck`, `test`.

The two `install` tasks of `site` and `site-address` ran too. The run held no `root:openspec`, `root:release-install` or `nix:release-versions`, which the merge queue runs.

`nix:tree` is in no gate and was not run again. moon's record of its last run, exit 0, names git's tree `d5b877848c620dfe899f58c8c6521354b99663d4`, which is the tree of `73245a5d0`. The one commit since, `d116b41b0`, changes only this change's `tasks.md`.

## OpenSpec

- `openspec instructions apply --json`: 12 of 12 tasks complete.
- `openspec validate --strict`: the change is valid.

## The deltas

| Requirement | Outcome | Proven by |
|---|---|---|
| `running`: boomdrive names its root tree and its build | met | `the_program_names_its_tree_and_its_build`, `the_version` and `no_command` of `running.rs`; a build given its id, in a checkout and outside one, by weir's tests at the pinned revision, read there and not run, with the build below |
| `running`: The runner names itself by its root tree wherever it names itself | met | `each_tools_first_line_and_one_not_there` of `hello.rs`, the started line in `running.rs` and `dropped.rs`, `a_status_ask` and `a_subscription` of `flume_host.rs` |
| `running`: A build of the runner takes its tree id by weir's crate | met | `only_the_programs_package_holds_its_tree_id` |
| `running`: Only the program's own package holds the tree id | met | `only_the_programs_package_holds_its_tree_id`, `the_crates_depend_as_decision_1_has_them`, `the_version`, `the_program_names_its_tree_and_its_build` |
| `family-packages`: The runner's package names no version and gives its build the root tree | met | `nix:test`, "The runner names no version and is given its tree"; `nix:tree` |
| `family-packages`: Two commits with one tree give one runner | met | `nix:test`, its two cases on one source and on another; `nix:tree` |
| `family-packages`: The task that builds the runner is in no gate | met | `no_gate_builds_the_runner_with_nix` |

## A build in a checkout with changes that no commit holds

`cargo build -p boomdrive-program` ran twice in this checkout, and `boomdrive --version` was read after each:

| Checkout | Tree id named | Git's own id |
|---|---|---|
| clean, at `d116b41b0` | `43c0bdf02c16f296907d5fc980d72539b73042c8` | the same, `d116b41b0^{tree}` |
| one line added to `crates/boomdrive-program/src/main.rs`, not committed | `1303876168ab8b2351d4bfaf2356d43ed5902f00` | the same, by `write-tree` of the files on disk |

The second id is a tree's, and no commit of any branch has that tree. The line was taken out again.

## The tests that start the example

The library's tests start `crates/boomdrive/examples/boomdrive.rs`. The shipped program and the example are one call of `boomdrive::command::main`, and differ only in the `Build` they give it, so each test of a command still runs the code that ships. No test was dropped but the two of `build/revision.rs`, whose logic is gone, and which weir's own tests replace.

Only `the_program_names_its_tree_and_its_build` starts the shipped program built by cargo. It alone proves, in a gate, that:

- the package `boomdrive-program` builds a program named `boomdrive` that starts and exits 0;
- its build script gives `BOOMDRIVE_TREE` and `BOOMDRIVE_BUILD`, and `src/main.rs` hands both to the library, each in its place;
- `--version` and `-V` of that program print them.

It compares the program with its own build's variables, so it does not prove that the id is git's. In this repository `nix:tree` alone proves that, for the Nix build, and no gate runs it; for a cargo build it rests on weir's tests and on the build above.

## Words left behind

Nothing outside the archive names `BOOMDRIVE_REVISION` once the change is archived, by a trial of the archive in a scratch clone. These words stay. They change no behaviour and hold back no archive:

- Two scenario titles of the `running` spec, "The revision and the build" and "A build given its revision", over text that names the tree id. OpenSpec refuses a modified requirement that drops a scenario's title, as a trial with new titles showed.
- "the binary's crate" and "the binary's sources" in the `control-plane-interface` spec's requirement "The protocol is held in the hosted implementation's crate alone", and in comments of `crates/boomdrive/tests/rules.rs`. They mean `crates/boomdrive`, now the library. The requirement's scenario names `boomdrive` and holds.
