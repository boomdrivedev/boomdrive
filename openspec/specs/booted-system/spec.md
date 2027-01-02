# booted-system Specification

## Purpose
The flake's boot of a NixOS system with the module on `aarch64-linux`, emulated on GitHub's arm runner, in which the service's user lingers, the runner's user unit starts and each tool of the set answers, run by the workflow `cache`, whose check no machine's deployer reads (record 0020 as amended on 2026-11-14; `the-persons-machines-take-beta-and-other-peoples-take-stable`).

## Requirements

### Requirement: The flake gives the boot on aarch64-linux alone

The flake SHALL give `checks.aarch64-linux.boot`, and beside it `checks.aarch64-linux.user-part`, the guest in which a user with no root puts their part of the set in place, moves it on and takes it back. Each is a NixOS test made with the flake's own nixpkgs for `aarch64-linux`, and the flake SHALL give no check for another system (record 0020 as amended on 2026-11-14). No workflow runs `user-part`.

#### Scenario: The boot's check

- **WHEN** the flake's checks are evaluated
- **THEN** `checks` gives `aarch64-linux` alone, holding `boot` and `user-part` alone, whose derivations evaluate

#### Scenario: Never on x86_64-linux

- **WHEN** the flake's checks are evaluated
- **THEN** they give nothing for `x86_64-linux` or `aarch64-darwin`

### Requirement: The boot's machine is a box that takes no work

The boot SHALL have one machine, `box`, of `aarch64-linux`. On it the set's switch, `services.boomdrive.enable`, SHALL be on for the normal user `alice`. The machine SHALL run no runner and no crew (a-host-has-no-runner, a-host-that-runs-crew-takes-the-boomdrive-crew-flake), and its system profile SHALL hold git, the host's own (core.44).

#### Scenario: The boot's system

- **WHEN** the boot's machine is evaluated
- **THEN** it is of `aarch64-linux`, with `services.boomdrive.enable`, `services.boomdrive.user = "alice"`, `alice` a normal user who lingers, no `services.crew` declared, no `boomdrive` or `crew` in the system profile, and git in the system profile

### Requirement: The boot needs no KVM and waits as long as an emulated boot takes

The boot SHALL require the build feature `nixos-test` alone, so that it builds where the machine has no `/dev/kvm` and QEMU emulates the guest. Its machine SHALL have 4 cores and 4096 MiB. Each wait of its script SHALL be allowed 30 minutes, and the whole test 90 minutes (record 0020 as amended on 2026-11-14).

#### Scenario: Emulated where there is no KVM

- **WHEN** the boot is evaluated
- **THEN** its required features are `nixos-test` alone, and its machine has 4 cores and 4096 MiB

#### Scenario: Its waits

- **WHEN** the boot is evaluated
- **THEN** its global timeout is 5400 seconds, and each wait of its script names a timeout of 30 minutes

### Requirement: Each tool of the set answers in the booted system

The boot's script SHALL run, as `alice` by a login shell, each tool of the set the modules install on the machine, by its program's name. Each tool but Rex SHALL be run with `--version`, and Rex as `rex version`, its own answer of its version. sluice and timber, each the file of its release, SHALL then print the `<tool>.version` beside their program. The script SHALL fail where a command fails, or where its answer does not hold the version of the flake's `aarch64-linux` package of that tool.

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

#### Scenario: timber's answer is the version beside it

- **WHEN** the booted system's timber is asked `timber --version`, and then for the `timber.version` beside its program
- **THEN** the first runs, and the answer holds the version of the set's timber, since the file of a release names the revision its merge checks ran on, which is not the tag's

#### Scenario: Rollway's answer is its revision

- **WHEN** the booted system's Rollway is asked `rollway --version`
- **THEN** its answer holds the revision of Rollway's tag the set names, since Rollway's `--version` names the revision it was built from and its build, and no release

#### Scenario: sluice's answer is the version beside it

- **WHEN** the booted system's sluice is asked `sluice --version`, and then for the `sluice.version` beside its program
- **THEN** the first runs, and the answer holds the version of the set's sluice, since the file of a release names the revision its merge checks ran on, which is not the tag's

