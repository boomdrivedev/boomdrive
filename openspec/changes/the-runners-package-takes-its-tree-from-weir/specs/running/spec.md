# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: boomdrive names its revision and its build`
- TO: `### Requirement: boomdrive names its root tree and its build`
- FROM: `### Requirement: The runner names itself by its revision wherever it names itself`
- TO: `### Requirement: The runner names itself by its root tree wherever it names itself`

## MODIFIED Requirements

### Requirement: boomdrive names its root tree and its build

`boomdrive --version` and `boomdrive -V` SHALL print `boomdrive tree <id>, built by <compiler> for <target>` on standard output and exit 0, and name no version and no commit (`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`). `boomdrive` with no command, or with one it does not know, SHALL print its usage on standard error and exit 2.

#### Scenario: The revision and the build

- **WHEN** `boomdrive --version` runs, and then `boomdrive -V`
- **THEN** each prints `boomdrive tree <the tree id it was built from>, built by <rustc -V> for <its target>`, holds no version, and exits 0

#### Scenario: A build given its revision

- **WHEN** the build is given the tree id `0123456789abcdef0123456789abcdef01234567` in `BOOMDRIVE_TREE`
- **THEN** `boomdrive --version` names that id

#### Scenario: A build in a checkout

- **WHEN** the build is given no tree id, in a checkout whose HEAD is a commit `C`
- **THEN** `boomdrive --version` names the tree id of the checkout's tracked files as they are, never `C`, and a commit or a checkout of another commit builds the line again

#### Scenario: A build outside a checkout

- **WHEN** the build is given no tree id, outside any checkout
- **THEN** `boomdrive --version` names the tree `unknown`

#### Scenario: No command

- **WHEN** `boomdrive` runs with no arguments
- **THEN** it prints its usage on standard error and exits 2

### Requirement: The runner names itself by its root tree wherever it names itself

The runner SHALL give the words of `boomdrive --version` as its hello's runner version and at the start of the line that `boomdrive run` starts with. Its hello to flume host SHALL be `boomdrive/<tree id>`. It SHALL name no version and no commit in any of them.

#### Scenario: The hello's runner version

- **WHEN** the runner reads its hello for a control pass
- **THEN** its runner version is the line `boomdrive --version` prints, without its line's end

#### Scenario: The line the runner starts with

- **WHEN** `boomdrive run` starts
- **THEN** its first line opens with the line `boomdrive --version` prints, then `: keeping`

#### Scenario: The hello to flume host

- **WHEN** the runner asks flume host for its status
- **THEN** its first line to flume host is `{"hello":"boomdrive/<tree id>"}`, the tree id `boomdrive --version` names

## ADDED Requirements

### Requirement: A build of the runner takes its tree id by weir's crate

A build of the runner SHALL take its tree id by weir's crate `weir-git-tree`, which owns the rule (`a-rule-two-tools-apply-has-one-owner`): the id given in `BOOMDRIVE_TREE`, else that of its checkout's tracked files as they are on disk, else `unknown`. It SHALL never name a commit. The tree SHALL hold no other code that works out a tree id or reads a commit to name a build.

#### Scenario: The build script is weir's one call

- **WHEN** the boomdrive crate's rules test reads the build script of each crate
- **THEN** `crates/boomdrive-program/build.rs` alone is there, it calls `weir_git_tree::stamp` with `BOOMDRIVE` and the paths `crates`, `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml` and `.prototools`, and it runs no git

#### Scenario: The crate is taken alone

- **WHEN** the boomdrive crate's rules test reads `Cargo.toml` and `Cargo.lock`
- **THEN** `weir-git-tree` is at one revision of weir, every other crate of weir is at one other, and only `crates/boomdrive-program` depends on `weir-git-tree`, as a build dependency

### Requirement: Only the program's own package holds the tree id

The program `boomdrive` SHALL be a package of its own, `crates/boomdrive-program`, that hands its tree id and its build to the library as values. No library SHALL read either from its own build, and a test of the library that starts the program SHALL start an example of it with a fixed id. So a commit compiles no library and no library's test (`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`).

#### Scenario: The program built and run

- **WHEN** the program's own test runs `boomdrive --version`
- **THEN** the line holds the `BOOMDRIVE_TREE` and the `BOOMDRIVE_BUILD` that its build script gave

#### Scenario: No library reads the id from its build

- **WHEN** the boomdrive crate's rules test reads every file under the `src` of each crate but `crates/boomdrive-program`
- **THEN** none names `BOOMDRIVE_TREE` or `BOOMDRIVE_BUILD`, and no other crate has a build script

#### Scenario: The library's tests start the example

- **WHEN** a test of `crates/boomdrive` runs the program's `--version`
- **THEN** the line is `boomdrive tree 4b825dc642cb6eb9a060e54bf8d69288fbee4904, built by rustc 0.0.0 for a-test`
