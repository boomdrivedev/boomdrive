# Verify: the-runners-pass-reads-flumes-status-once

The work on `change/the-runners-pass-reads-flumes-status-once` holds at 9d8b635, and the change is archived. The checks that sluice names for the head against `bolt/the-runner-reads-flumes-status-in-one-ask` pass. Every task is ticked, and the change passes `openspec validate --strict`. Each requirement and scenario of its delta spec is met by the code, and a test asserts each scenario. A trial archive merges the delta, and every spec then passes `openspec validate --specs --strict`.

## Checks

`sluice exec bolt/the-runner-reads-flumes-status-in-one-ask` ran once, with no command, on the branch at 9d8b635. It ran the checks that the worktree's changes affect since 8ef3740, and passed 5 tasks. It recorded the results under 9d8b635.

| Task | Outcome |
|---|---|
| `boomdrive:format` | passed |
| `boomdrive:lint` | passed (clippy `-D warnings`) |
| `boomdrive:typecheck` | passed |
| `root:format` | passed, 792 files, 0 changed |
| `nix:typecheck` | passed, every case holds |

These are the `check-static` tasks that the bolt requires. No test ran in this stage, because the stage runs no wider suite. The apply stage ticked each task after the check that the task names had passed.

## OpenSpec

All OpenSpec commands ran through `devenv shell --` with the pinned openspec 1.14.3.

- `openspec instructions apply --change the-runners-pass-reads-flumes-status-once --json` gives `progress` 9 of 9 complete, 0 remaining, and `state` `all_done`.
- `openspec validate the-runners-pass-reads-flumes-status-once --strict` says the change is valid.
- A trial `openspec archive the-runners-pass-reads-flumes-status-once --yes` ran on a copy of `openspec/` in a scratch directory. It applied `~ 5 modified` to `work-into-flume`. Each MODIFIED header found its requirement. `openspec validate --specs --strict` then passed all 32 items.

## Tasks

All 9 tasks of `tasks.md` are ticked `[x]`. The tree holds what each task builds:

- **1.1** `facts::own_status_in` (`crates/boomdrive/src/facts.rs`) cuts `{"status":{"places":[<entry>,…]}}` from the entries that `raw_places` slices. It gives the standing place alone where one stands. Else it gives each record that `of_place` finds, in the listing's order. It gives none where the listing holds no entry of the place. Its doc names `the-runners-pass-carries-each-places-status-from-its-one-listing`. The property test `facts::tests::a_places_own_status_in_the_listing` generates standing places and records at `/p`, `/p/q` and `/pq`, which are prefixes of each other, in any order. It checks the cut byte for byte and checks that the cut holds no entry of another location. It also checks that `own_status` of the cut is the cut, and that `/q` gives none.
- **2.1** `Work` keeps `listing_text` beside `listing`. It sets both from the same reply, at the pass's first read and again where the wants ran a Flume command. `carry_statuses` reads `raw_places` once. It cuts each place's status and compares the cut with the held status by `same_places`, which compares `status.places` as JSON. It carries the cut with the pass's time only where they differ. It runs no `status_of` and takes no `say`. The landing told to the keeper is still read through `carried_entry`. In `the_status_byte_for_byte`, `statuses_of(&stub)` is 0 after each pass.
- **2.2** `only_the_host_changed` and `a_launch_read_through_the_runner_alone` answer no `status-of`. `only_the_host_changed` expects 0 `status <place>` calls after both passes.
- **2.3** `a_place_tidied` expects no `Call::StatusOf` at the pass after the tidy or at the pass after that. `a_place_tidied_while_the_pass_answers_its_wants` expects one entry, `P@1793559694`, and no `StatusOf`. `grep -c a_status_flume_could_not_run crates/boomdrive/tests/statuses.rs` prints 0.
- **2.4** `a_place_in_a_repository_drained` expects no `StatusOf` at either pass. It expects the carried `status.places` to equal the fake's entry, first landed and then the tidied record. `a_place_in_a_repository_with_no_clone` keeps its expectations. The docs of `asked` and of both tests name the listing.
- **2.5** `hundreds_of_places_in_one_read` launches 200 offers. It sets `stalled` on each place, then expects one `Call::Status`, no `StatusOf`, and `stalled` true in each of the 200 carried entries.
- **2.6** `acts.rs` and `confirms.rs` read the place only for the act or the confirm, as the task says.
- **2.7** The stub's `answers_once_launched` writes `<what>.launched`. `STUB` prints that answer once the file `launched` exists, and `answers` and `answers_text` remove it.
- **3.1** `Flume::status_of(&self, place: &str)` runs `flume --json status <place>`. `Resident` and `hands::act` follow, and so do the fakes and test files that the task names.

