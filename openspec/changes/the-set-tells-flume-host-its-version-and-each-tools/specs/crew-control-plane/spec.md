## MODIFIED Requirements

### Requirement: crew's command runs beside the partition's pass

crew's implementation SHALL run crew's command on a thread of the partition's own, so no report, pull, launch or act of the partition waits on it, nor any of another partition. A partition SHALL have one run going at most. A report that asks for a run while one goes SHALL be answered at once, and one more run SHALL follow the run in hand, however many reports asked. A dropped crew SHALL still make a run a report asked for, unless the runner's halt is set, begin none after, and wait for each run.

#### Scenario: A report while a run goes

- **WHEN** crew's command runs after home's report and holds until the test lets it go, and home reports a place's new status meanwhile
- **THEN** that report is written and answered while the run goes, and once the run is let go, crew's command runs one more time

#### Scenario: Another partition's run goes meanwhile

- **WHEN** host-a's crew serves `home` and `work`, crew's command for `home` holds until the test lets it go, and `work` reports a place's status
- **THEN** `crew _reported work` runs while `crew _reported home` still holds

#### Scenario: A run asked for when the crew is dropped

- **WHEN** crew's command runs after home's report and holds until the test lets it go, home reports a place's new status meanwhile, and home's crew is dropped before the run is let go
- **THEN** once the run is let go, crew's command runs one more time, and the drop ends once that run has
