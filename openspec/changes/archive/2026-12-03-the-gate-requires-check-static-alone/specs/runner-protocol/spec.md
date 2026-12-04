## RENAMED Requirements

- FROM: `### Requirement: The gate refuses a runner that offers a version the cloud's main does not speak`
- TO: `### Requirement: The protocol check refuses a runner that offers a version the cloud's main does not speak`

## MODIFIED Requirements

### Requirement: The protocol check refuses a runner that offers a version the cloud's main does not speak

`boomdrive-hosted:cloud-protocol`, run by hand, SHALL read `workers/control-plane/runner-protocol/pin.json` from boomdrive-cloud's `main` as the forge holds it, never from a cache, and SHALL fail where `spoken.json` marks spoken none, or a version the pin does not mark spoken, naming both lists. Where it cannot read the pin, it SHALL fail naming what it could not read (Boom: `the-cloud-leads-the-runners-protocol`; core.42).

#### Scenario: A runner whose versions the cloud speaks passes

- **WHEN** the check runs against a cloud whose `main` pins versions 4 and 5 spoken, the runner marking 5 alone, or 4 and 5, spoken
- **THEN** it passes, saying the cloud speaks each version the runner offers

#### Scenario: A runner that offers a version the cloud does not speak is refused

- **WHEN** the runner marks version 5 spoken and the cloud's `main` pins 3 and 4 spoken, whether or not the runner also marks 4, or the runner marks 4 alone and the cloud's `main` pins 5 alone, or the runner marks none
- **THEN** the check fails, naming the versions each side speaks and each version the runner offers that the cloud does not speak

#### Scenario: A pin that cannot be read is refused

- **WHEN** the cloud's repository cannot be fetched, its `main` holds no pin, or its pin is not JSON or does not list versions
- **THEN** the check fails, naming `workers/control-plane/runner-protocol/pin.json` and what it could not read
