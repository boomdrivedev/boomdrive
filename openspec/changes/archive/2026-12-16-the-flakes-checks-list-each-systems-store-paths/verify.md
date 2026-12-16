# Verify

The verify stage of `the-flakes-checks-list-each-systems-store-paths`, on
`change/the-flakes-checks-list-each-systems-store-paths` at `dfa1f372`,
cut from `bolt/the-flakes-checks-list-each-systems-store-paths` at
`0d11dd46`, 2026-12-16.

The checks pass, OpenSpec's commands pass, and the work meets every
requirement and scenario of the change's two specs. The change is ready
to archive.

## The checks

`sluice exec bolt/the-flakes-checks-list-each-systems-store-paths`, run
once with no command, exited 0: `passed: 34 tasks (24 replayed)`, with
10 results recorded under their keys for `dfa1f37`. It ran the
`#check-static` tasks that the head's changes affect since `0d11dd4`:
each crate's format, lint and type check, `boomdrive:count`,
`nix:format`, `nix:lint`, `nix:typecheck`, `policies:*`, `examples:*`,
`models:typecheck`, `root:format`, `root:commits`, `root:licenses`,
`site:check`, `site:workflow` and `site-address:*`.

That run did not include `nix:set-lists`. sluice read the gate from the
bolt's policy at `0d11dd4`, which requires `#check-static` alone. The
first gate that requires `nix:set-lists` is the one whose policy holds
this change.

The task's own evidence is the apply stage's run, which moon recorded
in `.moon/cache/states/nix/set-lists/lastRun.json`: exit 0, at
2026-12-16 15:48 on commit `e21cdae1` with no uncommitted change.
`wc -l dist/set-*` gives 22 lines for each of `x86_64-linux`,
`aarch64-linux` and `aarch64-darwin`, and
`grep -c -- '-boomdrive$' dist/set-aarch64-darwin` gives 1, as task
2.2 asks.

## OpenSpec

- `openspec instructions apply --change the-flakes-checks-list-each-systems-store-paths --json`
  gives `state: all_done`: all 7 tasks, 1.1 to 4.1, are done.
- `openspec validate the-flakes-checks-list-each-systems-store-paths --strict`
  gives `Change 'the-flakes-checks-list-each-systems-store-paths' is valid`.

## Requirements and scenarios

### binary-cache

| Requirement / scenario | Where it holds | Evidence |
|---|---|---|
| The flake lists each system's store paths / *Each system's list* | `flake.nix` `lib.setLists`, `nix/tests/set-lists.nix` "Each system's list" | `nix:test`, exit 0 at 15:47, "every case holds" |
| A tree with no commit has no list / *No commit* | `flake.nix` throws where `inputs.self ? rev` is false, `nix/tests/set-lists.nix` "No commit" | `nix:test`, as above |

### merge-gate

| Requirement / scenario | Where it holds | Evidence |
|---|---|---|
| Every branch's gate requires check-static and the flake's lists / *boomdrive's policy* | `.config/sluice.toml`: `[branches."bolt/*"]` and `[branches.main]` require `["#check-static", "nix:set-lists"]` | `cargo test -p boomdrive --test rules every_branch_requires_check_static_and_the_flakes_lists`: ok |
| … / *Each check runs on a host* | `.config/sluice.toml` has no `[pools]` and no `[place]` | the same test: ok |
| One gate task writes the flake's lists and builds nothing / *The task* | `nix/moon.yml` `set-lists`: script, `env` with `$vcsRevision`, inputs, the three outputs, `system` toolchain, no `tags` | `nix:test` "The task": ok |
| … / *A run on a checkout* | `dist/set-<system>` | the apply stage's run of `nix:set-lists` at `e21cdae1`: exit 0, 22 lines each, one `-boomdrive` line |
| … / *Not one of the static tasks* | `crates/boomdrive/tests/rules.rs` | `cargo test -p boomdrive --test rules the_static_checks_are_each_projects_format_lint_and_type_check`: ok |

The documents that design D6 names, CLAUDE.md's Checks section and
layers table, `README.md`, the policy's comments and
`openspec/config.yaml`'s context, each name `nix:set-lists` beside
`#check-static`. `root:format` and `root:changes` passed (exit 0).

## Notes

- Design D4 relies on `the-flakes-list-check-keys-on-its-commit`,
  proposed to Boom in entry 6296. No version of it is accepted yet.
- The design's open question stays open: how each version of the flake
  gets the list of its own landed commit. It changes no requirement of
  this change, and the cache bolt waits on the person's answer.
