# Spec Delta

## ADDED Requirements

### Requirement: boomdrive names its revision and its build

`boomdrive --version` and `boomdrive -V` SHALL print `boomdrive revision <revision>, built by <compiler> for <target>` on standard output and exit 0, and name no version (`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`). The revision is the one its build was given, else its checkout's commit, else `unknown`. `boomdrive` with no command, or with one it does not know, SHALL print its usage on standard error and exit 2.

#### Scenario: The revision and the build

- **WHEN** `boomdrive --version` runs, and then `boomdrive -V`
- **THEN** each prints `boomdrive revision <the revision it was built from>, built by <rustc -V> for <its target>`, holds no version, and exits 0

#### Scenario: A build given its revision

- **WHEN** the build is given the revision `0123456789abcdef0123456789abcdef01234567`
- **THEN** `boomdrive --version` names that revision

#### Scenario: A build in a checkout

- **WHEN** the build is given no revision, in a checkout whose HEAD is a commit `C`
- **THEN** `boomdrive --version` names `C`, and a commit or a checkout of another commit builds the line again

#### Scenario: A build outside a checkout

- **WHEN** the build is given no revision, outside any checkout
- **THEN** `boomdrive --version` names the revision `unknown`

#### Scenario: No command

- **WHEN** `boomdrive` runs with no arguments
- **THEN** it prints its usage on standard error and exits 2

### Requirement: The runner names itself by its revision wherever it names itself

The runner SHALL give the words of `boomdrive --version` as its hello's runner version and at the start of the line that `boomdrive run` starts with. Its hello to flume host SHALL be `boomdrive/<revision>`. It SHALL name no version in any of them.

#### Scenario: The hello's runner version

- **WHEN** the runner reads its hello for a control pass
- **THEN** its runner version is the line `boomdrive --version` prints, without its line's end

#### Scenario: The line the runner starts with

- **WHEN** `boomdrive run` starts
- **THEN** its first line opens with the line `boomdrive --version` prints, then `: keeping`

#### Scenario: The hello to flume host

- **WHEN** the runner asks flume host for its status
- **THEN** its first line to flume host is `{"hello":"boomdrive/<revision>"}`, the revision `boomdrive --version` names

## REMOVED Requirements

### Requirement: boomdrive prints its version

**Reason**: A binary names its revision and its build, never a version (`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`).
**Migration**: The requirement `boomdrive names its revision and its build`. The version of a release is the name that timber's index gives the build's bytes.
