# Spec Delta

## ADDED Requirements

### Requirement: A pass that a change heard makes leaves the part's timer as it stands

A control pass that a change of Flume's status heard made due SHALL NOT move the part's timer. Where the timer comes due before the part's `status_wake_floor` has passed since such a pass began, the timer's pass SHALL wait until it has, so the two begin no closer than the floor.

#### Scenario: Changes heard all through two minutes

- **WHEN** the runner carries `home`, whose floor is 15 seconds, `poll_interval` is one minute, and a change is heard at each second of the clock over the two minutes from its first pass
- **THEN** the timer makes a pass of `home` one minute after the first pass and another one minute after that, and no two passes begin within 15 seconds of each other

#### Scenario: The timer comes due within the floor of a woken pass

- **WHEN** `home`'s floor is 15 seconds, `poll_interval` is one minute, its first pass began at 10:00:00, and one change is heard at 10:00:50
- **THEN** a pass that the change made due begins at 10:00:50, the timer's at 10:01:05, and the timer's next at 10:02:05

#### Scenario: A part with no floor

- **WHEN** `work`'s implementation names no floor, `poll_interval` is one minute, its first pass began at 10:00:00, and one change is heard at 10:00:50
- **THEN** a pass begins at 10:00:50, and the timer's at 10:01:00

## MODIFIED Requirements

### Requirement: boomdrive run makes control passes on a timer of their own

Where the configuration names a control plane, `boomdrive run` SHALL make each part's first control pass after its first keeping pass, and its next `poll_interval` after the start of the last that no change heard made due. After a part's pass that reported, it SHALL make that part's next sooner, by the midpoint between that pass's end and the earliest expiry of a lease the part holds not yet lapsed. A lapsed lease, or a pass that did not report, SHALL hasten none (core.22).

#### Scenario: On the control timer

- **WHEN** `poll_interval` is one minute, `fetch_interval` two minutes, and a control pass of `home` began at 10:00:00
- **THEN** `home`'s next control pass begins at 10:01:00, and the keeping passes keep their own two minutes

#### Scenario: A lapsed lease

- **WHEN** `poll_interval` is one minute, the runner holds a lease that lapsed before a control pass that began at 10:00:00, and the control plane cannot be reached
- **THEN** the next control pass begins at 10:01:00, and none runs between

#### Scenario: A pass that did not report

- **WHEN** `poll_interval` is one minute, the runner holds a lease expiring 40 seconds after a control pass that began at 10:00:00, and that pass's report was not sent
- **THEN** the next control pass begins at 10:01:00

#### Scenario: Each part on its own timer

- **WHEN** `poll_interval` is one minute, the runner carries `home` and `work`, and `work` holds a lease expiring 40 seconds after a pass of `work` that reported
- **THEN** `work`'s next control pass begins 20 seconds after that pass ended, and `home`'s keeps its own minute

### Requirement: A change heard makes a part's pass due at its floor

A change of Flume's status heard SHALL make a part's next control pass due once its implementation's `status_wake_floor` has passed since its last pass began, and at once where it has. A pass SHALL take every change heard before it began. The floor SHALL hold no pass that a lease or its implementation's wake makes due, and the timer's only after a pass that a change made due (sluice-host-alone-fetches-and-only-when-an-act-asks).

#### Scenario: A burst of changes heard

- **WHEN** the runner carries `home`, whose floor is crew's 15 seconds, `poll_interval` is an hour, and `home`'s first control pass has ended
- **AND** 100 changes are heard while the clock stands
- **THEN** `home` makes no pass until 15 seconds after its first pass began, then one pass, and none after it while the clock stands

#### Scenario: A minute of changes heard

- **WHEN** the runner carries `home`, whose floor is 15 seconds, `poll_interval` is an hour, and 100 changes are heard over the minute after its first pass, one each 600 milliseconds of the clock
- **THEN** `home` makes four passes at most within that minute, its first among them, a pass begins after the last change, and none follows it while the clock stands

#### Scenario: The control plane's wake and a part with no floor

- **WHEN** the runner carries `home`, whose floor is 15 seconds, and `work`, whose implementation names none, `poll_interval` is an hour
- **AND** `home`'s implementation wakes it, then a change is heard
- **THEN** `home` passes at once at its wake, and not at the change, and `work` passes at once at the change
