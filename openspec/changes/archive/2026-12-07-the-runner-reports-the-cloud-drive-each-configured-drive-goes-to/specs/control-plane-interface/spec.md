## ADDED Requirements

### Requirement: A hello names the drive each drive's launches go to, and reads with none where it names none

A hello SHALL carry, for each drive the runner names, the drive that its launches go to: a cloud drive's id, or `local`. It SHALL round-trip through JSON unchanged. A hello's JSON that names no such drive SHALL read as naming none (`a-launch-goes-to-the-cloud-drive-its-repositorys-drive-names`).

#### Scenario: A hello naming each drive's target

- **WHEN** a hello names the drive `home` with its launches going to `drv-a`, and the drive `work` with its launches going to `local`
- **THEN** it round-trips through JSON unchanged

#### Scenario: A hello from before its targets

- **WHEN** a hello's JSON names no drained repository, no drives and no drive's target
- **THEN** it reads naming none drained, no drive and no drive's target
