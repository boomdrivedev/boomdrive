# Design

## Context

See proposal.md for why. The design's decision is the claim `the-runners-processes-go-through-weir-residents-child-call`, proposed to Boom from this design.

Where the runner starts a process today:

| Crate | Where | Program | How |
|---|---|---|---|
| boomdrive | `git.rs` `Git::run`, `bytes`, `ask`, `check_version` | git, local | `Command::output` |
| boomdrive | `git.rs` `Git::call_remote` | git fetch | `weir_bounded::output`, `TRY_FOR`, the runner's halt |
| boomdrive | `flume.rs` `Cli::run`, `Cli::relay` | flume | `output`; `spawn` with three pipes |
| boomdrive | `sluice.rs` `Cli::run`, `run_patiently` | sluice | `output`; `spawn`, drain threads, `SIGINT` at the patience |
| boomdrive | `millpond.rs`, `hello.rs`, `setup.rs` | millpond, each tool's `--version`, setup's programs | `output` |
| boomdrive-crew | `read.rs` `hosts` | git ls-remote | `weir_bounded::output`, `TRY_FOR`, the halt |
| boomdrive-crew | `reported.rs` `run` | crew `_reported` | `weir_bounded::output`, 5 minutes, the halt |
| boomdrive-crew | `setup.rs` `run` | setup's programs | `output` |
| boomdrive-hosted | `key.rs` `Keychain`, `SystemdCreds` | `security`, `systemd-creds` | `output`; `spawn` with a piped input |

The runner's edge is a multi-thread tokio runtime with one worker and only the time driver (`a-residents-core-stays-synchronous-behind-a-tokio-edge`; `the-runtime-flavour-is-chosen-in-main-and-tests-pause-tokios-clock`). The keeping pass runs on `main`'s thread. Each part, each want in flight and each open terminal runs on a std thread of its own. The runner's stop sets its stop flag and its halt, `weir_bounded::Halt`. The halt ends each call to a remote in flight. Each part ends the pass in hand, and a `flume launch` in flight runs to its end (`no-try-of-a-git-call-to-a-remote-runs-past-thirty-seconds`).

weir-resident at `e11092127c0bb0e299916b708240f92cf3fd63b6`, the revision of the runner's five weir crates, holds the child call. Its `children` module is unchanged up to weir's main.

- `Call`: a `Command`, a word, an input, a limit, a grace and how much output to keep.
- `Run`: the synchronous seam, `output(call) -> io::Result<Ended>`.
- `Children`: the form on an edge. `own` sweeps and holds the bound in one semaphore. `start` gives a `Child` with tokio pipes, `wait` and `end`, and dropping it kills the group. `Run::output` is served from a std thread or a blocking-pool thread. The children end at their `Tasks`' stop.
- `Direct`: the form for a process with no runtime.
- `tasks::Tasks`.
- The kit, under the feature `kit`: `Scripted` and real `children()` on a paused clock.

`Call` has no halt.

flume took the same call (`flumes-git-calls-go-through-weir-residents-child-call`). flume host owns `Children`, and each other flume process uses a `Direct`. Each remote call takes `TRY_FOR`. The child call is carried through the build and never kept in a static. This design follows it, and differs only where the runner's stop differs from flume host's.

## Goals / Non-Goals

**Goals:**

- Every process that boomdrive's three crates start goes through `Call`: through `Run`, or through `Children::start` where the runner holds the child's pipes or signals it.
- The sweep, the bound, the limits and the runner's stop behave as the specs `child-processes`, `crew-control-plane` and `running` give.
- Unit tests fake each program through the kit (`weir-residents-kit-makes-a-unit-test-the-easy-test`; `logic-is-tested-as-units-and-few-tests-run-the-binary`).

**Non-Goals:**

- weir-branch's own git and `recfix` calls in crew's implementation. They are weir's code, and they take `Run` in a change of weir's. Until then they keep `weir-bounded`'s group, limit and the runner's halt, with no record.
- How the tests start the binary and their stand-ins. That belongs to `a-leaked-child-fails-its-test`'s one helper, which is a change of its own.
- A `clippy.toml` `disallowed-methods` check on `Command::spawn`, `output` and `status`. Today it would need an exception in about 25 test files. It follows once the tests have their one helper.
- Any change to the words, the limits, the grace or the patience that a host sees.

## Decisions

### 1. One child call, carried through the build

The runner keeps a `weir_resident::tasks::Tasks` and its `Children`. It hands an `Arc<dyn Run>` to each caller that runs a program to its end:

- `Git`, for its local calls;
- `flume::Cli`, `sluice::Cli`, `millpond::Cli` and `hello::Cli`;
- each implementation's opener in `planes.rs`, which gives it to crew's implementation and to the hosted implementation's key store;
- `key::store_for_host`, and every other opener of a key store.

