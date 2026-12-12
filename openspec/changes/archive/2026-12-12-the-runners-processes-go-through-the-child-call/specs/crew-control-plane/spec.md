## MODIFIED Requirements

### Requirement: crew's command is bounded as the runner's calls are

crew's command SHALL run through the runner's child call, in a process group of its own with its record, to its limit, five minutes, or the runner's halt, whichever comes first. At the first of them, its group SHALL be asked to end, given two seconds, then killed, with everything it started. A run begun once the halt is set SHALL run nothing.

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

#### Scenario: crew's command runs in a group of its own with its record

- **WHEN** crew's command runs after home's report and holds until the test lets it go
- **THEN** it runs as the leader of a process group of its own, its record in `children/` of the runner's data directory names the word `crew`, and once it has ended the record is gone
