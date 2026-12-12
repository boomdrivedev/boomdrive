# Spec Delta

## MODIFIED Requirements

### Requirement: The runner hears Flume's status from flume host

While `boomdrive run` carries a control plane's parts, it SHALL hold one subscription to flume host and keep the latest `document` as flume host sent it. Each pass SHALL read its status from that document, and run no `flume --json status`. A document that differs from the one held of the same ask SHALL tell every part a change of Flume's status was heard. `boomdrive run --once` SHALL ask `{"ask":"status"}` for each read. A runner that carries no part SHALL hold none (core.13).

#### Scenario: Passes read the subscription

- **WHEN** the runner carries `home`, `poll_interval` is a second, and a stub flume host answers on the socket
- **THEN** three control passes run, the stub flume host is asked one subscription, which names the kept clone's folder, and the stub `flume` is asked no `status`

#### Scenario: A change heard wakes the parts

- **WHEN** the runner carries `home`, whose implementation names no floor, `poll_interval` is an hour, and its first control pass ended
- **AND** the stub flume host sends a document that differs from the one held
- **THEN** `home` makes a control pass within seconds

#### Scenario: A runner that carries no part

- **WHEN** the configuration names no control plane, and no drive names a `cloud_id` or takes a cloud drive
- **THEN** the runner makes no connection to flume host's socket

## ADDED Requirements

### Requirement: A change heard makes a part's pass due at its floor

A change of Flume's status heard SHALL make a part's next control pass due once its implementation's `status_wake_floor` has passed since its last pass began, and at once where it has. A pass SHALL take every change heard before it began. The floor SHALL hold no pass that the part's timer, a lease or its implementation's wake makes due (sluice-host-alone-fetches-and-only-when-an-act-asks).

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
