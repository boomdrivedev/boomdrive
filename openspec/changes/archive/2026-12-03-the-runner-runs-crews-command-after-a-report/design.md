# Design

This design carries out the Boom decision `the-crew-control-plane-runs-crews-command-after-a-report`, which closes a gap in the accepted invariant `a-landing-is-never-a-persons-act`: a green bolt waits with no hold. It relies on `a-land-is-flumes-retry-of-the-places-submission`, on `no-drive-delays-another-drives-work`, on `no-try-of-a-git-call-to-a-remote-runs-past-thirty-seconds`, on `a-host-runs-only-the-work-that-planning-or-a-person-asked-for`, on `a-gate-test-asserts-no-real-time-bound` and on `a-leaked-child-fails-its-test`. crew's half, `crew _reported <label>`, is crew's: it asks for the landing of each proven bolt that is not held, once for each bolt, does nothing when none is due, and exits other than 0 when it fails, so the runner runs it again.

## Decision 1: The run follows a commit that changes a Place

crew's implementation runs the command in its own `report`, after weir-branch's write of `<label>/runner/<host>` lands. The run follows the commit where the files the write landed add, change or remove a `Place` record of `places.rec`, keyed by its `Request`. A `Place` is the status of a launched place, and a bolt's proof is a change of that status: a chore merged or landed, a base place live, a head moved. The decision names "a report whose places changed".

The write's form gives the texts from the tip at each try, and the last try's texts are the commit that lands, so the change is read from that last form. A write that lands nothing changed no place.

Not taken:

- Any change to `places.rec`, so a role's `Run` too. A role's run is no bolt's proof, so the command would run for nothing.
- Any commit at all. An answer alone, such as a retry answered `done`, makes no bolt proven, so the command would run at most reports for nothing.

## Decision 2: One thread for each partition, and one run at a time

A part's control pass runs on the part's own thread, and its report is one step of that pass. A command run inside `report` would hold the part's next pull, launches and acts behind it, which the decision forbids. So each partition's crew runs the command on a thread of its own, started at the first run it asks for. `report` only asks for a run and returns. Each partition has its own thread, so no partition's run waits on another's (`no-drive-delays-another-drives-work`).

A partition has at most one run going. A report that asks while a run goes leaves one run asked, which starts when the run in hand ends: the run in hand may have read crew's branch before that report's commit. Two or more asks while a run goes still make one run after it.

When a partition's crew is dropped, its thread begins no further run, and the drop waits for the run in hand to end. The run ends by itself, at its limit or at the runner's halt, so the wait is bounded. The runner sets its halt at its stop before it drops its parts, so its stop ends the run at once (`workers-end-with-their-owner`, `nothing-detached`).

Not taken: the run inside `report`, on the part's thread. It is simpler, but a slow crew would delay the drive's launches and reports by as much as the limit.

## Decision 3: The run is bounded as the runner's calls are

The command runs by `weir-bounded`'s `output`: in a process group of its own, its output written to temporary files, stopped at its limit or at the runner's halt, whichever comes first, its group asked to end, given two seconds, then killed. A run begun once the halt is set runs nothing. This is the runner's one bounded child call today: every git call of the runner's to a remote takes it (`no-try-of-a-git-call-to-a-remote-runs-past-thirty-seconds`). The accepted decision `each-process-a-tool-starts-goes-through-weir-residents-child-call` names weir-resident's child call. boomdrive's pin of weir holds no weir-resident yet, so the run takes `weir-bounded` as the runner's other calls do, and moves to weir-resident's call with them.

The limit is five minutes. crew's command reads the drive's plan, its requests and its runners' branches, and raises each due kit's landings card, which forecasts the bolt against main and may run on the drive's main machine. Each of those is a call to a remote that crew bounds at the family's thirty seconds. Five minutes is ten such tries. A run stopped at the limit fails, and is run again after the next report (Decision 4).

Not taken: thirty seconds, the limit of one try of a call to a remote. crew's command is several such calls, and a limit of one try would stop a sound run that makes more than one slow call.

## Decision 4: A failed run is said once for each cause, and run again after the next report

A run fails where the command exits other than 0, ends on a signal, cannot start, is stopped at its limit, or is stopped at the runner's stop. Each failure has its words: `crew _reported <label> exited <code>: <crew's last line>`, crew's last line on standard error, else on standard output; `crew _reported <label> could not run: <why>`; `crew _reported <label> was still going after <limit> and was stopped`; `crew _reported <label> was stopped as the runner stopped`. The partition says each cause once, as `crew: <words>; it runs again after the next report`, and says no cause again until a run succeeds. A run that succeeds after a failure says one line, `crew: crew _reported <label> ran, after failing`. A run that succeeds says nothing else: crew says what it did (`a-host-runs-only-the-work-that-planning-or-a-person-asked-for`, each tool reporting its own result).

After a failed run, the next report whose write succeeds asks for a run, whether or not it changed a place. The run is owed until one succeeds.

The first report of each start is owed a run in the same way. The runner keeps nothing between starts, and a start may follow a commit whose run never ran or never ended, such as one stopped by the runner's stop. Running the command once at the first report of a start costs one run, and crew's command does nothing when nothing is due.

Not taken: keeping the run owed in a file across starts. It would add a state file for one run that the first report of a start makes anyway.

## Decision 5: crew's program is `crew` on the runner's PATH

The runner runs Flume, sluice and millpond by their names on the host's `PATH`, which the set's service gives the user's profiles. crew's program is found the same way: `crew` on that `PATH`. `boomdrive_crew::open`, the runner's way in, gives `crew` and the five-minute limit. `parts` takes crew's program, a path and a limit, or none. `Crew::new` runs no command until `Crew::running` gives it a program.

The crate's tests give a stand-in program, a `sh` script in the test's scratch folder, and a short limit where a test needs one. `common`'s `parts` gives none. The binary's tests put a stand-in `crew` first on the binary's `PATH`, beside its stand-in `flume` and `sluice`, so no test runs the host's own `crew`. A test that waits for a run waits for the partition's thread to end its runs, by `Crew::await_runs`, and asserts no bound on real time (`a-gate-test-asserts-no-real-time-bound`). A test that holds a run ends it by the halt before the test ends (`a-leaked-child-fails-its-test`).

## Decision 6: No clock

The decision does not take crew's follower on a one-minute clock: a clock that reads when nothing changed is the idle load this family removes. The runner's run follows a commit, and a failed run waits for the next report, so nothing runs on a clock of its own.
