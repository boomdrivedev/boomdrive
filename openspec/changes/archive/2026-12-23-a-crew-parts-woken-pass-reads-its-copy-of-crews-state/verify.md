# Verify

The checks pass, every task is done, and the work meets every requirement and scenario of the change's specs. The change is ready to archive.

Verified at `0cb840a`, on `bolt/the-crew-part-fetches-crews-state-once-a-minute` at `8ef3740`.

## The checks

`sluice exec bolt/the-crew-part-fetches-crews-state-once-a-minute` ran once and exited 0: 35 tasks passed, 24 of them replayed, recorded for `0cb840a`. It ran the static layer: formats, lints, type checks, licenses, commits, and `boomdrive:count` with 25 tests passed. It ran no `check-fast` test task and no `check-openspec`, which the merge gate runs.

Most scenarios rest on tests that run does not hold, so the test files that prove them ran by `test-files`, and all passed:

- `boomdrive-crew`, at `0cb840a`: `calls`, `claims`, `read` and `write`, 100 tests; `drops`, `roles`, `letgo` and `priorities`, 52 tests.
- `boomdrive`, at `0cb840a`: `wakes` and `pass`, 2 tests.
- `boomdrive`'s `offers` and `leases`, and `boomdrive-control`'s `fake`, passed at `7ba9bb2` and were not run again: the one commit of code since changes only `crates/boomdrive-crew` and `README.md`.

## OpenSpec

- `openspec instructions apply --json`: every task is complete, 7.1 and 7.2 among them.
- `openspec validate --strict`: the change is valid.

## The deltas

| Requirement | Outcome | Proven by |
|---|---|---|
| One fetch at each pass the timer makes | met | `the_timers_pass_makes_one_fetch`, `a_runners_branch_deleted_is_read_no_more`, `a_minute_of_wakes_makes_one_fetch` |
| A woken pass reads its copy | met | `a_woken_pass_that_changes_nothing_starts_no_process`, `a_request_written_since_the_last_fetch`, `a_woken_pull_after_a_failed_push_starts_no_process` |
| A woken pass pushes only its changed report | met | `a_woken_pass_that_changes_a_status_starts_ten`, `room_comes_back_between_two_of_the_timers_passes`, `a_branch_moved_on_the_state_repository` |
| Unread until the timer's next pass after a failed fetch | met | `changes_heard_while_the_state_repository_cannot_be_reached` |
| This host's own branch unreadable is held unread | met | `a_woken_pull_whose_own_branch_cant_be_read_starts_no_process` |
| A claim is checked by the timer's next pass, and the claim requirements modified | met | `claims.rs`, with `a_claimed_launch_dropped` in `drops.rs` |
| A fetch or push ends at its limit and at the stop | met | the `never_answers`, `halted` and `after_the_runners_stop` tests of `read.rs` |
| The listing's requirements removed | met | read in the code: no `git ls-remote` of crew's is left in `crates/`, and `README.md` names none |
| `running`: a woken pass leaves the timer | met | `changes_all_through_two_minutes_leave_the_timer`, `the_timer_waits_out_the_floor_of_a_woken_pass`, `a_part_with_no_floor_keeps_its_timer` |
| `control-plane-interface`: a pull is told its cause | met | `each_pull_is_told_what_made_its_pass_due`, `a_change_heard_as_the_timer_comes_due_is_the_timers_pass`, `one_pass_is_told_of_no_change`, `a_fake_answers_a_woken_pull_as_any` |
| `child-processes`: the runner's own calls to a remote | met | read in the code: a clone's fetch alone |

## Comments left behind

Three comments no longer say what the code does. No requirement or task names them, and they change no behaviour, so they hold back no archive:

- `crates/boomdrive-crew/Cargo.toml`, over `weir-bounded` and over `weir-resident`: both still name a state repository's listing, which the crate no longer runs.
- `crates/boomdrive-crew/tests/write.rs`, over `a_report_after_a_failed_write`: "A write that failed leaves nothing held". It leaves held the tip it was last formed on.
