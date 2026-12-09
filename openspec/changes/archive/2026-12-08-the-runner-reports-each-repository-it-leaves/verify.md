# Verify: the-runner-reports-each-repository-it-leaves

Verified on `change/the-runner-reports-each-repository-it-leaves` at
`c87b0715`, cut from `bolt/the-runner-names-each-repository-it-leaves`.

## Whole checks: pass

`sluice exec main -- moon run :#check-static :#check-fast`, run once,
exited 0: 41 tasks, 9 replayed from the cache.

| project | tasks | outcome |
|---|---|---|
| `boomdrive` | format, lint, typecheck, test | pass; 952 tests passed, 0 skipped |
| `boomdrive-control` | format, lint, typecheck, test | pass; 48 tests passed |
| `boomdrive-crew` | format, lint, typecheck, test | pass; 203 tests passed |
| `boomdrive-hosted` | format, lint, typecheck, test | pass; 234 tests passed |
| `nix` | format, lint, typecheck, test, mac-sh | pass; every case holds |
| `models` | typecheck | pass |
| `root` | format, toolchain, specs, changes, commits, releases, versions, install, workflow | pass; specs 32 passed, 0 failed |
| `site` | install, check, build, test, workflow | pass |
| `site-address` | install, format, lint, typecheck, test | pass |

moon warned that it could not write some task outputs into
`.moon/cache/outputs` (the read-only cache an agent's login sets). The
warning does not change any task's outcome.

## OpenSpec: pass

- `openspec instructions apply --change the-runner-reports-each-repository-it-leaves --json`:
  `state` is `all_done`, and all 14 tasks are done.
- `openspec validate the-runner-reports-each-repository-it-leaves --strict`:
  `Change 'the-runner-reports-each-repository-it-leaves' is valid`.

## Requirements and scenarios: met

### clones

- **A folder whose clone records another repository is named as that
  repository's clone.** `clone::clone_of` reads `boomdrive.address`
  with the same single `git config --local -z --get-regexp ^boomdrive\.`
  call that `records` makes, and returns it only where it is not the
  container's own address, ignoring case. `keep` in `pass.rs` calls it
  only for a directory, and says `status::folder_left_line`. It follows
  no move.
  - *A clone of a repository that moved*: `tests/clones.rs`
    `a_clone_of_a_repository_that_moved` checks the line, that no clone
    and no view is made, that no ref is fetched into the folder, and
    that `boomdrive.address` is still `elsewhere/app`.
  - *A folder that records no address*: `a_folder_already_there` and
    `a_clone_recording_its_address_under_another_name` (a bare
    `flume.git` with no `boomdrive.address`) check the unchanged line.

### status

- **The runner's status names each folder it leaves.** `Status` has
  `folders_left`, each entry a `FolderLeft` with `address`, `folder` and
  an optional `clone_of`. Both the list and `clone_of` are left out of
  the file where empty and read as none where absent. `Cloned` has new
  `FolderLeft` and `NotFetched` variants:
  - `with_folder_left` sets the entry for a folder left.
  - It removes the entry for a clone found, made or not made.
  - `with_not_cloned` drops the `not_cloned` entry for a folder left.
  - `forget_dropped` removes the entry of a repository the
    configuration no longer keeps.
  - `set_entry` keeps the entries in the configuration's order.
  - *A folder left*, *A clone of a repository that moved, left*, *The
    folder taken away* and *A folder no longer kept*: `tests/status.rs`
    `a_folder_left`, `a_clone_of_a_repository_that_moved_left`,
    `the_folder_taken_away` and `a_folder_no_longer_kept` each check
    the exact `status.json` the scenario states.
  - *A folder left, as JSON*: status case `one-folder-left-as-json`.
- **`boomdrive status` prints the runner's status** (modified). `answer`
  prints each view's line, then each line for a repository not cloned,
  then each line for a folder left. The text of `not_cloned_line` is
  unchanged.
  - *A folder left, printed*: status case `one-folder-left` prints the
    exact line.
  - The earlier scenarios' cases still pass.
  - Units `a_folder_lefts_words_name_its_clone` and
    `a_folder_lefts_words_name_no_clone` check both forms of the words.

### control-plane-interface

- **A hello names each drive's unkept repositories.** `Hello.unkept` is
  a `BTreeMap<String, Vec<UnkeptRepository>>` with `#[serde(default)]`,
  and it is always written. `INTERFACE_VERSION` stays 1.
  - *A hello naming an unkept repository*: `tests/json.rs` `a_hello`
    round-trips.
  - *A hello from before its unkept repositories*:
    `a_report_from_before_reads` checks that it reads with none.
  - Every hosted `Hello` literal names `unkept`. There is no diff under
    `crates/boomdrive-hosted/protocol` or `src/protocol`.

### work-into-flume

- **Every pull's hello names each drive's unkept repositories.**
  `Configured::unkept` goes through each drive's `kept()` addresses
  whose clone is not found. For each one it takes the status's
  `folders_left` entry, else its `not_cloned` entry, compared as GitHub
  compares addresses, with `status::words`. `run.rs` reads the status
  once for each control pass through `read_status`. `Carrier::carry`
  sets `hello.unkept`.
  - *Each drive's unkept repositories*: unit
    `unkept_names_each_drives_repositories` and binary test
    `offers.rs` `each_drives_unkept_repositories_reach_the_hello`.
- **A repository whose clone is made is never named unkept.**
  - *A clone made since the status was written*: unit
    `unkept_names_no_clone_made_since_the_status`.
  - *A status that cannot be read*: unit
    `unkept_from_a_status_that_cannot_be_read`. The status is read
    with `.ok().flatten().unwrap_or_default()`, which says no line.

### crew-control-plane

- **`unkept.rec` names each repository of the partition's drive that the
  runner does not keep, and why.** `write::UNKEPT` matches design
  Decision 4's descriptor byte for byte. `unkept_text` gives one
  `Unkept` for each repository of the label's drive, in the hello's
  order, else the descriptor alone. `Texts::unkept` is written at every
  write, after `drive.rec`. `read::FILES` names `unkept.rec`. `Crew`
  keeps the latest hello's `unkept` for a report's write. `claim_texts`
  takes it from the hello the pull was handed.
  - *An unkept repository*: `tests/write.rs` `an_unkept_repository`
    checks the text and that it holds no `example/kit`. It also runs
    `recfix --check`.
  - *A claim names the unkept repositories*: `tests/claims.rs`
    `a_claim_names_the_unkept_repositories`.
  - *The runner's branch names a folder it leaves*: `tests/control.rs`
    `the_runners_branch_names_each_repository_it_leaves`, end to end
    through `boomdrive run --once`.
- **A write's commit names each unkept repository it adds, changes or
  removes.** In `write::what`, `unkept` comes after `drive` and before
  `previews`.
  - *A repository kept again*: `an_unkept_repository_kept_again` checks
    the subject `unkept example/app` and a file that holds only the
    descriptor. Unit `a_repository_kept_again_is_named_unkept` checks
    that this change touches no place.

### README

"Running on a host" names the two causes of a left folder,
`folders_left` and the line `boomdrive status` prints for it. "Carrying
the control plane's work" names the hello's unkept repositories and
`unkept.rec`, with its descriptor, an example and its commit's names.

## Findings

None. The work meets every requirement and scenario of the change's
specs.
