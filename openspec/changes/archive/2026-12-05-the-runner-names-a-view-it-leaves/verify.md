# Verify: the-runner-names-a-view-it-leaves

The work on `change/the-runner-names-a-view-it-leaves` at `9838d07b`, cut
from `bolt/the-runner-names-each-checkout-it-leaves`, holds: the whole
checks pass, OpenSpec finds every task done and the change valid, and
every requirement and scenario of its two specs is met by a test that
passed.

## The whole checks

`devenv shell -- sluice exec main -- moon run :#check-static :#check-fast`,
run once on the branch as it stood: exit 0, 41 tasks completed (18 from
the cache), in 3m 23s.

- `boomdrive`: format, lint (clippy -D warnings), type check, tests: 832
  run, 832 passed.
- `boomdrive-control`: format, lint, type check, tests: 48 passed.
- `boomdrive-crew`: format, lint, type check, tests: 190 passed.
- `boomdrive-hosted`: format, lint, type check, tests: 234 passed.
- `nix`: format, lint, type check, Mac scripts (`mac-sh`), tests: every
  case holds.
- `root`: format, toolchain, specs (30 passed, 0 failed), changes,
  commits, releases, install, versions, workflow: each passed.
- `site`: check, build, tests, workflow: each passed.
- `site-address`: format, lint, type check, tests: each passed.
- `models`: type check: passed.

moon warned 19 times that it could not package a task's outputs into
`.moon/cache/outputs` from sluice's sandbox. That is the cache's archive
alone: no task failed for it, and it changes no check's outcome.

## OpenSpec

- `openspec instructions apply --change the-runner-names-a-view-it-leaves --json`:
  state `all_done`, 11 of 11 tasks done.
- `openspec validate the-runner-names-a-view-it-leaves --strict`:
  `Change 'the-runner-names-a-view-it-leaves' is valid`.

## The views spec

| Requirement | Scenario | Met by |
|---|---|---|
| A view follows origin while it stands where the runner last put it (MODIFIED) | The user moved it | `tests/views.rs` `the_user_moved_it`: the view stays, its one line names it left |
| | Back where the runner put it | `back_where_the_runner_put_it` |
| | An uncommitted change | `an_uncommitted_change` |
| | On a branch | `on_a_branch` |
| | Origin moves on, An untracked file | unchanged, their tests as before, passed |
| The runner names each view it leaves away from origin | On a branch of the user's | `on_a_branch_of_the_users` |
| | Never recorded as the runner's | `never_recorded_as_the_runners` |
| | Left with an uncommitted change | `left_with_an_uncommitted_change` |
| | A view at origin's tip is not left | `a_view_at_origins_tip_is_not_left` |
| | (the rule over every input) | `src/view.rs` property test `a_view_is_left_where_it_is_not_moved_and_not_at_origin` |
| A left view's line names its commit and how far behind origin it is | Moved by the user | `moved_by_the_user` |
| | Ahead of origin | `ahead_of_origin` (0 commits) |
| | (the words for 0, 1 and 2) | `src/status.rs` `a_line_names_its_commit_and_count` |
| A view left is named once while it stays at one commit | Origin moves on past a left view | `origin_moves_on_past_a_left_view` |
| | Moved again by the user | `moved_again_by_the_user` |
| A view no longer left is forgotten as left | Moved again by the runner | `moved_again_by_the_runner`: only the move's line, then left again at `c0` |
| | Put at origin's tip by the user | `put_at_origins_tip_by_the_user` |

`view::left` gives a HEAD only where `decide` gives `Leave` for a worktree,
origin names a default, and the HEAD is not its commit; `keep_view` says
`status::line` only where the entry before names another commit, and
gives no entry back for a view made, moved or not left.

## The status spec

| Requirement | Scenario | Met by |
|---|---|---|
| The runner keeps its status of the views it leaves | One view left of two | `tests/status.rs` `one_view_left_of_two` |
| | How far behind it is now | `how_far_behind_it_is_now` |
| | No view left | `no_view_left` |
| The runner's status follows each repository it keeps | A view moved again | `a_view_moved_again` |
| | A repository dropped | `a_repository_dropped`, clean and with an uncommitted change |
| | A fetch that fails | `a_fetch_that_fails` |
| The runner writes its status whole, only where it differs | A quiet pass leaves the status | `a_quiet_pass_leaves_the_status`, and `src/status.rs` `a_status_is_written_only_where_it_differs` |
| | A status the runner cannot read | `a_status_the_runner_cannot_read` |
| | A status that cannot be written | `a_status_that_cannot_be_written`: the pass fails, the file as it was |
| boomdrive status prints the runner's status | One view left, printed | `status-cases/one-view-left` |
| | No view left, printed | `status-cases/no-view-left` |
| boomdrive status answers as JSON with --json | One view left, as JSON | `status-cases/one-view-left-as-json` |
| boomdrive status reads alone | While the runner runs | `while_the_runner_runs`: exit 0, flume's line, the data directory as it was |
| boomdrive status answers only from a status the runner wrote | No status yet | `status-cases/no-status` |
| | Not the runner's status | `status-cases/not-the-runners-form`, and `not-json` |
| boomdrive status refuses to answer blind | No home | `no_home` |
| | A word it does not take | `tests/running.rs` `no_command`, `status --every` and `status agentplot/flume` |

The table of cases is read by `src/status.rs` `status_cases`, byte for
byte, and `treefmt.nix` excludes it with its reason. `status::line` is
the one source of the left line for the pass and for `boomdrive status`.
The README's "Running on a host" gives the line, `<data>/status.json`,
`boomdrive status`, `--json` and its exits.

## Outcome

The checks pass and the work holds: the change is archived with
`openspec archive the-runner-names-a-view-it-leaves --yes`.
