## ADDED Requirements

### Requirement: drive.rec names the drive the partition's launches go to

At every write of `<label>/runner/<host>`, crew's implementation SHALL write `drive.rec` under the descriptor of a `Drive` that this repository proposes for crew: one `Drive` with the drive named by the partition's label as `Drive`, and the drive its launches go to, as the latest hello names it, as `Target`. The file SHALL pass `recfix --check`. A write's commit SHALL name `drive <label>` where it adds, changes or removes the record.

#### Scenario: A drive's target

- **WHEN** the hello names the drive `home` with `example/crew`, going to `drv-a`, and the drive `work` with `example/app`, going to `local`, and the runner reports for `home` on host `host-a`
- **THEN** `home/runner/host-a`'s `drive.rec` opens with the descriptor of a `Drive`, byte for byte, holds one `Drive`, with `Drive: home` and `Target: drv-a`, names no `work`, and passes `recfix --check`

#### Scenario: A target that changes

- **WHEN** `home/runner/host-a`'s `drive.rec` names `home` going to `local`, and the next pull's hello names `home` going to `drv-a`
- **THEN** the next report's commit names `drive home`, and the file holds `Drive: home` with `Target: drv-a`

#### Scenario: A claim names the drive's target

- **WHEN** `host-a` has no branch of `home`, and its pull claims launch 20, the hello naming the drive `home` with `example/crew`, going to `local`
- **THEN** the claim's write makes `home/runner/host-a` holding request 20's claim and a `drive.rec` naming `home` going to `local`

### Requirement: A partition whose label names no drive names no target

Where the hello names no drive by the partition's label, crew's implementation SHALL write `drive.rec` as the descriptor of a `Drive` alone, and SHALL say no line of it beyond the line that names the label and each drive the hello names.

#### Scenario: A label no drive has, and no target

- **WHEN** crew's table serves the partition `home` on host `host-a`, and the hello names the drives `family` and `work` alone
- **THEN** `home/runner/host-a`'s `drive.rec` is the descriptor of a `Drive` alone, and the one line that says this host's configuration names no drive `home` is the only line naming `home`'s drive
