# Verify: a-crew-parts-woken-pass-reads-its-copy-of-crews-state

The change goes back to its apply stage. The checks pass, every task is ticked and the change validates, but one requirement does not hold after a failed push, and `README.md` still names the listing this change removes. Nothing is archived.

Verified at `7ba9bb2`, on `bolt/the-crew-part-fetches-crews-state-once-a-minute` at `8ef3740`.

## Found

### 1. A woken pass after a failed push starts git to read the runner's own branch

`A crew part's pass that a change wakes reads its copy` says such a pass SHALL read crew's state "with no call to the state repository and no process started to read it". A write that fails drops the files held (`crates/boomdrive-crew/src/write.rs`, `held.take()`), and the next pull, a woken one too, reads the branch again from the copy (`crates/boomdrive-crew/src/lib.rs`, `if standing.is_none()` in `pull_partition`).

A probe, removed after its run, made the timer's pass, moved the state repository away, made a woken pass whose push failed, then pulled at a second woken pass. That pull started three processes: `git rev-parse`, `git ls-tree` and `git cat-file`. It called no remote. While pushes keep failing, each woken pass starts them again.

Design D4 chooses this: "A failed write drops them, and the next use reads them from the copy". So the design and the delta disagree, and the archive would write a requirement the code does not meet. Either the requirement names the exception, the runner's own branch read again from the copy after a write that failed, or the code no longer needs it. Whichever is chosen wants a test that counts it: `a_report_after_a_failed_write` counts no process and makes no woken pull.

### 2. README.md still names crew's listing

`README.md`, lines 325 and 326, on the runner's stop: "it ends each call to a remote it has in flight, a fetch, crew's listing, or weir-branch's read or write of a state repository". The part runs no listing now, and weir-branch's read calls no remote. The calls are a clone's fetch, and weir-branch's fetch and push.

## The checks

`sluice exec bolt/the-crew-part-fetches-crews-state-once-a-minute` ran once and exited 0: 35 tasks passed, recorded for `7ba9bb2`. It ran the static layer: formats, lints, type checks, licenses, commits, and `boomdrive:count` with 25 tests passed. It ran no `check-fast` test task and no `check-openspec`, so the merge gate has those still to run.

Since most scenarios rest on tests that run did not hold, the test files that prove them ran by `test-files`, and all passed:

- `boomdrive-crew`: `calls`, `claims`, `read` and `write`, 98 tests; then `drops`, `roles`, `letgo` and `priorities`, 52 tests.
- `boomdrive`: `wakes`, `pass`, `offers` and `leases`, 63 tests.
- `boomdrive-control`: `fake`, 18 tests.

## OpenSpec

- `openspec instructions apply --json`: 18 of 18 tasks complete, none remaining.
- `openspec validate --strict`: the change is valid.
- `openspec archive`: not run.

## The deltas

| Requirement | Outcome | Proven by |
|---|---|---|
| One fetch at each pass the timer makes | met | `the_timers_pass_makes_one_fetch`, `a_runners_branch_deleted_is_read_no_more`, `a_minute_of_wakes_makes_one_fetch` |
| A woken pass reads its copy | **not met after a failed push**; both scenarios pass | `a_woken_pass_that_changes_nothing_starts_no_process`, `a_request_written_since_the_last_fetch` |
| A woken pass pushes only its changed report | met | `a_woken_pass_that_changes_a_status_starts_ten`, `room_comes_back_between_two_of_the_timers_passes`, `a_branch_moved_on_the_state_repository` |
| Unread until the timer's next pass | met | `changes_heard_while_the_state_repository_cannot_be_reached` |
| A claim is checked by the timer's next pass, and the claim requirements modified | met | `claims.rs`, with `a_claimed_launch_dropped` in `drops.rs` |
| A fetch or push ends at its limit and at the stop | met | the `never_answers`, `halted` and `after_the_runners_stop` tests of `read.rs` |
| The listing's requirements removed | met in the code; finding 2 in the README | no `git ls-remote` of crew's is left in `crates/` |
| `running`: a woken pass leaves the timer | met | `changes_all_through_two_minutes_leave_the_timer`, `the_timer_waits_out_the_floor_of_a_woken_pass`, `a_part_with_no_floor_keeps_its_timer` |
| `control-plane-interface`: a pull is told its cause | met | `each_pull_is_told_what_made_its_pass_due`, `a_change_heard_as_the_timer_comes_due_is_the_timers_pass`, `one_pass_is_told_of_no_change`, `a_fake_answers_a_woken_pull_as_any` |
| `child-processes`: the runner's own calls to a remote | met | read in the code: a clone's fetch alone |
