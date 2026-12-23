# Proposal

## Why

One yes in the console sets up a follow of another drive's releases, and the host that runs the drive's sources then records new settings with a source that names the follow (`a-drive-follows-releases-by-one-choice-and-one-yes@46f567924b04`, step 3). flume host does that recording from v0.57.0, but only for each drive that `[host] sources` of its managed configuration names, through the inbox that `[host] inbox` names. No configurer writes either key today, so no host records a follow. The set knows which drives each host ticks millpond for, so it writes both keys. The set pins flume v0.55.0, which reads neither key, so the set takes flume's newest release, v0.57.1, in the same change.

## What Changes

- Wherever Flume is on and the modules tick a drive's millpond, they give Flume's managed configuration `[host] inbox = "millpond"` and `[host] sources`, the drives that `services.boomdrive.millpond.drives` names, in its order. A host that ticks no drive's millpond gets neither key. Each is a default, so a host's own value wins whole.
- The set takes flume v0.57.1. Its package names no version from v0.56.0 on and gives `withVersion`, so the set's `flume` is Flume's own package `withVersion` the tag its lock pins, with `bin/flume.version` beside the binary (`a-tool-reads-its-version-from-the-package-that-installed-it`).
- On nix-darwin, the activation that signs flume host's copy keeps `flume.version` beside the copy, the same bytes as the package's, so the copy gives the version it was installed at.
- Flume's Claude Code plugin names no version from v0.56.0 on, so the marketplace lists it at the set's Flume's version, as it lists worktrunk's.
- Rex moves with Flume's pin, from `0.1.0-preview.14` to the stable release `1.0.1`.
- Flume's range in `nix/tool-requirements.nix` becomes `>=0.57.0, <0.58.0`, and Rex's `>=1.0.1, <2.0.0`.
- The boot's answer of flume holds the revision of Flume's tag, since flume's `--version` names its revision and its build and no version, and its stand-in for Claude Code is built from Flume's own package, which compiles it.
- The runner reads Flume's version from flume host's answer to its hello, as flume reads sluice's from sluice host's, in place of the first line of `flume --version`, which from v0.56.0 names no version. Without it, the runner takes every Flume from v0.56.0 as older than the least it launches with, and a host that runs crew stops launching crew's work at the first set that carries v0.57.1.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `service-modules`: the modules give Flume's `[host] inbox` and `[host] sources` for each drive whose millpond the host ticks, and the signed copy keeps `flume.version` beside it.
- `family-packages`: the set's Flume is Flume's own package at the pin's tag by `withVersion`; Flume's Claude Code plugin names no version; Rex is the stable `1.0.1` that Flume's tree locks; the runner's tests read the set's Flume's version beside its binary and from its flume host.
- `booted-system`: flume's answer is its tag's revision, and the stand-in is built from Flume's own package.
- `work-into-flume`: the runner reads Flume's version from flume host's hello for the least it launches with.

## Impact

- `flake.nix` and `flake.lock`: the inputs `flume` at `v0.57.1` and `rex` at `https://pkgs.superlogical.com/rex/nix/stable/1.0.1.tar.gz`; `packagesOf`'s `flume` by `withVersion`; the boot given Flume's own package.
- `nix/modules/millpond.nix`: Flume's `[host] inbox` and `[host] sources`.
- `nix/modules/activate.sh`: `sign` keeps `flume.version` beside the copy.
- `nix/packages/claude-plugins.nix`: Flume's plugin named by no version.
- `nix/boot.nix` and `nix/boot-stand-in.nix`: flume's answer and the stand-in's package.
- `nix/tool-requirements.nix`: the ranges of flume and Rex.
- `crates/boomdrive/src/flume_host.rs`, `flume.rs`, `carry.rs` and `run.rs`: the least Flume read from flume host's hello; `crates/boomdrive/tests/`: the cases of the least and the set's Flume's version.
- `nix/tests/`: the cases of each of the above.
- `README.md` and `CLAUDE.md`: the inbox and sources, the version file of the signed copy, and Rex's release.
- Other tools: none changes. flume v0.57.0 reads the two keys and records the source `headwater-follows` with `millpond settings`, which the set's millpond v0.2.0 takes. headwater's reading of the source is headwater's own change.
- Hosts: a host that ticks a drive's millpond records each standing follow of that drive at flume host's next connection after the switch. No step is taken by hand: flume v0.56.0 and v0.57.x keep v0.55.0's state.
- The cloud: flume from v0.56.0 writes version 5 of its store, which boomdrive-cloud's main speaks since 6f9a0aaa0. A host takes the set's release only once its cloud runs that commit (`a-host-takes-a-release-only-once-its-cloud-speaks-its-versions`).