#### Scenario: headwater's answer is its revision

- **WHEN** the booted system's headwater is asked `headwater --version`
- **THEN** its answer holds the revision of headwater's tag the set names, since headwater's `--version` names the revision it was built from and its build, and no release

### Requirement: The workflow boots the commit of each run

The workflow `cache` SHALL have the job `boot`, named `boot (aarch64-linux)`, on `ubuntu-24.04-arm` and no other runner, which at every run of the workflow that builds a release or a dispatched ref builds `.#checks.aarch64-linux.boot`, printing its log. No machine's deployer SHALL read its check, and no job SHALL wait on it: each machine takes the version that its channel names, and nothing of the boot (the-persons-machines-take-beta-and-other-peoples-take-stable).

#### Scenario: The boot's job

- **WHEN** the workflow is read
- **THEN** its job `boot` is named `boot (aarch64-linux)`, runs on `ubuntu-24.04-arm`, needs the job `release` alone and runs where it gives a ref, has no other `if` and no matrix, sets up the family's cache with `skipPush: true`, and runs `nix build --no-link --print-build-logs .#checks.aarch64-linux.boot`

#### Scenario: The boot never on x86_64-linux

- **WHEN** the workflow is read
- **THEN** the job `boot` names no system but `aarch64-linux` and no runner but `ubuntu-24.04-arm`

#### Scenario: Nothing waits on the boot

- **WHEN** the workflow is read
- **THEN** no job names `boot` in its `needs`, and the job `boot` gives no `outputs`

### Requirement: The boot reads no token and pushes nothing

The job `boot` SHALL substitute what the family's cache holds, build the rest, and wait on no job but `release`, which names what is built. It SHALL be given no environment and no secret but GitHub's own `GITHUB_TOKEN`, which install-nix-action takes to fetch the flake's inputs, and no token of the cache's. It SHALL push nothing (core.4, core.47).

#### Scenario: No token for the boot

- **WHEN** the workflow is read
- **THEN** the job `boot` names no `environment`, no `secrets.` but the `GITHUB_TOKEN` install-nix-action takes, no `CACHIX_AUTH_TOKEN`, no `op://` and no `cachix push`

### Requirement: The box's host user logs in by zsh under NixOS's own startup files

On the boot's machine, `alice`'s login shell SHALL be zsh, with zsh on for the system, so its startup files are NixOS's own, `/etc/zshenv` among them, which sets the system's environment. The boot SHALL add no line to them (`the-boot-starts-a-place-before-a-set-reaches-a-box`).

#### Scenario: alice's login shell

- **WHEN** the boot's machine is evaluated
- **THEN** `alice`'s shell is zsh, `programs.zsh.enable` holds, `/etc/zshenv` is NixOS's own, sourcing the system's environment, and the machine sets none of zsh's own init options

### Requirement: The box's Flume has one account whose program is the stand-in

The boot's Flume SHALL have the host's pool alone, of one account whose program is `claude` and whose `env` gives `CLAUDE_CONFIG_DIR`, a folder of `alice`'s home, and `PATH`, led by the stand-in's wrapper's `bin` before the login environment's. Its multiplexer SHALL be herdr. The account SHALL name no other variable, and no credential (`no-credential-in-the-repository`).

#### Scenario: The host's pool

- **WHEN** the boot's machine is evaluated
- **THEN** Flume's settings name `host.pool`, `host.multiplexer = "herdr"` and that one pool, which holds one account, its `program` `claude` and its `env` exactly `CLAUDE_CONFIG_DIR` under `~` and `PATH` as `<the wrapper>/bin:$PATH`

### Requirement: The stand-in is a Nix wrapper of Flume's stand-in for Claude Code

The account's program SHALL be a Nix wrapper of Flume's stand-in for Claude Code, as nixpkgs wraps Claude Code on Linux: `bin/claude` running `bin/.claude-wrapped` beside it. The stand-in SHALL be built from Flume's flake's own package, of the set's Flume's source, which names no version, with Flume's feature `tools`. The wrapper SHALL be no package of the flake.

