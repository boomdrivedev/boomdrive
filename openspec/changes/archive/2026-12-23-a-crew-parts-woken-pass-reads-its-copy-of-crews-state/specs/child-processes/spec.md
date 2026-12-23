## MODIFIED Requirements

### Requirement: A call to a remote ends with its whole group at its limit

Each git call of the runner's to a remote, a clone's fetch, SHALL take weir-bounded's limit, 30 seconds, as its child call's limit. At the limit, its whole group SHALL be sent `SIGTERM`, given 2 seconds, then sent `SIGKILL`, and the call SHALL fail with weir-bounded's words for a call stopped at its limit. A git call that reaches no remote SHALL take no limit.

#### Scenario: What a call to a remote starts ends with it

- **WHEN** a call to a remote, run through the runner's children under a limit of 300 ms that a test gives, starts a process that starts another, and neither ever ends
- **THEN** at the limit both processes are ended, the call fails with the limit's words, and its record is gone

#### Scenario: The limit is thirty seconds

- **WHEN** the runner's git makes a call to a remote
- **THEN** its child call's limit is 30 seconds and its grace 2 seconds, and a call that reaches no remote has no limit