A caller that holds pipes or sends a signal takes the `Children` with the edge: the relay and the preview, decision 6. Each program's call is `Call::new(<program>, command)`, whose word is the program's name: `git`, `flume`, `sluice`, `millpond`, `crew`, `security`, `systemd-creds`, or the tool that `--version` asks.

- Not taken: a static that `main` sets. A test's stand-in would then read another test's call, and the seam would be hidden from the code that runs the program. flume refused this for the same reason.
- Not taken: each crate keeping its own start. `each-process-a-tool-starts-goes-through-weir-residents-child-call` asks for one call.

### 2. The runner's halting `Run` for a call that the halt ends

`crates/boomdrive/src/children.rs` holds `Halting`, a `Run` over the runner's `Children`, its edge and its halt. Its `output(call)`:

- Begun with the halt set, it starts nothing and returns `Ended { status: None, stopped: Some(Stopped::Halted), .. }`, with empty output.
- Otherwise it gives the call's output and errors to two unnamed temporary files, and its input to a null input where the call has none, as `Children::output` does. On the edge it awaits `Children::start(call)` beside `Halt::wait`. The halt during the wait for a place starts nothing.
- It then awaits `Child::wait` beside `Halt::wait`. At the halt it awaits `Child::end`, weir's `SIGTERM`, grace and `SIGKILL`, and names the exit `Stopped::Halted`.
- Once the group has ended, it reads the two files with `weir_bounded::taken`, to the call's `kept`.

The calls that take it: `Git::call_remote`, with `Call::with_limit(TRY_FOR)`, or a test's shorter limit by `trying_for`; crew's listing, with `TRY_FOR`; and crew's command, with its 5 minutes. Their words stay `weir_bounded::stopped` and `weir_bounded::halted`, as each caller words them today. Every other call takes the plain `Children` and runs to its end. `Git` keeps `halted_by`, which now gives its remote calls the halting `Run`. crew's opener keeps its `Halt` for weir-branch and takes the halting `Run` beside it.

No group signal is written in the runner's crates. `Halting` ends a child only through `Child::end` (`no-try-of-a-git-call-to-a-remote-runs-past-thirty-seconds`: the group's end is weir's).

- Not taken: the runner's stop stops the `Tasks` of its `Children` at once. Every child would end, a `flume launch` in flight among them. That breaks the running spec's "let each part end the pass in hand", and the claim's line that a launch in flight runs to its end.
- Not taken: two `Children` on two scopes of one `Tasks`. That runs two sweeps on one folder and keeps two semaphores, where weir keeps one semaphore for a tool.
- Not taken here: a halt on weir's `Call`. That is the halt's right home, as a change of weir's. `Halting` is the one place that holds the halt, so the runner drops it once weir's `Call` carries one.

### 3. The bound is 64

`children::CHILDREN = 64`. Each child of the runner's is held by one of its threads, and the runner's work bounds those threads: one keeping pass, one thread per part, one per want in flight under Flume's room, and one per open terminal. 64 is above what a host's runner holds at one time. A call past the bound waits for a place, and at the stop it starts nothing.

This departs from `workers-within-their-tools-limit` and `one-worker-limit-per-tool`: no setting of the host gives the bound. A lower bound only makes threads wait. The runner's configuration is crew's flake's to write, and no host has a reason to set the bound. flume and sluice depart in the same way for their git calls.

- Not taken: 512, flume's. That value is flume host's blocking pool, which the runner's threads do not use.
- Not taken: a configuration key. It would add a key and its spec for a value that no host changes.

### 4. The start's order: the lock, the sweep, then git's version

`Runner::start_with` reads the environment and the configuration, makes the data directory and takes its lock. It then owns the `Children` on the data directory, on the edge, with `edge.block_on(Children::own(&data, &tasks, CHILDREN))`, which sweeps. Then it runs the keeper's `ready`, git's version through the child call. The `running` delta gives what a refused git leaves.

- Not taken: `git --version` through `weir_bounded::output` before the lock. That leaves one process outside the child call.
- Not taken: a `Direct` on a temporary folder. Its records would be in a folder that no sweep reads.

### 5. The edge takes the IO driver, and the runner stops its tasks at its end

`run::main` builds the edge with `enable_all()`, one worker. tokio's child processes need the IO driver and its `SIGCHLD` handling. The sync callers call `Run::output` from the runner's own threads, which have no runtime context, as weir allows. The hosted implementation's key reads run on its own runtime's blocking pool, and call the runner's `Run` there, which weir allows too.

`Runner::end` stops the runner's `Tasks` with `edge.block_on(tasks.stop())`. `main` calls it once `keep` or `once` returns, after the parts, the terminals and crew's runs have ended. It ends each child that is left with its grace, and waits for each owner task. A runtime that is dropped with no stop drops each owner task, and weir's guard kills its group.

A test whose runner starts no process keeps its current-thread paused runtime. A test whose runner starts children builds its edge with the IO driver, or gives its runner the kit's `Scripted`.

