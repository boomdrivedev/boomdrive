# Proposal

## Why

Each machine tells the cloud, on each connection, the Boomdrive set's version that it runs and each tool's version, and Machines shows the set's version (`each-machine-tells-the-cloud-its-sets-version-and-each-tools@66347c153638`). flume host tells it, and a machine reads the versions with no network, but nothing on a machine holds them: the set's modules give Flume no version. Flume's change `flume-host-tells-the-cloud-its-sets-and-tools-versions-on-each-connection` reads them from the managed layer's `[set]`, which the set writes through `services.flume.settings.set` (`flume-reads-the-sets-versions-from-its-managed-layers-set-table`). boomdrive-design ruled on 2026-12-11 that the set fills it from the set's own release version and the version of each tool package it carries, computed at build, not typed by hand, in the form that Flume's configuration takes.

## What Changes

- **The set gives Flume its versions.** Wherever the modules install Flume, with the set's switch or without, they set `services.flume.settings.set`. Flume's own module writes it into Flume's managed file as `[set]`: `version`, the set's version, such as `0.55.9` for the release `v0.55.9`, and `[set.tools]`, one key for each tool the set carries, each that tool's version, such as `boom = "0.39.0"`.
- **The versions come from the tree.** The set's version is the workspace version of `Cargo.toml`, which `set-version.sh` writes into each release commit, so a host on a release's tag gives that release's version, and one on `main` gives `0.0.0`. Each tool's version is the version of the set's package of that tool for the host's system, as the flake's `lib.versions` gives it, from one expression that both read.
- **In Flume's forms.** Each version starts with a digit and has no `v`, and each tool's name is lowercase, as Flume's `[set]` takes them. The cloud shows the set's version with its `v`.
- **Without Flume, nothing.** Where Flume's module is off, the modules give no `[set]`.
- **A host does not restate them.** The versions are given at the modules' normal priority. A host's own value that differs from the set's fails evaluation, and a host's `lib.mkForce` wins.
- **crew's command runs at a crew's drop.** A run of `crew _reported <label>` that a report asked for still runs when the partition's crew is dropped, unless the runner's halt is set, so `boomdrive run --once` runs crew's command after its report however late the partition's thread wakes. Its binary test, `one_control_pass`, failed the whole checks of this change under a loaded host, as the drop could begin before the thread took the run.
- **The words.** The README's **Installing with nix** and `CLAUDE.md` say that the set gives Flume its version and each tool's version in `[set]`, and that flume host tells them to the cloud.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `service-modules`: wherever the modules install Flume, they give Flume's configuration `[set]`, the set's version and each tool's version that the set carries, computed from the tree in Flume's forms, and the README says so.
- `crew-control-plane`: when a partition's crew is dropped, the run of crew's command that a report asked for still runs, unless the runner's halt is set.

## Impact

- `nix/versions.nix`, new: each tool's version in the set and its least version for a system, which `flake.nix`'s `lib.versions` and the new module both read.
- `nix/modules/set-versions.nix`, new, imported by `nix/modules/darwin.nix` and `nix/modules/nixos.nix` beside `./drive-variables.nix`.
- `nix/tests`: a new `set-versions.nix`, listed in `default.nix`, and `lib.nix`'s systems of the tools' own modules give Flume the same `[set]`.
- `README.md`, `CLAUDE.md` and `openspec/config.yaml`'s `context`: the set's versions in Flume's configuration.
- Boom: the set's side is the decision `flume-reads-the-sets-versions-from-its-managed-layers-set-table`, proposed with Flume's change, which binds boomdrive and flume. This change proposes no claim of its own.
- Flume: the set keeps Flume `v0.51.4`, which passes over a top-level table of its file that it does not know and refuses only `[roles]` (`crates/flume/src/host/config.rs` at `v0.51.4`), so it passes over `[set]`. Flume's change reads `[set]` and sends it by a new version of flume host's socket. Until the set takes that release, the file holds the versions and flume host sends none.
- A Mac that `install.sh` set up, with no module, holds no `[set]`, so its flume host tells flume's version alone (outcome 4 of `each-machine-tells-the-cloud-its-sets-version-and-each-tools`).
- `crates/boomdrive-crew/src/reported.rs`: a partition's thread takes the run asked for at the drop, unless the halt is set, and `crates/boomdrive-crew/tests/reported.rs` gives the case *A run asked for when the crew is dropped*.
- The runner's other code, `set-version.sh`, `install.sh`, the flake's inputs and lock, `nix/least-versions.nix`, the cache's workflow, the boot and the site do not change.
