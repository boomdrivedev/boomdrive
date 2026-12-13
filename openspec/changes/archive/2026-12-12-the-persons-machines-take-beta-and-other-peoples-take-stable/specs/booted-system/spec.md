# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: The workflow boots every commit a box may take`
- TO: `### Requirement: The workflow boots the commit of each run`

## MODIFIED Requirements

### Requirement: The workflow boots the commit of each run

The workflow `cache` SHALL have the job `boot`, named `boot (aarch64-linux)`, on `ubuntu-24.04-arm` and no other runner, which at every run of the workflow builds `.#checks.aarch64-linux.boot`, printing its log. No machine's deployer SHALL read its check, and no job SHALL wait on it: each machine takes the version that its channel names, and nothing of the boot (the-persons-machines-take-beta-and-other-peoples-take-stable).

#### Scenario: The boot's job

- **WHEN** the workflow is read
- **THEN** its job `boot` is named `boot (aarch64-linux)`, runs on `ubuntu-24.04-arm`, has no `needs`, no `if` and no matrix, sets up the family's cache with `skipPush: true`, and runs `nix build --no-link --print-build-logs .#checks.aarch64-linux.boot`

#### Scenario: The boot never on x86_64-linux

- **WHEN** the workflow is read
- **THEN** the job `boot` names no system but `aarch64-linux` and no runner but `ubuntu-24.04-arm`

#### Scenario: Nothing waits on the boot

- **WHEN** the workflow is read
- **THEN** no job names `boot` in its `needs`, and the job `boot` gives no `outputs`
