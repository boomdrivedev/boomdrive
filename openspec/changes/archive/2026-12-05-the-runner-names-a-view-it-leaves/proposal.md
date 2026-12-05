# Proposal

## Why

The runner moves a view only while it stands where the runner last put it, and it leaves every other view without a word, so that it never moves a view a person works in. A view that the runner never recorded as its own, or that a person moved and forgot, then stands behind GitHub's default branch for weeks with nothing to show it: one host's view of the cloud stood behind `main` from 11-17, and five others were never kept, until someone fetched by hand. The runner still leaves such a view where it is, but it must say so, so a stall shows at once.

## What Changes

- **The runner names each view it leaves.** Where a pass leaves a view that is not at `origin/<default>` because a person moved it, put it on a branch, never had it recorded, or holds an uncommitted change in it, the pass says one line, `<owner>/<name>: view left at <path>, at <commit>, <n> commits behind origin/<default>`. It says it once while the view stands at that commit, however far origin moves, and again only where the view comes to stand at another commit.
- **A view the runner moves again is said as a move.** Where a view the runner left comes back where the runner last put it, the pass moves it and says the move's one line, as for any move, and the view is no longer left.
- **The runner keeps its status of the views it leaves,** `<data>/status.json` in its data directory: each kept repository's view it leaves, in the configuration's order, with the commit it stands at and how far behind origin it is as of the runner's last pass. A pass reads it to say each line once across passes and restarts, and writes it only where it differs. The view itself is never touched.
- **`boomdrive status` prints the runner's status.** A new command gives each view the runner leaves, in the pass's words, or as one JSON object with `--json`. It answers from the runner's status alone, reading neither git nor the forge, takes no lock and runs while the runner runs.

## Capabilities

### New Capabilities

- `status`: the runner's status, which it keeps in its data directory, and `boomdrive status`, which prints it to a person or an agent: each view the runner leaves, and how far behind each is.

### Modified Capabilities

- `views`: a view the runner leaves away from `origin/<default>` is named in one line, once while it stays at one commit.

## Impact

- `crates/boomdrive/src/view.rs`: which views are left, and how far behind origin each is.
- `crates/boomdrive/src/pass.rs`: the pass names each view it leaves once, and keeps the runner's status of each repository it keeps.
- `crates/boomdrive/src/status.rs`, `crates/boomdrive/src/lib.rs`, `crates/boomdrive/src/main.rs`: the runner's status file, and the new command `boomdrive status` that prints it.
- `crates/boomdrive/tests/views.rs`, `crates/boomdrive/tests/status.rs`, `crates/boomdrive/tests/running.rs`, `crates/boomdrive/tests/status-cases/`: the scenarios, and the table of cases of the status `boomdrive status` reads.
- `treefmt.nix`: the table of cases excluded from formatting, with its reason.
- `README.md`: the pass's view keeping, and the new command.
- Hosts: no move by hand. No release before reads `<data>/status.json`, and the first pass of this release names each view it leaves and writes the file.
- crew, the hosted control plane and Flume: no change. The hello, the report and the runner's protocol carry nothing new.
- Boom: the change relies on the claims design.md names, and proposes one decision, `the-runner-names-each-view-it-leaves-and-boomdrive-status-lists-them`.

## Touches

```
crates/boomdrive/src/view.rs
crates/boomdrive/src/pass.rs
crates/boomdrive/src/status.rs
crates/boomdrive/src/lib.rs
crates/boomdrive/src/main.rs
crates/boomdrive/tests/views.rs
crates/boomdrive/tests/status.rs
crates/boomdrive/tests/running.rs
crates/boomdrive/tests/status-cases/
treefmt.nix
README.md
openspec/specs/views/spec.md
openspec/specs/status/spec.md
```
