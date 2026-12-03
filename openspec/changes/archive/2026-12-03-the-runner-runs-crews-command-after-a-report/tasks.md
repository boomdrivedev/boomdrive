# Tasks

## 1. The run of crew's command

- [x] 1.1 `write::places_changed` says whether a write's texts add, change or remove a `Place` of the tip's `places.rec`, and `Crew::report` reads it from the write's last form (Decision 1). True when `devenv shell -- cargo test -p boomdrive-crew places_changed` passes.
- [x] 1.2 `reported.rs` runs `crew _reported <label>` on a thread of the partition's own, by `weir-bounded` to its limit or the runner's halt, one run at a time and one more after it however many asked; a dropped crew begins no run and waits for the one in hand (Decisions 2 and 3). True when `devenv shell -- cargo test -p boomdrive-crew --test reported` passes, proving "A place's status is reported", "A report while a run goes", "Another partition's run goes meanwhile", "A run that never ends" and "The runner stops while a run goes".
- [x] 1.3 A failed run is said once for each cause and run again after the next report; the first report of a start runs the command; a report that changes no place, or whose branch cannot be written, runs nothing (Decision 4). True when `devenv shell -- cargo test -p boomdrive-crew --test reported` passes, proving "A report that changes no place", "A report whose branch cannot be written", "The first report of a start changes no place", "A report after a failed run changes no place", "crew refuses twice in the same words", "crew refuses in other words", "crew runs after failing" and "crew is not found".
- [x] 1.4 `open` gives `crew` on the `PATH` and five minutes; `parts` takes crew's program or none; `common` gives none (Decision 5). True when `devenv shell -- cargo test -p boomdrive-crew --test reported the_limit_is_five_minutes` passes, proving "The limit is five minutes", and `sluice exec main -- moon run boomdrive-crew:lint` passes.

## 2. The runner's tests

- [x] 2.1 The binary's tests put a stand-in `crew` first on its `PATH` wherever they run the runner over crew's implementation, and `one_control_pass` asserts the stand-in was asked `_reported home` (Decision 5). True when `devenv shell -- cargo test -p boomdrive --test control one_control_pass` passes, proving "The runner runs crew's command after its report", and `sluice exec main -- moon run boomdrive:lint` passes.

## 3. The words

- [x] 3.1 `README.md`'s paragraph on control passes says that crew's implementation runs `crew _reported <label>` after a report whose places changed, bounded, beside the pass, and again after a failure. True when `sluice exec main -- moon run root:format` passes.

## 4. The specs

- [x] 4.1 The change validates and archives into specs that pass OpenSpec's strict check (core.61). True when `sluice exec main -- moon run root:specs root:changes` passes.
