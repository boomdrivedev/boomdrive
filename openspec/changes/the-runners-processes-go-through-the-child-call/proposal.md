# Proposal

## Why

The runner starts each of its processes with std's `Command`: git, flume, sluice, millpond, crew, the tools' `--version`, macOS's `security` and `systemd-creds`. A process that only reaches no remote runs in the runner's own process group, has no record, counts against no bound and has no limit. A runner that ends by `SIGKILL` leaves each of its process groups running, and nothing ends them. The decision `each-process-a-tool-starts-goes-through-weir-residents-child-call` binds boomdrive, and `workers-end-with-their-owner` asks that each child end with its owner. flume and sluice already start their processes through weir-resident's child call, so the runner is the one tool of the family that does not.

## What Changes

- Each process that boomdrive starts, in each of its crates, goes through weir-resident's one child call, through its seam `Run` or its `Children::start`. Each process runs in a process group of its own, which ends with its owner. Its record is in `children/` of the runner's data directory, written before its program runs.
- `boomdrive run` owns its `Children` on its data directory once it holds the data directory's lock. The sweep then ends each leftover group of an earlier runner that ended, before the first child starts. The runner's edge runtime takes tokio's IO driver, which tokio's child processes need.
- The start's check of git's version is itself a child, so it comes after the lock and the sweep. A runner refused for its git has then made its data directory, its lock and `children/`, and nothing more.
- The runner allows at most 64 children at one time. A call past the bound waits for a place, and a call that waits when the runner stops starts nothing.
- Each git call to a remote takes weir-bounded's `TRY_FOR`, 30 seconds, as its call's limit: a clone's fetch, and crew's listing of the runner branches. crew's command takes its 5 minutes. Past the limit, the call's whole group ends. Each also ends at the runner's halt, through a `Run` of the runner's that ends the child at the halt, so a stop ends each such call in flight and starts none. Every other child runs to its end, and at the runner's end each child that is still running ends with its grace.
- Flume's relay of a terminal and sluice's ask of a preview start through `Children::start` on the runner's edge. A relay keeps its pipes. A preview writes its output and its errors to temporary files and is sent `SIGINT` at the runner's patience, as before.
- `boomdrive setup`, `boomdrive enroll` and `boomdrive forge-token` start their processes through weir-resident's `Direct` on the data directory, which they make where it does not stand.
- boomdrive takes `weir-resident` from weir at the revision of its other weir crates, `e1109212`.
- What each call says on a host does not change: the words of a stopped or halted call, the 30 seconds, the 5 minutes, the 2 seconds' grace and the preview's 20 seconds stay as they are.

## Capabilities

### New Capabilities

- `child-processes`: how the runner starts, bounds, records and ends each process that it starts: the child call, the record and the sweep, the bound, the limit of a call to a remote and its end at the runner's halt, and the end of every child at the runner's end.

### Modified Capabilities

- `crew-control-plane`: crew's command runs through the runner's child call instead of directly through `weir-bounded`, with the same limit, halt and words.
- `running`: a runner refused for its git has made its data directory, its lock and `children/` before the refusal.

## Impact

- Code: `crates/boomdrive/src/git.rs`, `flume.rs`, `sluice.rs`, `millpond.rs`, `hello.rs`, `setup.rs`, `terminal.rs`, `run.rs`, `pass.rs`, `planes.rs`, `enroll.rs`, `forge_token.rs`, and a new `children.rs`; `crates/boomdrive-crew/src/read.rs`, `reported.rs`, `setup.rs` and its opening; `crates/boomdrive-hosted/src/key.rs` and the openings that build a key store.
- Dependencies: `weir-resident` at weir `e11092127c0bb0e299916b708240f92cf3fd63b6`, with its feature `kit` in the dev-dependencies. weir-resident takes LiveStore and process-wrap into the build. LiveStore's Rust client needs Rust 1.99, so the tree's Rust moves to 1.99.1, and the flake's package of the runner holds the hashes of weir-resident and LiveStore's crates.
- On a host: a new folder `children/` in the runner's data directory. No configuration key, flag or environment variable changes.
- Outside this change: weir-branch's own git and `recfix` calls in crew's implementation are weir's code. They keep `weir-bounded` and the runner's halt until weir-branch takes `Run`.
