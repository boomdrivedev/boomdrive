## ADDED Requirements

### Requirement: crew's command runs after a report whose places changed

After crew's implementation writes `<label>/runner/<host>` at a report, and the commit adds, changes or removes a `Place` of `places.rec`, it SHALL run `crew _reported <label>`, crew's own command for the drive, with its standard input closed (the-crew-control-plane-runs-crews-command-after-a-report). A report that changes no `Place` SHALL run nothing but a run owed after a start or a failure. A report whose branch cannot be written SHALL run nothing.

#### Scenario: A place's status is reported

- **WHEN** host-a's crew, pulled, reports launch 12 launched at a place with its status, and its commit names `places 12`
- **THEN** `crew _reported home` runs once, with its standard input closed

#### Scenario: A report that changes no place

- **WHEN** crew's command has run and succeeded after a report, and the next report changes only an answer, so its commit names no place
- **THEN** crew's command does not run again

#### Scenario: A report whose branch cannot be written

- **WHEN** host-a's crew, pulled, reports a place's status, and its state repository is gone before the write
- **THEN** the report is unsent and crew's command does not run

### Requirement: The first report of a start runs crew's command

The first report of a crew that writes `<label>/runner/<host>`, or finds it holding the files it would write, SHALL run crew's command, whether or not a place changed: the runner keeps nothing between starts, and a start may follow a commit whose run never ran.

#### Scenario: The first report of a start changes no place

- **WHEN** `home/runner/host-a` holds launch 12's place as a report gives it, and a new crew of host-a, pulled, reports the same
- **THEN** `crew _reported home` runs once

### Requirement: A failed run of crew's command is run again after the next report

A run SHALL fail where crew's command exits other than 0, ends on a signal, cannot start, is stopped at its limit, or is stopped at the runner's stop. After a failed run, the next report whose write succeeds SHALL run crew's command again, whether or not it changed a place, until a run succeeds.

#### Scenario: A report after a failed run changes no place

- **WHEN** crew's command exits 1 after a report, and the next report changes no place
- **THEN** crew's command runs at both reports

### Requirement: A failed run of crew's command is said once for each cause

crew's implementation SHALL say one line for each cause of a failed run, `crew: crew _reported <label> <words>; it runs again after the next report`, its words `exited <code>: <crew's last line on standard error, else on standard output>`, `could not run: <why>`, `was still going after <limit> and was stopped`, or `was stopped as the runner stopped`. It SHALL say no cause again until a run succeeds. A run that succeeds after a failure SHALL say `crew: crew _reported <label> ran, after failing`.

#### Scenario: crew refuses twice in the same words

- **WHEN** crew's command exits 1 saying `crew _reported did not finish: kit's landings card is not raised` after a report, and again after the next report, which changes no place
- **THEN** it runs at both reports, and one line says `crew: crew _reported home exited 1: crew _reported did not finish: kit's landings card is not raised; it runs again after the next report`

#### Scenario: crew refuses in other words

- **WHEN** crew's command fails after a report with one cause, and after the next report with another
- **THEN** a line says each cause, two lines in all

#### Scenario: crew runs after failing

- **WHEN** crew's command fails after a report, and succeeds after the next, and a third report changes no place
- **THEN** one line says `crew: crew _reported home ran, after failing`, and the command does not run at the third report

#### Scenario: crew is not found

- **WHEN** crew's program is not there, and two reports follow
- **THEN** one line says `crew _reported home could not run: `, naming why

### Requirement: crew's command runs beside the partition's pass

crew's implementation SHALL run crew's command on a thread of the partition's own, so no report, pull, launch or act of the partition waits on it, nor any of another partition. A partition SHALL have one run going at most. A report that asks for a run while one goes SHALL be answered at once, and one more run SHALL follow the run in hand, however many reports asked. When a partition's crew is dropped, it SHALL begin no further run, and SHALL wait for the run in hand to end.

#### Scenario: A report while a run goes

- **WHEN** crew's command runs after home's report and holds until the test lets it go, and home reports a place's new status meanwhile
- **THEN** that report is written and answered while the run goes, and once the run is let go, crew's command runs one more time

#### Scenario: Another partition's run goes meanwhile

- **WHEN** host-a's crew serves `home` and `work`, crew's command for `home` holds until the test lets it go, and `work` reports a place's status
- **THEN** `crew _reported work` runs while `crew _reported home` still holds

### Requirement: crew's command is bounded as the runner's calls are

crew's command SHALL run by `weir-bounded`, in a process group of its own, to its limit, five minutes, or the runner's halt, whichever comes first. At the first of them, its group SHALL be asked to end, given two seconds, then killed, with everything it started. A run begun once the halt is set SHALL run nothing.

#### Scenario: The limit is five minutes

- **WHEN** crew's implementation is opened for the runner
- **THEN** its program is `crew` on the runner's `PATH`, and its limit is five minutes

#### Scenario: A run that never ends

- **WHEN** crew's command, run under a limit of 300 ms that a test gives, starts a process that never ends
- **THEN** the run is stopped, one line says `crew _reported home was still going after 300ms and was stopped`, and no process it started is left

#### Scenario: The runner stops while a run goes

- **WHEN** crew's command holds after home's report, and the runner's halt is set
- **THEN** the run ends, one line says `crew _reported home was stopped as the runner stopped`, and no process it started is left

#### Scenario: The runner runs crew's command after its report

- **WHEN** `boomdrive run --once` carries crew's partition `home` over a scratch state repository holding a launch for this host, with a stand-in `crew` first on its `PATH`
- **THEN** the stand-in is asked `_reported home` once the report is written
