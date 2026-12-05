# Design

## Context

See proposal.md for why.

**How a view is kept.** `keep_view` in `crates/boomdrive/src/pass.rs` reads the view's facts, `view::facts` (what stands at the path, the commit `refs/boomdrive/view` records, and `origin/<default>`'s commit), and acts on `view::decide`'s answer: `Make`, `Move`, `Occupied` (named at every pass) or `Leave`. `Leave` covers three different views, none said: origin names no default; the view is already at `origin/<default>`; or it is a worktree that is not where the runner last put it, clean and detached, so the runner does not move it. Only the third is a view the runner leaves behind, and it is the one that stood for weeks on a host. A view is kept on the keeping thread alone: a pass keeps its repositories one at a time, and a landing's `keep_one` runs between two of them, through the pass's hook (record 0026; design Decisions 3 and 4 of the runner).

**What a person or an agent can read today.** Only the runner's lines on standard error. The runner serves no socket, the decision `a-host-has-no-runner` having superseded `the-runner-serves-a-socket`, and the hello and the report the runner gives its control plane say nothing of views. The runner already keeps files of its own in its data directory, outside `repositories/`: its report, `<data>/control/report.json`, written whole through a temporary file and a rename.

**What binds this design.** It relies on these accepted claims:

- `reads-go-through-the-resident`, whose details name a `boomdrive status` that reads git or the forge itself to answer as breaking it. So `boomdrive status` answers from the state the runner keeps, never from git (Decision 4).
- `a-tool-says-one-line-when-the-cloud-goes-and-one-when-it-returns`, the family's shape for a state that lasts: one line when it starts, none while it stays. A left view is said the same way (Decision 3).
- `the-hosts-clones-hold-only-what-is-made-again`: the status lives in the data directory, outside every clone, and the next pass makes it again.
- `no-connection-comes-in-to-a-host`: `boomdrive status` opens no socket, and the runner serves none.
- `nothing-detached`: `boomdrive status` starts no process.
- `agents-read-work-through-the-tools`: `boomdrive status --json` is how an agent reads which views are old.
- `a-release-that-changes-a-kept-field-names-the-hosts-move-in-its-notes`: no kept field changes. The status file is new, no release before reads it, and no host moves anything by hand.
- `names-use-the-domains-terms`: a view is the views spec's word for a repository's worktree under the repository root, as the runner's lines already use it. Flume's term `view`, a terminal's window, is Flume's own and appears in none of these words.
- `no-private-text-or-real-host-name-in-the-repository`: every example names `agentplot/flume`, `agentplot/sluice` and `/h/Code`.
- `logic-is-tested-as-units-and-few-tests-run-the-binary`, `a-rule-over-every-input-is-one-property-test`, `wrong-input-is-one-table-of-cases-for-each-input`, `an-example-a-test-checks-is-a-file-of-its-own`, `each-tracked-file-has-a-formatter`, `each-tools-tests-run-under-cargo-nextest` and `a-leaked-child-fails-its-test`: how it is tested (Decision 6).

It builds on the runner as hosts run it today. The decision `a-host-has-no-runner` retires `boomdrive run`, but no claim yet gives a host's views to another tool, and the plan this change comes from asks the runner to name them. Where a later change gives view keeping to flume host, the rule this design proposes goes with it, as `flume-host-keeps-one-vs-code-workspace-for-each-drive-where-asked` took the workspaces.

It proposes one decision to Boom, `the-runner-names-each-view-it-leaves-and-boomdrive-status-lists-them`: the runner leaves a view that a person moved, never moves or touches it, and names it in one line once while it stays at one commit, with how far behind origin's default branch it is; and the runner's status, which `boomdrive status` prints, lists each view it leaves. It departs from no accepted claim.

## Goals / Non-Goals

**Goals:**

- A view that the runner leaves away from `origin/<default>` shows at once, in the runner's lines and in `boomdrive status`, with how far behind it is.
- A view a person works in is still never moved or touched.

**Non-Goals:**

