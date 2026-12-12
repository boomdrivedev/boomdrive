# Proposal

## Why

The accepted invariant `a-host-fetches-only-for-an-act-even-under-load@19964faff924` gives boomdrive's count: 100 wakes of a crew part in one minute make 4 passes at most. It says the gate of each branch runs the count, so each landing runs it, and it names "a count that runs only by hand, outside the gate" as a break of the rule. The count is `crates/boomdrive/tests/parts.rs`, on tokio's paused clock, which landed with `a-crew-parts-wake-keeps-a-floor`. Today it runs only in `boomdrive:test`, tagged `check-fast`, which no gate requires: the merge-gate spec holds `check-static` to each project's format, lint and type check, so no test runs in a gate (the user, 2026-12-03).

Before: no test runs in any gate of boomdrive's. Now: one test runs in every gate, the count of a crew part's passes, as sluice's `count` and flume's `calls` run their own counts in their gates.

## What Changes

- A task of its own, `boomdrive:count`, runs `cargo nextest run -p boomdrive --test parts`, tagged `check-static` alone, so the gate of `main` and of each bolt runs it. It is a script, so it takes no argument after `--`. Its inputs are the crates' sources, `.config/nextest.toml`, the cargo manifest and lock, and the shell's and toolchain's pins: its tests start no process and read only the crates' files.
- `boomdrive:test`, tagged `check-fast`, still runs every test of the crate, `tests/parts.rs` among them, so the count is in no second task of `check-fast` (`one-task-per-check`).
- `crates/boomdrive/tests/rules.rs` holds `boomdrive:count` among the static tasks, in `check-static` alone, running `tests/parts.rs`, with `boomdrive:test` running the whole suite; and each task in either layer takes the sources of every crate it builds.
- The words that say no test runs in a gate, `.config/sluice.toml`'s, `.moon/workspace.yml`'s and `openspec/config.yaml`'s comments, the root's `CLAUDE.md` and `README.md`, name the count as the one test the gate runs.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `merge-gate`: the tasks tagged `check-static` include `boomdrive:count`, and a requirement of its own holds it to the count of a crew part's passes, `tests/parts.rs`, the one test a gate runs.

## Impact

- `crates/boomdrive/moon.yml` (the task `count`) and `crates/boomdrive/tests/rules.rs`.
- `.config/sluice.toml`, `.moon/workspace.yml`, `openspec/config.yaml`, `CLAUDE.md` and `README.md`: comments and words only; each branch's `required` stays `["#check-static"]`.
- Each landing that affects the project `boomdrive` builds the crate's test binary `parts` and runs its tests, on a paused clock, in seconds once built.
- No host moves by hand.
