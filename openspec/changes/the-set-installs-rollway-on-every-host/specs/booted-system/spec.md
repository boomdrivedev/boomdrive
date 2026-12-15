## MODIFIED Requirements

### Requirement: Each tool of the set answers in the booted system

The boot's script SHALL run, as `alice` by a login shell, each tool of the set the modules install on the machine, by its program's name. Each tool but Rex SHALL be run with `--version`, and Rex as `rex version`, its own answer of its version. The script SHALL fail where a command fails, or where its answer does not hold the version of the flake's `aarch64-linux` package of that tool.

#### Scenario: Each tool's answer

- **WHEN** the boot is evaluated
- **THEN** its answers are `flume`, `sluice`, `timber`, `millpond`, `headwater`, `rollway`, `herdr`, `rex`, `wt` and `ghostty`, each with its command and the version of the flake's `aarch64-linux` package of that tool, and its script runs each answer

#### Scenario: Every tool installed answers

- **WHEN** the system profile of the boot's machine is read
- **THEN** each package of it that is one of the flake's `aarch64-linux` packages of a tool has an answer

#### Scenario: millpond's answer is its revision

- **WHEN** the booted system's millpond is asked `millpond --version`
- **THEN** its answer holds the revision of millpond's tag the set names, since millpond's `--version` names the revision it was built from and no release

#### Scenario: timber's answer is its revision

- **WHEN** the booted system's timber is asked `timber --version`
- **THEN** its answer holds the revision of timber's tag the set names, since timber's `--version` names the revision it was built from and its build, and no release

#### Scenario: Rollway's answer is its revision

- **WHEN** the booted system's Rollway is asked `rollway --version`
- **THEN** its answer holds the revision of Rollway's tag the set names, since Rollway's `--version` names the revision it was built from and its build, and no release
