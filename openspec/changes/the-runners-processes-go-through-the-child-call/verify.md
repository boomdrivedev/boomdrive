# Verify: the-runners-processes-go-through-the-child-call

Verified on `change/the-runners-processes-go-through-the-child-call` at
`803f3659`, against `bolt/the-runner-starts-each-process-through-the-child-call`
(`8ef37407`).

**Outcome: not archived.** The checks fail on one lint error in
`crates/boomdrive/src/sluice.rs`. OpenSpec's tasks and strict validation
pass, and the code meets each requirement and scenario on reading. The
change goes back to its apply stage to fix the lint.

## The checks

`sluice exec bolt/the-runner-starts-each-process-through-the-child-call`,
run once with no command: the checks the worktree's changes affect since
`8ef3740`. 25 tasks: 24 completed (1 cached), **1 failed:
`boomdrive:lint`**.

```
boomdrive:lint | error: direct cast of function item into an integer
boomdrive:lint |    --> crates/boomdrive/src/sluice.rs:627:57
boomdrive:lint |     |
boomdrive:lint | 627 |         unsafe { libc::signal(libc::SIGINT, interrupted as libc::sighandler_t) };
boomdrive:lint |     |                                                         ^^^^^^^^^^^^^^^^^^^^^
boomdrive:lint |     |
boomdrive:lint |     = note: `-D function-casts-as-integer` implied by `-D warnings`
boomdrive:lint |     = help: to override `-D warnings` add `#[allow(function_casts_as_integer)]`
boomdrive:lint | help: first cast to a pointer `as *const ()`
boomdrive:lint |     |
boomdrive:lint | 627 |         unsafe { libc::signal(libc::SIGINT, interrupted as *const () as libc::sighandler_t) };
boomdrive:lint |     |                                                         ++++++++++++
boomdrive:lint |
boomdrive:lint | error: could not compile `boomdrive` (lib test) due to 1 previous error
```

The line is in the test `sluice::tests::a_process_that_notes_sigint`,
added in `3664b1d4`. Rust 1.99.1, which this change pins (task 1.2), warns
on a function item cast straight to an integer, and clippy's
`-D warnings` makes that an error. `boomdrive:typecheck` passes with the
same line as a warning.

Every other task passed: `boomdrive:format`, `boomdrive:typecheck`, the
format, lint and type check of `boomdrive-control`, `boomdrive-crew` and
`boomdrive-hosted`, `nix:format`, `nix:lint`, `nix:typecheck`,
`root:format`, `root:workflow`, `site:check`, `site:workflow`,
`site-address:format`, `site-address:lint`, `site-address:typecheck`,
`models:typecheck` (cached), and the installs of `site` and
`site-address`.

## OpenSpec

- `openspec instructions apply --change the-runners-processes-go-through-the-child-call --json`:
  state `all_done`, 39 of 39 tasks done.
- `openspec validate the-runners-processes-go-through-the-child-call --strict`:
  `Change 'the-runners-processes-go-through-the-child-call' is valid`.

## The specs against the work

Read in the code at `803f3659`. This stage ran no test: the tests that
each task names were the apply stage's to run.

### child-processes

| Requirement | Where the work meets it |
|---|---|
| Each process the runner starts runs in a group of its own with its record | Each process start in the three crates builds a `Command` and hands it to `Call::new(<word>, …)` through a `Run` (`git.rs`, `flume.rs`, `sluice.rs`, `millpond.rs`, `hello.rs`, `setup.rs`, crew's `read.rs`, `reported.rs`, `setup.rs`, hosted's `key.rs`) or to `Children::start` through `OnEdge` (Flume's relay and sluice's ask of a preview). No `Command::output`, `status` or `spawn` is left outside the tests. Scenarios: tasks 4.3 and 4.4. |
| The runner ends the groups an earlier runner left when it starts | `Runner::start_with` takes the lock, then calls `children::own` on the data directory, which sweeps, before the keeper's `ready` and before git's version. Scenarios: tasks 3.3, 3.4 and 3.5. |
| The runner runs at most 64 children at one time | `CHILDREN = 64`, given to `children::own` by `Runner::start_with`. Scenarios: tasks 2.1, 2.2 and 2.6. |
| A call to a remote ends with its whole group at its limit | `Git::call_remote` and crew's `Store::hosts` run through `Halting` with `Call::with_limit(TRY_FOR)`. Scenarios: tasks 2.5, 4.2 and 6.1. |
| The runner's halt ends each call to a remote in flight | `Halting::output` returns the halted `Ended` with the halt set, before any record. `halting` races the start and the wait against `halt.wait()`, and ends the child through `Child::end`. Flume's calls go through the plain `Run`. Scenarios: tasks 2.3, 2.4, 3.6 and 4.5. |
| No child of the runner outlives it | `Runner::end` drops the control plane, then stops the runner's `Tasks` on the edge. `run::main` calls it after `keep` or `once`. Scenario: task 3.2. |
| A command with no runtime starts its processes through the child call | `children::direct` makes the data directory and gives `Direct::new`. `enroll`, `forge-token` (by `Deferred`) and `setup` use it. Scenario: tasks 8.1 to 8.4. |
| A preview's ask runs in a group of its own and is interrupted at the patience | `sluice::Cli::run_patiently` starts the ask through `OnEdge::start`, its output and errors on two temporary files, and sends `SIGINT` to the leader alone at the patience. Scenario: task 5.4. |
| A terminal's relay runs in a group of its own | `flume::Cli::relay` starts through `OnEdge::start` with three pipes, and the terminal holds the `Child`. Scenario: task 5.2. |

### crew-control-plane

| Requirement | Where the work meets it |
|---|---|
| crew's command is bounded as the runner's calls are | `reported::reported` runs `Call::new("crew", …).with_limit(program.limit)` through the halting `Run`, and keeps its words for the limit and the halt. Scenarios: tasks 6.3, 6.4 and 6.5. |

### running

| Requirement | Where the work meets it |
|---|---|
| boomdrive run refuses to start rather than run blind | The configuration and `HOME` are read before anything is made. The data directory, its lock and `children/` come before git's version, which runs through the children. Scenario: task 3.1. The README's refusal paragraph says so (task 9.1). |

## Open beside the change

The design's decision, `the-runners-processes-go-through-weir-residents-child-call`,
is proposed in Boom and has no accepted version. The work relies on the
accepted `each-process-a-tool-starts-goes-through-weir-residents-child-call@2bce19daa836`,
which binds boomdrive. Accepting the proposed claim is the person's act.
It does not hold the archive back.