### 6. The relay and the preview start through `Children::start`

**The relay.** Flume's relay starts with three pipes through `Children::start`, on the edge. Inside the edge's context, the three tokio pipes become `OwnedFd`s through `into_owned_fd`, which leaves them blocking. The terminal's threads read and write them as `File`s, as they read and write std's pipes today. The terminal holds the `Child` for its life, since dropping it kills the group. Closing the terminal drops the relay's input, then awaits `child.wait()` on the edge.

**The preview.** sluice's ask of a preview starts through `Children::start`, its output and its errors on two unnamed temporary files, and its input null. It awaits `tokio::time::timeout(patience, child.wait())` on the edge. Past the patience, it sends `SIGINT` to `child.pid()`, the leader alone, and awaits the child's end. The runner then reads both files with `weir_bounded::taken`. The drain threads go, so a process that leaves the group and keeps a pipe holds no call (each-process-a-tool-starts-goes-through-weir-residents-child-call).

- Not taken: the preview through `Run` with its patience as the call's limit. That sends `SIGTERM` to the whole group, and kills it after the grace. sluice's ask is sent `SIGINT` and awaited whole, as the previews spec gives.

### 7. A command with no runtime uses a `Direct` on the data directory

`boomdrive setup`, `boomdrive enroll` and `boomdrive forge-token` build their child call with `children::direct(&data)`. It makes the data directory where it does not stand, then calls `Direct::new(&data)`. They hand it as their `Run`: to setup's programs, crew's setup and the key store. A command builds it just before its first process starts, so a `forge-token` that mints from the App's key makes nothing in the data directory. Each record names the command's own process. The doc comments that say `enroll` and `forge-token` write nothing in the data directory are changed to name the records. No token is in a record (the forge-tokens spec).

The runner sets no `WEIR_RESIDENT_OWNER` on its children. Its children are other tools, each with its own state folder and owner. A `boomdrive forge-token` that the runner's git starts records under itself. The runner's next sweep ends what it leaves.

- Not taken: `WEIR_RESIDENT_OWNER` on the runner's git, so that `forge-token`'s records name the runner. The sweep still reaches those records only at the runner's next start, so this gains nothing. It also sends the variable to each process that git starts.

### 8. The dependency

`weir-resident` joins the workspace's weir crates at `e11092127c0bb0e299916b708240f92cf3fd63b6`, and the comment's "the five" becomes "the six". boomdrive, boomdrive-crew and boomdrive-hosted take it. boomdrive takes its feature `kit` in its dev-dependencies, and so does each crate whose tests use the kit. `tests/rules.rs` `the_crates_depend_as_decision_1_has_them` asserts `weir-resident` in each of the three.

weir-resident takes LiveStore's Rust client, whose least Rust is 1.99. The tree's Rust moves from 1.98.1 to 1.99.1, in `.prototools` and `rust-toolchain.toml`, as Flume's tree moved for the same client. The flake's package of the runner fetches each git crate by its hash in `nix/packages/git-crates.nix`, which takes weir-resident's, the hash of the other weir crates at `e1109212`, and LiveStore's crates' at `fc59ceea`, the hash that Flume's flake holds.

### 9. Tests

- Unit tests of each caller give the kit's `Scripted` and read its calls: the word, the arguments, the limit and the input.
- The seam tests of real children run in the kit, on its `children()`, with `Run::output` on the blocking pool: the group, the record, the limit, the halt, the bound, the preview and the relay.
- A test that calls a tool's `Cli` with no runtime gives a `Direct` on its scratch folder.
- A few binary tests cover the sweep, the runner's end, the launch in flight at the stop, the refused git and enroll.

## Risks / Trade-offs

- [A `SIGINT` to the preview's leader reaches a process that took its pid, if the owner task reaps the leader between the patience and the signal] → The window is between the timeout and the `kill`. The runner sends the signal only while its `Child` has given no exit. A signal of weir's `Child`, through the owner that holds the reap, closes it in weir.
- [A process that a child starts in a group of its own outlives a kill of the child's group, such as `security` under a `boomdrive forge-token` that a fetch at its limit kills] → Its record names its owner. The runner's next start sweeps it. weir's decision names this consequence.
- [64 open terminals hold every place, and other calls wait] → No call fails. The control plane closes terminals, and the constant can rise.
- [weir-resident brings LiveStore, process-wrap and their crates into the build] → Build time alone. The same pinned revision, and no runtime cost but the child call.
- [Each call writes and removes one record file] → weir's accepted cost, as flume took it.
- [A runner refused for its git leaves its data directory, its lock and an empty `children/`] → The `running` delta says so. A later start uses them.

## Migration Plan

A host takes the release with no step: `children/` appears in the data directory at the runner's first start. A rollback to an earlier runner ignores `children/`. A sweep of a later runner leaves each record that it cannot read, as weir's sweep does with another major.
