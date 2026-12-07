## MODIFIED Requirements

### Requirement: The boot's machine is a box that takes no work

The boot SHALL have one machine, `box`, of `aarch64-linux`. On it the set's switch, `services.boomdrive.enable`, SHALL be on for the normal user `alice`. The machine SHALL run no runner and no crew (a-host-has-no-runner, a-host-that-runs-crew-takes-the-boomdrive-crew-flake), and its system profile SHALL hold git, the host's own (core.44).

#### Scenario: The boot's system

- **WHEN** the boot's machine is evaluated
- **THEN** it is of `aarch64-linux`, with `services.boomdrive.enable`, `services.boomdrive.user = "alice"`, `alice` a normal user who lingers, no `services.crew` declared, no `boomdrive` or `crew` in the system profile, and git in the system profile

### Requirement: Each tool of the set answers in the booted system

The boot's script SHALL run, as `alice` by a login shell, each tool of the set the modules install on the machine, by its program's name. Each tool but Rex SHALL be run with `--version`, and Rex as `rex version`, its own answer of its version. The script SHALL fail where a command fails, or where its answer does not hold the version of the flake's `aarch64-linux` package of that tool.

#### Scenario: Each tool's answer

- **WHEN** the boot is evaluated
- **THEN** its answers are `flume`, `sluice`, `timber`, `millpond`, `herdr`, `rex`, `wt` and `ghostty`, each with its command and the version of the flake's `aarch64-linux` package of that tool, and its script runs each answer

#### Scenario: Every tool installed answers

- **WHEN** the system profile of the boot's machine is read
- **THEN** each package of it that is one of the flake's `aarch64-linux` packages of a tool has an answer

#### Scenario: millpond's answer is its revision

- **WHEN** the booted system's millpond is asked `millpond --version`
- **THEN** its answer holds the revision of millpond's tag the set names, since millpond's `--version` names the revision it was built from and no release

### Requirement: The boot passes only once its place's stage ends delivered at its first start

The script SHALL read `flume --json status` as `alice` until the place `boot--first`'s stage `work` ends, or `wait` passes. It SHALL pass only where the stage's state is `delivered` and its starts are 1. Otherwise it SHALL fail, naming the stage as status gives it (`the-boot-starts-a-place-before-a-set-reaches-a-box`).

#### Scenario: Delivered at its first start

- **WHEN** the boot's script is read
- **THEN** after the launch it reads `flume --json status` as `alice` by a login shell, with the timeout `wait`, until the stage `work` of the place `boot--first` is `delivered` or one of its other ends, and passes on to the last checks of the set's units only where it is `delivered` with `starts` 1

#### Scenario: A boot that fails names the stage

- **WHEN** the boot's script is read
- **THEN** where the stage ends other than `delivered` at its first start, or `wait` passes before it ends, the script raises an exception holding the stage as `flume --json status` gives it, or the place's whole status where no such stage is

## ADDED Requirements

### Requirement: The booted system's user lingers and the set's units start from boot

The boot's script SHALL do these in order, before anything logs `alice` in:

- wait for `multi-user.target`;
- find `alice` lingering, as logind gives it;
- wait for `alice`'s manager, `user@<uid>.service`, as a system unit;
- wait for `flume-host.service` and sluice's daemon, `sluice.service`, active in that manager.

After the boot's place has ended, the script SHALL find both units active, with no restart.

#### Scenario: The set's units from boot

- **WHEN** the boot's script is read
- **THEN** it waits for `multi-user.target`, finds `Linger=yes` for `alice`, waits for `alice`'s `user@<uid>.service`, and waits for `flume-host.service` and `sluice.service` in `alice`'s manager, in that order, each before the script's first command run as `alice`

#### Scenario: The set's units stay up

- **WHEN** the boot's script is read
- **THEN** after the last command it runs as `alice`, the boot's place ended, it finds `flume-host.service` and `sluice.service` in `alice`'s manager active, each with `NRestarts=0`

#### Scenario: No runner's unit

- **WHEN** the boot's script is read
- **THEN** it names no `boomdrive.service`

## REMOVED Requirements

### Requirement: The booted system's user lingers and the runner's unit starts from boot

**Reason**: The box runs no runner, so no runner's unit starts (a-host-has-no-runner).

**Migration**: The booted system's user lingers and the set's units start from boot: `flume-host.service` and `sluice.service`.
