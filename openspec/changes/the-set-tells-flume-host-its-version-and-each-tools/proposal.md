# Proposal

## Why

Each machine tells the cloud, on each connection, the Boomdrive set's version that it runs and each tool's version, and Machines shows the set's version (`each-machine-tells-the-cloud-its-sets-version-and-each-tools@66347c153638`). flume host tells it, and a machine reads the versions with no network, but nothing on a machine holds them: the set's modules give Flume no version, and Flume's configuration has no place for one. boomdrive-design ruled the interface on 2026-12-11, for this change and for Flume's change `flume-host-tells-the-cloud-its-sets-and-tools-versions-on-each-connection`: the set gives flume host its versions through Flume's own managed configuration, `[host.set]`, and fills it from the set's own release version and the version of each tool package it carries, computed at build, not typed by hand.

## What Changes

- **The set gives Flume its versions.** Wherever the modules install Flume, with the set's switch or without, they set `services.flume.settings.host.set`. Flume's own module writes it into Flume's managed file as `[host.set]`: `version`, the set's release tag, such as `v0.55.9`, and `[host.set.tools]`, one key for each tool the set carries, each that tool's version, such as `boom = "0.39.0"`.
- **The versions come from the tree.** The set's version is `v` and the workspace version of `Cargo.toml`, which `set-version.sh` writes into each release commit, so a host on a release's tag gives that tag, and one on `main` gives `v0.0.0`. Each tool's version is the version of the set's package of that tool for the host's system, as the flake's `lib.versions` gives it, from one expression that both read.
- **Without Flume, nothing.** Where Flume's module is off, the modules give no `[host.set]`.
- **A host does not restate them.** The versions are given at the modules' normal priority. A host's other keys of `[host]` stay beside `set`. A host's own value that differs from the set's fails evaluation, and a host's `lib.mkForce` wins.
- **The words.** The README's **Installing with nix** and `CLAUDE.md` say that the set gives Flume its version and each tool's version in `[host.set]`, and that flume host tells them to the cloud.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `service-modules`: wherever the modules install Flume, they give Flume's configuration `[host.set]`, the set's release tag and each tool's version that the set carries, computed from the tree, and the README says so.

## Impact

- `nix/versions.nix`, new: each tool's version in the set and its least version for a system, which `flake.nix`'s `lib.versions` and the new module both read.
- `nix/modules/host-set.nix`, new, imported by `nix/modules/darwin.nix` and `nix/modules/nixos.nix` beside `./drive-variables.nix`.
- `nix/tests`: a new `host-set.nix`, listed in `default.nix`.
- `README.md`, `CLAUDE.md` and `openspec/config.yaml`'s `context`: the set's versions in Flume's configuration.
- Boom: the decision `the-set-gives-flume-its-versions-in-host-set`, proposed with this change's design from boomdrive-design's ruling.
- Flume: the set keeps Flume `v0.51.4`, which reads `[host]` key by key and passes over `set`. Flume's change reads `[host.set]` and sends it by a new version of flume host's socket. Until the set takes that release, the file holds the versions and flume host sends none.
- A Mac that `install.sh` set up, with no module, holds no `[host.set]`, so its flume host tells flume's version alone (outcome 4 of the decision).
- The runner's code, `set-version.sh`, `install.sh`, the flake's inputs and lock, `nix/least-versions.nix`, the cache's workflow, the boot and the site do not change.
