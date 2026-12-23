# Spec Delta

## ADDED Requirements

### Requirement: A pull is told whether a change of Flume's status alone made its pass due

Each pull SHALL be told what made its pass due: a change of Flume's status heard, or anything else, which is the part's first pass, its timer, a lease, its implementation's wake or `boomdrive run --once`. A pass that a change and any of the others made due SHALL be told as the others. An implementation MAY read its copy of its control plane's state at a pass a change alone made due. The hosted implementation and the fake control plane SHALL answer both alike.

#### Scenario: What each pass's pull is told

- **WHEN** the runner carries `home`, whose floor is 15 seconds, with `poll_interval` one minute: its first pass runs, a change is heard, and once the change's pass has run its implementation wakes it
- **THEN** the first pull is told of no change, the second, 15 seconds in, of a change, and the third of no change

#### Scenario: A change heard as the timer comes due

- **WHEN** a change was heard and the part's timer is due at the same instant
- **THEN** one pass runs, and its pull is told of no change

#### Scenario: One pass

- **WHEN** `boomdrive run --once` makes its control pass
- **THEN** its pull is told of no change
