# Verify

The change `the-runner-reports-each-places-own-status`, on the branch
`change/the-runner-reports-each-places-own-status` at `3f12082d`, cut
from `bolt/the-runners-record-of-places-stays-small`, verified on
2026-12-04.

**Verdict: the whole checks pass and the work holds. The change is
archived.**

## The whole checks

`sluice exec main -- moon run ':#check-static' ':#check-fast'`, run once,
exited 0: 36 tasks completed, 5 of them replayed from the cache, in
3 m 13 s.

| Project | Tasks | Outcome |
|---|---|---|
| `boomdrive` | format, lint, typecheck, test | pass; 796 tests, 796 passed |
| `boomdrive-control` | format, lint, typecheck, test | pass; 48 tests, 48 passed |
| `boomdrive-crew` | format, lint, typecheck, test | pass; 190 tests, 190 passed |
| `boomdrive-hosted` | format, lint, typecheck, test | pass; 234 tests, 234 passed |
| `nix` | format, lint, typecheck, test, mac-sh | pass |
| `site` | install, check, build, test, workflow | pass |
| `models` | typecheck | pass |
| `root` | format, toolchain, specs, changes, commits, releases, install, versions | pass; `root:specs` 29 passed, 0 failed |

The tests that the change's tasks name each passed in that run:

- `boomdrive facts::tests::the_places_own_status` (task 1.2)
- `boomdrive::statuses the_status_byte_for_byte` (task 2.1)
- `boomdrive::pass a_kits_two_launches_claimed_launched_held_then_launched_once_the_first_lands` (task 2.2)
- `boomdrive-crew::write a_places_status_as_flume_gave_it` (task 4.1)
- `boomdrive::statuses only_the_host_changed` (the scenario "Only the host changed", unchanged)

## OpenSpec

- `openspec instructions apply --change the-runner-reports-each-places-own-status --json`:
  state `all_done`, each of the six tasks done.
- `openspec validate the-runner-reports-each-places-own-status --strict`:
  `Change 'the-runner-reports-each-places-own-status' is valid`.

## Tasks

- **1.1** `Cargo.toml` takes `proptest = "1"` in
  `[workspace.dependencies]`, and `crates/boomdrive/Cargo.toml`'s
  `[dev-dependencies]` takes `proptest.workspace = true`, each with a
  comment naming the two claims. `Cargo.lock` follows.
- **1.2** `facts::own_status` slices `status.places` through `RawValue`
  into `{"status":{"places":<places>}}`, and gives none where the text
  is not JSON or its `status` holds no `places`. Its doc cites
  Decision 1. The property test `the_places_own_status` generates
  `places`, `host` and their order, and checks the cut, that the cut of
  the cut is the cut, and none for a text that is no JSON or holds no
  `status.places`.
- **2.1** `carry_statuses` carries `facts::own_status(line)`, or the
  line where that gives none. Its doc names the place's own status.
  `the_status_byte_for_byte` expects the place's own status of
  `status-answer.json` and of its stalled answer, with no `"host"`.
- **2.2** `pass.rs` expects `places.rec`'s `Status` of request 1 to be
  the place's own status of `status_of_launched`, with no `"host"`.
- **3.1** `git log --format='%(trailers:key=Host-move,valueonly)'
  origin/bolt/the-runners-record-of-places-stays-small..HEAD --
  crates/boomdrive/src/carry.rs` prints one step, from `9cd1c111`
  `feat(boomdrive): carry each place's own status`: stop the runner, cut
  each status in `<data>/control/report.json` by design Decision 3's jq
  line, keep that file, `answers.rec` and `places.rec`, then start the
  runner. No code cuts a status that the report already holds.
  The jq line, run on a sample `report.json` with Flume 0.4.1's
  `status-answer.json`, a `null` status and a status that is not JSON,
  cut the first to `{"status":{"places":…}}` with no `"host"`, its `at`
  and `listed` kept, left the other two as they stood, and gave the same
  file when run a second time.
- **4.1** `common::status_code_own()` slices `status-code.json`'s
  `status.places` as Flume printed it. `a_places_status_as_flume_gave_it`
  gives the report that status, checks that it holds no `"host"`, and
  checks `places.rec`'s `Status` for request 12 byte for byte, and
  crew's descriptors.

## Requirements and scenarios

### work-into-flume: Flume's status of each place is carried as Flume gave it

Met. `carry_statuses` carries the place's own status, on one line, under
the launch's lease. It asks again only where `carried_entry` differs
from the listing's entry. `carried_entry` reads the entry through
`facts::entry` from `status.places`, so it reads a cut status and a
whole one the same.

- **The status byte for byte**: met by `the_status_byte_for_byte`. The
  carried text is `{"status":{"places":`, the fixture's `status.places`
  byte for byte, and `}}`, on one line, with no host part, and its time
  is the pass's.
- **Only the host changed**: met by `only_the_host_changed`. The
  listing's host part is not compared, so no `flume status <place>` is
  run and the report is unchanged.

### crew-control-plane: The runner's branch holds crew's three files in crew's formats

Met. crew's implementation writes the report's status as it stands, so
`places.rec`'s `Status` is the place's own status as the report carries
it. `crates/boomdrive-crew/src` is unchanged.

- **The first report**: met by its test, unchanged.
- **A place's status as Flume gave it**: met by
  `a_places_status_as_flume_gave_it`.

### Readers of a carried status

No code reads the host part of a carried status. `facts::host_part`
(`hello.rs`) and `facts::host_room` (`carry.rs`) read the pass's
listing. The hosted copy reads `/status/places/0`, and crew's
implementation reads `status.places`. Each reads both forms the same.
