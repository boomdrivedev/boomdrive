# Proposal

## Why

A host has no runner (`a-host-has-no-runner`): `flume host attach` attaches the host, each tool syncs its own store, and `flume host` holds the host's socket. A host that runs crew takes the `boomdrive-crew` flake, which adds crew, recutils, the runner, crit, portless and Pending You, and the set carries none of them (`a-host-that-runs-crew-takes-the-boomdrive-crew-flake`). Today the set still runs the runner as a service, re-exports crew, and installs crew's companions and portless. So a host that the cloud plans for gets crew's parts and the runner. This is step 6 of the cloud's wave 1, B1 in boomdrive-cloud's `design/roadmap.md`. It rests on F2 and F3, and C8 needs it.

## What Changes

- **BREAKING** The modules run no runner. `services.boomdrive.package`, `accounts`, `settings`, `logFile`, `dataDir` and `cloneDirs` go, with the runner's launchd agent and systemd user unit, its file and that file's link, and the signed copy of the runner. A host that sets one of them fails evaluation, since the option no longer exists. Each drive's stream, the crew table and a drive's cloud id go with `accounts`.
- **BREAKING** `services.boomdrive.enable` is the set's switch. It runs no runner. By default it turns on Flume's module, whose service runs `flume host`, sluice's module with its daemon, timber's module, and each switch of the Boomdrive module's own. On NixOS, the set's user lingers, so the units of `flume host` and of sluice's daemon start at boot. Each "with the runner" in the modules becomes "with the set's switch": the check caches, Flume's and sluice's telemetry, Claude Code's telemetry document, and the install of the set's plugins into Claude Code's homes.
- **BREAKING** The set holds no crew: no `crew` input, package or module, no crew plugin in the marketplace, no crew source given to Flume, and none of crew's drives or kept repositories.
- **BREAKING** The set holds none of crew's companions and no portless. Pending You, Plannotator and plannotator-tui go, with their herdr plugins, Pending You's folder, its sign-in command, its MCP server and its wake mod, and portless goes with its package and switch.
- On nix-darwin, the `flume-host` agent runs a copy of flume that the host's own identity signs, by the activation's step that signed the runner's copy (`on-macos-flume-hosts-service-runs-a-signed-copy`).
- The service manager ticks each inbox that millpond's host configuration names, once a minute, in a job of the set's: a launchd agent on nix-darwin, a systemd user timer on NixOS (`the-service-manager-ticks-millpond`). The runner's `inboxes` go.
- The launcher is the set's own, with the entry `Default stream`, since no drive is left to make an entry for. A host makes its own entries with the launcher's override.
- The flake's `default` package is flume. The runner's package stays an output of the flake, built from this tree for crew's flake to take. No module installs it, and the install does not add it.
- **BREAKING** `install.sh` adds flume, sluice, herdr, the set's herdr plugins and git. It adds no runner and no crew. Given no attach command, it names `flume host attach`, and for a host that runs crew it names crew's flake. It finds the set by the profile's elements, and finds a host that Nix sets up by flume's file, since no runner gives either.
- The boot proves that `flume host`'s unit and sluice's daemon start at boot and stay up, with no runner and no crew on the box.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `service-modules`: the runner's service, its file, options and signed copy go, with crew's parts, crew's companions and portless. `services.boomdrive.enable` becomes the set's switch, and the set's user lingers under it on NixOS. The signed copy is flume host's. The service manager ticks millpond. The launcher is the set's own.
- `family-packages`: the flake's packages, its lock, its marketplace, its herdr plugins and its versions name no crew, no companion and no portless. `default` is flume, and the runner's package is no package that the set installs.
- `install`: the install adds the set with no runner and no crew, and names crew's flake for a host that runs crew. It finds the set by the profile and a Nix-managed host by flume's file. Its uninstall still takes out the runner and crew that an earlier install added.
- `booted-system`: the boot's box runs no runner and no crew, and its user's units of `flume host` and sluice's daemon start at boot. The tools that answer are the set's.
- `binary-cache`: the workflow's packages are the flake's new list, and the launcher is the flake's own.
- `way-in`: the shell holds the set's tools, with no runner, crew, companions or portless.

## Impact

- **Code**: `flake.nix`, `flake.lock`, `nix/modules/` (options, tools, apps, darwin, nixos, millpond, sessions, collector, caches, claude-code, activate.sh), and the removal of `accounts.nix`, `drives.nix`, `clones.nix`, `clone-dir.nix`, `data-dir.nix`, `view-dir.nix`, `kept.nix`, `crew-drives.nix`, `sources.nix`, `companions.nix`, `pendingyou-folder.nix` and `plugin-dirs.sh`. In `nix/packages/`, the companions' and portless's recipes go. `nix/least-versions.nix`, `nix/boot.nix`, `nix/shell.nix`, `nix/tests/`, `install.sh`, `install-cases/`, `README.md`, `CLAUDE.md` and `openspec/config.yaml` change.
- **Not changed**: the runner's crates, `protocol/`, and the runner's specs: running, configuration, clones, views, commands, status, setup, the control planes, the runner's protocol, work into Flume, forge tokens, previews, the terminal relay and tool records. The runner stays in this tree for crew's flake. Its retirement is a later change.
- **Hosts**: a host that ran the runner or crew through the set takes crew's flake, `boomdrive-crew`. crew's flake keeps its pin of Boomdrive at the last release that carries the runner, until crew's own change takes the runner, crew's companions and portless into `boomdrive-crew`. The commit that removes them names each host's move in its `Host-move:` footers (`a-release-that-changes-a-kept-field-names-the-hosts-move-in-its-notes`).
- **Dependencies**: the `crew`, `pendingyou`, `llm-agents`, `herdr-pendingyou`, `herdr-annotate` and `portless` inputs leave the flake and its lock.
