## ADDED Requirements

### Requirement: A hello names each drive's repositories the runner does not keep, and reads with none where it names none

A hello SHALL carry, for each drive the runner names, each repository of it that the runner does not keep, in order: its address, and why, in words. It SHALL round-trip through JSON unchanged. A hello's JSON that names no such repository SHALL read as naming none (`the-runner-reports-each-repository-it-leaves-and-why`).

#### Scenario: A hello naming an unkept repository

- **WHEN** a hello names the drive `home` with `example/app` unkept, why `left: /d/repositories/example/app is a clone the runner made of elsewhere/app, so none is made`, and the drive `work` with none
- **THEN** it round-trips through JSON unchanged

#### Scenario: A hello from before its unkept repositories

- **WHEN** a hello's JSON names no drained repository, no drives, no drive's target and no unkept repository
- **THEN** it reads naming none drained, no drive, no drive's target and no unkept repository
