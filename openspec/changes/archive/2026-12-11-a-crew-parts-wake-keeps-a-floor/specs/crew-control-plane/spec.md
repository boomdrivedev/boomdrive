# Spec Delta

## ADDED Requirements

### Requirement: A crew part's wake by a change of Flume's status keeps a floor of 15 seconds

Each crew part SHALL name 15 seconds as the floor of a pass that a change of Flume's status wakes, `STATUS_WAKE_FLOOR`, since each of its passes calls the remote of its partition's state repository. A burst of changes SHALL make one pass of the part in each 15 seconds at most (sluice-host-alone-fetches-and-only-when-an-act-asks).

#### Scenario: Crew's floor

- **WHEN** crew's part is open
- **THEN** its floor is 15 seconds, and equals `STATUS_WAKE_FLOOR`