- Taking a view back as the runner's. A view that stands detached and clean at `origin/<default>` with no commit recorded is still not the runner's: it is named left once origin moves past it, and the person moves it back where the runner put it, or records it, by hand.
- How long a view has been left. The status holds the commit and the count, not a time.
- Telling a control plane. The hello, the report, crew's records and the runner's protocol carry nothing new: they are the runner's protocol, which `a-host-has-no-runner` retires, and the hosted schema would need a version the cloud speaks first (`each-tool-offers-only-schema-versions-the-cloud-speaks`).
- A view of a dropped repository, or an old view the repository root moved away from. Each is already named at every pass while it holds work, and neither is a kept repository's view.
- How far ahead of origin a view is. Commits ahead are the person's own.

## Decisions

### 1. A left view is a worktree the runner does not move, away from origin's tip

`view::left(facts) -> Option<String>` in `crates/boomdrive/src/view.rs`, beside `decide`, gives the view's HEAD where the view is left, and none otherwise. A view is left exactly where `decide` gives `Leave` for a worktree of the clone, origin names a default, and the worktree's HEAD is not that default's commit. So it is on a branch, at a commit other than the one recorded, at a commit with none recorded, or holding a tracked change, and it is not at origin's tip. It is a pure function of the facts `keep_view` already reads, and reads nothing more.

Not taken:

- **Every view `decide` leaves.** A view on a branch at origin's tip is not old, and naming it would say a line for every branch a person cuts in a view.
- **Only a view moved away from the recorded commit.** A view held at the recorded commit by an uncommitted change is just as old, and a view with no commit recorded is the one that stood for weeks.

### 2. How far behind is a count of origin's commits the view lacks

