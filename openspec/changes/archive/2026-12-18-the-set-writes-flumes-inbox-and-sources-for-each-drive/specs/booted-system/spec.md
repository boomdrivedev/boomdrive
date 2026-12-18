# Spec Delta

## MODIFIED Requirements

### Requirement: Each tool of the set answers in the booted system

The boot's script SHALL run, as `alice` by a login shell, each tool of the set the modules install on the machine, by its program's name. Each tool but Rex SHALL be run with `--version`, and Rex as `rex version`, its own answer of its version. The script SHALL fail where a command fails, or where its answer does not hold the version of the flake's `aarch64-linux` package of that tool.

#### Scenario: Each tool's answer

- **WHEN** the boot is evaluated
- **THEN** its answers are `flume`, `sluice`, `timber`, `millpond`, `headwater`, `rollway`, `herdr`, `rex`, `wt`, `ghostty` and `secretspec`, each with its command and the version of the flake's `aarch64-linux` package of that tool, and its script runs each answer

#### Scenario: Every tool installed answers

- **WHEN** the system profile of the boot's machine is read
- **THEN** each package of it that is one of the flake's `aarch64-linux` packages of a tool has an answer

#### Scenario: flume's answer is its revision

- **WHEN** the booted system's flume is asked `flume --version`
- **THEN** its answer holds the revision of Flume's tag the set names, since flume's `--version` names the revision it was built from and its build, and no release

#### Scenario: millpond's answer is its revision

- **WHEN** the booted system's millpond is asked `millpond --version`
- **THEN** its answer holds the revision of millpond's tag the set names, since millpond's `--version` names the revision it was built from and no release

#### Scenario: timber's answer is its revision

- **WHEN** the booted system's timber is asked `timber --version`
- **THEN** its answer holds the revision of timber's tag the set names, since timber's `--version` names the revision it was built from and its build, and no release

#### Scenario: Rollway's answer is its revision

- **WHEN** the booted system's Rollway is asked `rollway --version`
- **THEN** its answer holds the revision of Rollway's tag the set names, since Rollway's `--version` names the revision it was built from and its build, and no release

### Requirement: The stand-in is a Nix wrapper of Flume's stand-in for Claude Code

The account's program SHALL be a Nix wrapper of Flume's stand-in for Claude Code, as nixpkgs wraps Claude Code on Linux: `bin/claude` running `bin/.claude-wrapped` beside it. The stand-in SHALL be built from Flume's flake's own package, of the set's Flume's source, which names no version, with Flume's feature `tools`. The wrapper SHALL be no package of the flake.

#### Scenario: The wrapper

- **WHEN** the boot's machine is evaluated
- **THEN** the wrapper's `bin/claude` is nixpkgs' wrapper of `bin/.claude-wrapped`, which is the stand-in built from Flume's flake's own `aarch64-linux` package, of the source of the flake's `aarch64-linux` Flume, with `--features tools` and the binary `flume-stand-in`, and neither the wrapper nor the stand-in is among the flake's packages

#### Scenario: The stand-in's acts

- **WHEN** the wrapper is evaluated
- **THEN** it sets `STAND_IN_SCRIPT` to a file of one run whose acts write a file in the place and commit it, and sets no variable named for a token, key or credential
