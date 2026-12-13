# Tasks

## 1. The gate runs the count

- [x] 1.1 Add `boomdrive:count` to `crates/boomdrive/moon.yml`: a script, `cargo nextest run -p boomdrive --test parts`, tagged `check-static` alone, run from the workspace's root, its inputs the four crates' sources, `/.config/nextest.toml`, `/Cargo.toml`, `/Cargo.lock`, `/devenv.nix`, `/devenv.lock`, `/.prototools` and `/rust-toolchain.toml`, with a comment that names `a-host-fetches-only-for-an-act-even-under-load`. Verify: `sluice exec main -- moon run boomdrive:count` passes, running every test of `tests/parts.rs`.
- [x] 1.2 Hold it in `crates/boomdrive/tests/rules.rs`: `the_static_checks_are_each_projects_format_lint_and_type_check` expects `boomdrive:count` among the static tasks, in `check-static` alone, running `--test parts`, and `boomdrive:test` running the whole suite; `each_task_takes_the_sources_of_every_crate_it_builds` reads every task in either layer; `moons_files_are_read` lists the task. Verify: `sluice exec main -- moon run boomdrive:test-files -- --test rules` passes.
- [x] 1.3 Name the count as the one test the gate runs in `.config/sluice.toml`'s, `.moon/workspace.yml`'s and `openspec/config.yaml`'s comments, the root's `CLAUDE.md` and `README.md`, each branch's `required` unchanged. Verify: `sluice exec main -- moon run root:format` passes.
