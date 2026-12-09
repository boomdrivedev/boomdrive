## ADDED Requirements

### Requirement: unkept.rec names each repository of the partition's drive the runner does not keep, and why

At every write of `<label>/runner/<host>`, crew's implementation SHALL write `unkept.rec` under the descriptor of an `Unkept` that this repository proposes for crew: one `Unkept` for each repository the latest hello names unkept in the drive the label names, in the hello's order, with its address as `Repository` and its why as `Why`, and the descriptor alone where it names none. The file SHALL pass `recfix --check`.

#### Scenario: An unkept repository

- **WHEN** the hello names the drive `home` with `example/app` unkept, why `w`, and the drive `work` with `example/kit` unkept, why `v`, and the runner reports for `home` on host `host-a`
- **THEN** `home/runner/host-a`'s `unkept.rec` opens with the descriptor of an `Unkept`, byte for byte, holds one `Unkept`, with `Repository: example/app` and `Why: w`, names no `example/kit`, and passes `recfix --check`

#### Scenario: A claim names the unkept repositories

- **WHEN** `host-a` has no branch of `home`, and its pull claims launch 20, the hello naming the drive `home` with `example/app` unkept, why `w`
- **THEN** the claim's write makes `home/runner/host-a` holding request 20's claim and an `unkept.rec` naming `example/app` with `Why: w`

#### Scenario: The runner's branch names a folder it leaves

- **WHEN** crew's table serves the partition `home` on host `host-a`, the drive `home` keeps `example/app` too, `<data>/repositories/example/app` holds a folder the runner did not make, and `boomdrive run --once` runs
- **THEN** `home/runner/host-a`'s `unkept.rec` holds one `Unkept`, with `Repository: example/app` and `Why: left: <data>/repositories/example/app is not a clone the runner made, so none is made`

### Requirement: A write's commit names each unkept repository it adds, changes or removes

A write's commit SHALL name `unkept <address>` for each `Unkept` of `unkept.rec` that it adds, changes or removes, after the drive and before the previews (`the-runner-reports-each-repository-it-leaves-and-why`).

#### Scenario: A repository kept again

- **WHEN** `home/runner/host-a`'s `unkept.rec` names `example/app`, and the next pull's hello names `home` with no unkept repository
- **THEN** the next report's commit names `unkept example/app`, and the file is the descriptor of an `Unkept` alone