#### Scenario: The wrapper

- **WHEN** the boot's machine is evaluated
- **THEN** the wrapper's `bin/claude` is nixpkgs' wrapper of `bin/.claude-wrapped`, which is the stand-in built from Flume's flake's own `aarch64-linux` package, of the source of the flake's `aarch64-linux` Flume, with `--features tools` and the binary `flume-stand-in`, and neither the wrapper nor the stand-in is among the flake's packages

#### Scenario: The stand-in's acts

- **WHEN** the wrapper is evaluated
- **THEN** it sets `STAND_IN_SCRIPT` to a file of one run whose acts write a file in the place and commit it, and sets no variable named for a token, key or credential

### Requirement: alice's own claude is another program

`alice`'s own profile SHALL hold a `claude` that is neither the stand-in's wrapper nor of the set, which her login environment finds on its `PATH`, as an account shim does on a host. Before the launch, the boot's script SHALL find that `alice`'s login shell resolves `claude` to it, and fail otherwise.

#### Scenario: The other claude

- **WHEN** the boot's machine is evaluated
- **THEN** `users.users.alice.packages` holds one package with a `bin/claude`, which is not the stand-in's wrapper, and is none of the flake's packages

#### Scenario: Found first by alice

- **WHEN** the boot's script is read
- **THEN** after the last tool's answer and before the launch, it runs `command -v claude` as `alice` by a login shell, and fails where the answer is not the other `claude`

### Requirement: The box keeps one repository of its own

The boot's script SHALL make, as `alice`, one repository on `main` under her home, its `origin` a bare repository beside it on the box, and its one commit holding `.config/flume.toml` that binds the place profile `git-worktree` and nothing else. It SHALL name no forge and no cloud (`the-boot-starts-a-place-before-a-set-reaches-a-box`).

#### Scenario: The boot's repository

- **WHEN** the boot's script is read
- **THEN** after the last tool's answer it runs, as `alice` by a login shell, the boot's making of the repository, whose `origin` is a path on the box and whose binding names `place = "git-worktree"` alone

### Requirement: The boot launches one place of a kind with one stage

After the repository is made and Flume's resident, `flume-host.service`, is active in `alice`'s manager, the script SHALL launch, as `alice` in the repository, one place of the kind the launch carries by `--kinds`, on the base `main`. The kind SHALL have one stage, `work`, of one agent and the deliverable `commits`, and SHALL not land.

#### Scenario: The launch

- **WHEN** the boot's script is read
- **THEN** it waits for `flume-host.service` active in `alice`'s manager, with the timeout `wait`, then runs `flume launch` as `alice` by a login shell in the repository, naming the kind `boot`, the name `first`, the base `main` and the boot's kinds file

#### Scenario: The kind

- **WHEN** the boot's declaration of kinds is evaluated
- **THEN** its kinds file declares the kind `boot` alone, of version 1, with `lands = false` and one stage `work`, whose prompt is a file beside it, whose deliverables are `commits` alone and whose agents are one

### Requirement: The boot passes only once its place's stage ends delivered at its first start

The script SHALL read `flume --json status` as `alice` until the place `boot--first`'s stage `work` ends, or `wait` passes. It SHALL pass only where the stage's state is `delivered` and its starts are 1. Otherwise it SHALL fail, naming the stage as status gives it (`the-boot-starts-a-place-before-a-set-reaches-a-box`).

#### Scenario: Delivered at its first start

- **WHEN** the boot's script is read
- **THEN** after the launch it reads `flume --json status` as `alice` by a login shell, with the timeout `wait`, until the stage `work` of the place `boot--first` is `delivered` or one of its other ends, and passes on to the last checks of the set's units only where it is `delivered` with `starts` 1

#### Scenario: A boot that fails names the stage

- **WHEN** the boot's script is read
- **THEN** where the stage ends other than `delivered` at its first start, or `wait` passes before it ends, the script raises an exception holding the stage as `flume --json status` gives it, or the place's whole status where no such stage is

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
