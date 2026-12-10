# Proposal

## Why

millpond v0.2.0 keeps each drive's inbox in its store for the drive, which a command names by `--drive`, else `MILLPOND_DRIVE`, else `local` (millpond's change millpond-keeps-each-drives-inbox-in-its-store). Its host configuration names no inbox, and it refuses a file that names `inbox`. `millpond tick` takes `--drive` and no longer takes `--inbox`, `--branch` or `--json`. millpond's own migration plan asks each host to "remove `[[inbox]]` from millpond's configuration, and name each drive to the service manager's tick", and leaves the service manager's tick of each drive to boomdrive (`the-service-manager-ticks-millpond`).

The set takes millpond v0.2.0, with boom v0.39.0 and timber v0.12.0, so that every tool in it speaks the store versions that the production cloud pins (`a-host-takes-a-release-only-once-its-cloud-speaks-its-versions`). The set's millpond module writes `[[inbox]]` from `services.boomdrive.millpond.settings.inbox` and ticks `millpond tick --inbox <name> --json`, which v0.2.0 refuses, so the module moves to drives in the same change.

## What Changes

- **The pins.** `flake.nix` names boom at `v0.39.0`, timber at `v0.12.0` and millpond at `v0.2.0`, and the lock moves those three nodes alone. `nix/packages/millpond-git-crates.nix` holds millpond's git crates at its new `Cargo.lock`: weir at 76604699 and LiveStore's crates at fc59ceea.
- **The least versions.** `nix/least-versions.nix` names boom 0.38.0, timber 0.12.0 and millpond 0.2.0: the oldest release of each whose store version 1 is the one the cloud speaks, and for millpond the first that ticks a drive.
- **millpond's module names drives.** `services.boomdrive.millpond.drives`, a list of drive ids, names each drive the service manager ticks, in order, by `millpond tick --drive <drive>`. `services.boomdrive.millpond.settings` names no inbox; a host's `settings.inbox` fails evaluation, naming the move to `drives`. A drive named twice fails evaluation.
- **The configuration and the tick where a drive is named.** The modules render and link millpond's host configuration, and declare the job `boomdrive-millpond-tick`, where a drive is named, as they did where an inbox was.
- **The tick's words.** A refused tick is said in one line naming the drive and millpond's words.
- **timber's answer in the boot.** timber v0.12.0's `--version` names its revision and its build, and no release, so the booted system's answer of timber holds the revision of timber's tag, as millpond's does.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `service-modules`: millpond's module names the drives the service manager ticks, `millpond tick --drive <drive>`, renders a host configuration with no inbox, and fails evaluation on an inbox in its settings.
- `booted-system`: timber's answer holds the revision of its tag.

## Impact

- `flake.nix`, `flake.lock`, `nix/least-versions.nix` and `nix/packages/millpond-git-crates.nix`.
- `nix/modules/millpond.nix`, `nix/modules/millpond-tick.sh`, and the comments of `nix/modules/darwin.nix` and `nix/modules/nixos.nix`.
- `nix/boot.nix`, and `nix/tests`: `millpond.nix`, `millpond-tick.sh`, `headwater.nix`, `interval.nix`, `activate.sh` and `boot.nix`.
- `README.md` and `CLAUDE.md`: the tick of each drive.
- A host that named inboxes moves by hand: it removes `services.boomdrive.millpond.settings.inbox`, names each drive in `services.boomdrive.millpond.drives`, and records each drive's settings once with `millpond settings --drive <drive> --set <the branch's .config/millpond.toml>`. Each drive's store starts empty; the inbox's branch stays in git as it was and is no longer read.
- The claim `the-service-manager-ticks-millpond` has a new version, `86b51d9868a6`, proposed, that names each drive the host names in place of each named inbox.
- The runner's code does not change. Its own tick of a configuration's `inboxes` still calls `millpond tick --inbox`, which millpond v0.2.0 refuses; crew's flake writes no `inboxes` for the runner, so no host runs that tick.
- crew: its test `runner-file.nix` names `services.boomdrive.millpond.settings.inbox`, which fails evaluation once crew's flake takes a set with this change, so crew names `services.boomdrive.millpond.drives` there in the change that moves its pin.