The branch touches only the files that the proposal's Touches names, and the change itself. The archive writes `openspec/specs/work-into-flume/spec.md`.

## Scenarios

Each scenario's test was read against its WHEN and THEN. `statuses::y` is the function `y` in `crates/boomdrive/tests/statuses.rs`.

### work-into-flume (5 modified requirements, 9 scenarios)

| Requirement | Scenario | Proved by |
|---|---|---|
| Flume's status of each place is carried as Flume gave it | The status byte for byte | `statuses::the_status_byte_for_byte` |
| | Only the host changed | `statuses::only_the_host_changed` |
| | Every record of a tidied place | `facts::tests::a_places_own_status_in_the_listing` |
| | Hundreds of places in one read | `statuses::hundreds_of_places_in_one_read` |
| A place the listing no longer holds keeps its last status | A place tidied | `statuses::a_place_tidied` |
| A place whose repository has no clone is asked of Flume no more | A place in a repository with no clone | `statuses::a_place_in_a_repository_with_no_clone` |
| A place in a repository drained is followed to its end through its clone | A place in a repository drained | `statuses::a_place_in_a_repository_drained` |
| The statuses are carried against Flume's listing as it stands once the wants are answered | A place tidied while the pass answers its wants | `statuses::a_place_tidied_while_the_pass_answers_its_wants` |
| | A quiet pass reads the listing once | `statuses::a_place_tidied_while_the_pass_answers_its_wants` (its second pass) |
| | A pass that answers a command reads the listing once | `statuses::a_pass_that_answers_a_command_reads_the_listing_once` |

The requirements also hold by reading `carry.rs`:

- **The cut is carried only where its entries change, as JSON.** `same_places` reads both texts as JSON and compares `facts::places`. A status that an earlier release held, printed by `flume status <place>` with its members in another order, compares equal and is relisted with its time kept (design Decision 2, Migration Plan).
- **No clone, nothing new.** `Keeping::NotYet` and `Keeping::NotNamed` `continue` before any cut, so the held status stands as it was.
- **The listing read once more after a Flume command.** The block at `carry.rs:692` sets `listing` and `listing_text` together from the second `self.flume.status(&folders)`. `carry_statuses` is called only from the pass, after that read. `taking` sets `listing_text: None` and calls no `carry_statuses`.
- **An unread listing carries nothing.** Where the reply is refused or unread, or is not JSON, `listing` is none and `carry_statuses` returns at once, as before.

## Claims

- `the-runners-pass-carries-each-places-status-from-its-one-listing@2ef598a8b85a` is accepted, by chuck in entry 4611. The code and the tests name it.
- `the-runners-report-holds-each-places-own-status@d6284b57690a`, the new version that the design gives, is accepted.
- The change relies on `flume-host-serves-status-and-its-subscription-on-its-socket`, `reads-go-through-the-resident`, `one-read-in-flight` and `no-drive-delays-another-drives-work`, and departs from none.

## Observations

These do not hold the change back:

- **The README still names the per-place ask.** `README.md:1620` says a place is followed through its repository's clone "as `flume --json status --repository <container> <place>`". After this change the pass carries the place's entries from its one listing and runs no such command. The proposal's Touches does not name the README, and no spec or task covers it. A later change can make the README agree. Its line about acts, at `README.md:1589`, `flume --json status <place>`, still holds.
- **The cut scans the listing once for each launch.** This is design Decision 5's trade-off, and the scan is in memory.
