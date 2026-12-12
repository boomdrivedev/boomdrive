# Spec Delta

## ADDED Requirements

### Requirement: A control plane names the floor of a pass that a change of Flume's status wakes

`ControlPlane` SHALL name, by `status_wake_floor`, the least time from the start of one of a part's passes to the start of a pass that a change of Flume's status heard makes due. Each implementation SHALL name it. Crew's implementation SHALL name 15 seconds. The hosted implementation SHALL name zero. The fake control plane SHALL name zero unless a test gives it one (sluice-host-alone-fetches-and-only-when-an-act-asks).

#### Scenario: A hosted part's floor

- **WHEN** the hosted parts `home` and `work` are open
- **THEN** each part names zero

#### Scenario: Crew's part's floor

- **WHEN** crew's part is open
- **THEN** it names 15 seconds
