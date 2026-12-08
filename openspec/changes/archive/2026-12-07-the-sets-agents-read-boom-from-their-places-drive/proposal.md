# Proposal

## Why

boom takes its drive from `--drive`, else `BOOM_DRIVE`, else `local` (`boom-takes-its-drive-from-drive-boom-drive-or-local`), and a place's drive is the one its launch names (`a-places-drive-is-the-one-its-launch-names`). On a host the set configures, no layer of Flume's settings names `BOOM_DRIVE`, so each agent Flume starts for a place of an attached drive runs boom, and boom's plugin's hooks, against `boom_local`: it reads the wrong drive's claims and writes its records into the wrong drive's store. Flume now sets each variable that a host's agent settings name in `drive_variables` to the place's drive (`an-agents-settings-give-it-its-places-drive`), and the set knows that boom reads `BOOM_DRIVE`, so the set gives it (`the-module-gives-each-tool-the-settings-the-set-knows`).

## What Changes

- **The set takes a Flume that reads `drive_variables`.** `flake.nix` names Flume's newest release tag whose settings read `drive_variables`, the lock locks it, and `nix/least-versions.nix` raises Flume's least version to that release.
- **The set gives Flume's agents `BOOM_DRIVE`.** Wherever boom's switch, `services.boom.enable`, is on, with the set's switch or without, the modules set `services.flume.settings.agents.drive_variables` to `[ "BOOM_DRIVE" ]` by default. Flume's own module writes it into `[agents]` of Flume's file, the table for every agent on the host, so each agent Flume starts has `BOOM_DRIVE` set to its place's drive, `local` for a place of `local`.
- **A host's own list wins whole.** A host that sets `services.flume.settings.agents.drive_variables` replaces the set's list, `[ ]` giving none. Every other key of the host's `agents` table stays beside it.
- **Without boom, nothing.** Where boom's switch is off, the modules give no key of Flume's `agents`.
- **boom's least version is the first release that reads `BOOM_DRIVE`.** `nix/least-versions.nix` raises boom's least version to `0.31.0`, since the set now relies on it.
- **The words.** The README's **Installing with nix** and `CLAUDE.md` say that, with boom on, each agent Flume starts reads and writes boom's records of its place's drive.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `service-modules`: where boom is turned on, the modules name `BOOM_DRIVE` among the drive variables of Flume's agents, a host's own list winning whole, and the README says so.

## Impact

- `flake.nix` and `flake.lock`: Flume's input moves to its newest release that reads `drive_variables`.
- `nix/least-versions.nix`: Flume's and boom's least versions.
- `nix/modules/drive-variables.nix`, new, imported by `nix/modules/darwin.nix` and `nix/modules/nixos.nix` beside `collector.nix`.
- `nix/tests`: a new `drive-variables.nix`, listed in `default.nix`.
- `README.md` and `CLAUDE.md`: the agents' drive variable.
- Boom: the decision `flumes-agents-take-booms-drive-variable-where-boom-is-on`, proposed with this change's design.
- Hosts: a host whose Flume account's `env` gives `BOOM_DRIVE` has each stage refused by Flume, which names the variable, the account and the layer, until the host drops it from the account or sets its own `drive_variables`. The release's notes name that move.
- The runner's code, the cache's workflow, the boot and the site do not change.