The count is `git rev-list --count <HEAD>..refs/remotes/origin/<default>`, read in the bare clone after its fetch, as `view::behind(git, bare, head, default)`. A worktree shares the clone's objects, so the view's HEAD is there even where it is a commit of the person's own branch. A view ahead of origin's tip, its HEAD reaching every commit of origin's, counts 0. A count git cannot give is said as `view not read: <git's words>`, the pass fails, and the repository's entry in the status stays as it was, as for a fetch that fails.

The line is `<owner>/<name>: view left at <path>, at <commit>, <n> commits behind origin/<default>`, the commit in its first seven characters as `short` gives it, and the count through `counted`, which writes `1 commit`. One function of `crates/boomdrive/src/status.rs`, `status::line(&Left)`, gives these words, and the pass and `boomdrive status` both call it, so the two can never say a view differently.

### 3. A left view is said once, from the runner's status

`keep_view` takes the repository's entry in the runner's status as it stood before the pass kept it. It says the line only where that entry is missing or names another commit, so a view is said once while it stays at one commit, however far origin moves, and again where the person moves it to another commit. A view the runner moves, makes, or finds at origin's tip is no longer left, and its entry goes, so it is said again once it is left again. The move keeps its own line, `view moved to origin/<default> at <commit>`, and nothing more is said of the view leaving.

Not taken:

- **Memory of the runner's process.** Each start of the runner, and each `boomdrive run --once`, would say every left view again.
- **A key in the clone's git configuration**, as `boomdrive.view` records the view's path. It is a second store of the same fact, and `boomdrive status` would read git to list the views, which `reads-go-through-the-resident` names as breaking it.

### 4. The runner's status is a file the runner keeps, and `boomdrive status` prints it

The runner keeps `<data>/status.json`, `{"left":[{"address","view","at","behind","default"}]}`, in `crates/boomdrive/src/status.rs`. Each time the keeping thread keeps a repository, in a pass or in `keep_one`, it reads the file, sets that repository's entry to its left view or removes it, orders the entries by the configuration's order of kept repositories, and writes the file where it differs, whole, to a temporary file beside it that it renames over it, as `report.json` and a drive's workspace are written. A repository whose fetch fails is not kept, so its entry stays. At the end of a pass that was not stopped, and whose configuration's local layer was taken, every entry for a repository the configuration no longer keeps goes, in the same write, as the pass lets go of dropped repositories and takes departed drives' workspaces only then. Only the keeping thread writes the file, so it takes no lock of its own.

A status the runner cannot read, whether it cannot open it or cannot parse it as its own, is said once in that pass as `boomdrive: status not read at <file>: <why>`, taken as naming no view, and written again whole. A status the runner cannot write is said as `boomdrive: status not written at <file>: <why>`, and the pass fails.

`boomdrive status [--json]`, `status::main` from `crates/boomdrive/src/main.rs`, finds the data directory as `boomdrive run` does, `config::data_dir` over `Env::read`, reads the file, and prints each entry's line, or, with `--json`, the object on one line as `serde_json` writes the status's type, member for member. It reads no configuration, so it names no `--config`: the status already holds each view's path, in the configuration's order as the runner last read it. It takes no lock, since a rename replaces the file whole, and writes nothing. It exits 0 where it printed the status, 1 where the file is missing, cannot be read or is not the runner's object, naming the file and why on standard error, and 2 where `HOME` is unset or for a usage error, as `boomdrive run` refuses. `status::answer(data, json) -> Answer`, the exit code with standard output's and standard error's words, does all of it but the printing, so the table of cases runs it in the test's process.

Not taken:

- **Reading git live, in `boomdrive status`.** Each count would be as the clone stands now. `reads-go-through-the-resident` names it as breaking the rule, and it would decide which views are left a second time, outside the pass.
- **The hello or the report**, so the control plane shows the views. See the Non-Goals.
- **A socket on the runner.** `a-host-has-no-runner` superseded `the-runner-serves-a-socket`.

### 5. The README says it

`README.md`'s "Running on a host" says that a view the runner leaves is named once while it stays at one commit, with how far behind it is, and gives `boomdrive status` and `boomdrive status --json`.

### 6. Each scenario is one test, most of them in the test's process

- `view::left` is a rule over every input, so it is one property test in `view.rs`'s units, `a_view_is_left_where_it_is_not_moved_and_not_at_origin`, by `proptest`, already a dev-dependency of the crate. It generates `ViewFacts` and checks that `left` gives the worktree's HEAD exactly where `decide` gives `Leave` for a worktree, origin names a default, and the HEAD is not its commit.
- The views spec's scenarios are tests of `crates/boomdrive/tests/views.rs`, each a pass in the test's process over real git, the seam tier: `the_user_moved_it`, `back_where_the_runner_put_it`, `an_uncommitted_change` and `on_a_branch` say the left line where they said nothing, and `on_a_branch_of_the_users`, `never_recorded_as_the_runners`, `a_view_at_origins_tip_is_not_left`, `moved_by_the_user`, `ahead_of_origin`, `origin_moves_on_past_a_left_view`, `moved_again_by_the_user`, `moved_again_by_the_runner` and `put_at_origins_tip_by_the_user` are new. Each reads its expected line from one helper, `left(path, commit, count)`, so the words are written once.
- The status spec's scenarios of the runner's file are tests of a new `crates/boomdrive/tests/status.rs`, passes in the test's process: `one_view_left_of_two`, `how_far_behind_it_is_now`, `no_view_left`, `a_view_moved_again`, `a_repository_dropped`, `a_fetch_that_fails`, `a_quiet_pass_leaves_the_status`, `a_status_the_runner_cannot_read` and `a_status_that_cannot_be_written`.
- What `boomdrive status` answers from a status is one table of cases, `crates/boomdrive/tests/status-cases/`, read by one test of `status.rs`'s units, `status_cases`. Each case is a folder: `args`, empty or `--json`; `status.json`, the file, missing in the case that has none; and `answer`, the exit code on its first line as `exit <n>`, then `--- stdout` and standard output's words, then `--- stderr` and standard error's words, `<data>` standing for the data directory. The cases are `no-status`, `not-json`, `not-the-runners-form`, `no-view-left`, `one-view-left` and `one-view-left-as-json`. `treefmt.nix` excludes the folder, with its reason, since the test compares each answer byte for byte.
- `while_the_runner_runs` and `no_home`, in `tests/status.rs`, run the binary: the first starts `boomdrive run` over the scratch, waits for its first pass's left line, runs `boomdrive status`, and stops the runner, ending it before the test ends. The usage refusals are two cases more in `running.rs`'s table of the command line, `no_command`.

## Risks / Trade-offs

- [A status from a runner that has stopped] → `boomdrive status` prints the runner's last pass's status, as old as that pass. The runner's lines name its start and stop, and a stopped runner is the service manager's to start again.
- [The count goes stale between passes] → It is the count as of the runner's last fetch, which is what `origin/<default>` is on the host. A pass every `fetch_interval` keeps it.
- [A person who commits on a branch in a view] → Each pass that finds a new commit there says one line. It is one line a pass at most, and only while they work there.
- [Reading and writing the file for each repository kept] → It is a few hundred bytes for each left view, and the write happens only where it differs.
