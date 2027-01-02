# dependency-licenses Specification

## Purpose
The gate's read of the license of each crate that the runner's build takes, so that no dependency binds boomdrive's own license, MIT OR Apache-2.0.

## Requirements

### Requirement: The gate fails a crate whose license would bind boomdrive's

`root:licenses` SHALL read, with cargo-deny and no network, the license of each crate that the build of the workspace's crates resolves, for every target and every feature, dev-dependencies among them. It SHALL fail where a crate has no license and `deny.toml` names none for it, or has only licenses that `deny.toml` does not list. It SHALL be tagged `check-static`, so each branch's gate runs it.

#### Scenario: Each crate's license is on the list

- **WHEN** `root:licenses` runs cargo-deny with `deny.toml` over the workspace
- **THEN** every crate has a license on the list, or an OR of licenses with one on it, and the task passes

#### Scenario: A crate with a license off the list

- **WHEN** a crate that the workspace's build resolves has no license and `deny.toml` names none for it, or has only a license that `deny.toml` does not list, such as GPL-3.0
- **THEN** cargo-deny names the crate and `root:licenses` fails

### Requirement: The gate fails crates that it cannot read

`root:licenses` SHALL fail where cargo-deny cannot read the workspace's crates by the `Cargo.lock` of the tree, and SHALL not pass what it did not read (`a-tools-dependencies-leave-its-license-free`).

#### Scenario: A lock that does not hold the workspace's crates

- **WHEN** a crate's `Cargo.toml` names a dependency that `Cargo.lock` does not hold
- **THEN** cargo-deny reads no license, and `root:licenses` fails

### Requirement: deny.toml lists only licenses that leave boomdrive free

`deny.toml` SHALL list only licenses that leave boomdrive free to be MIT OR Apache-2.0, and SHALL name each crate whose license it clarifies and the file it reads the license from.

#### Scenario: The list

- **WHEN** `deny.toml` is read
- **THEN** each license it allows is permissive, none of GPL, LGPL, AGPL, MPL or another copyleft license is among them, and each clarification names its crate and its license file

### Requirement: deny.toml names the crate of each license that it takes by name

Each clarification of `deny.toml` SHALL give its license file's hash, and SHALL count only while the file has that hash. A license off the list SHALL pass only by an exception that names its crate, with the reason beside it, and SHALL not join the list (`a-license-check-passes-a-license-off-its-list-only-for-a-dependency-it-names`).

#### Scenario: A crate that names no license in its manifest

- **WHEN** the workspace's build resolves `livestore`, whose manifest names no license, and `deny.toml` clarifies `livestore` as Apache-2.0 by its repository's `LICENSE`, at that file's hash
- **THEN** `root:licenses` passes `livestore`

#### Scenario: No exception for every crate

- **WHEN** `deny.toml` is read
- **THEN** no exception names a license without its crate, or stands without its reason
