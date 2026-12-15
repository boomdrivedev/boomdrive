# Proposal

## Why

Rollway runs on each host as a command line, with its own copy of the drive's store, and each planning run is a flume kind on a host (rollway-runs-on-hosts-and-in-the-cloud-and-never-in-ci). The set is how a host takes the family's tools, each at a release tag (boomdrive-is-the-familys-distribution, the-flakes-set-is-each-tool-at-a-release-tag), and the set holds no Rollway today: no host that the set's modules or its install set up has a `rollway`. So Rollway joins the set as each of its tools did, by its own flake at a release, by a switch of its own, and in the one install.

## What Changes

- **Rollway joins the set.** `flake.nix` names Rollway's flake by the release tag that GitHub marks latest, following the set's `nixpkgs` and `rust-overlay`, and the lock locks that tag. The set gives `rollway`, Rollway's flake's own package, unchanged, as boom's is: Rollway's flake fetches each git crate by the hash it holds, so the set evaluates against no store with no hashes file of its own.
- **Rollway has a switch of its own.** `services.boomdrive.rollway.enable` is on by default where the set's switch is, a host's own value winning, with the set's switch or without. `services.boomdrive.rollway.package` installs the set's `rollway` in the system profile by default; a host's own replaces it, and `null` installs none. Rollway starts no service and runs nothing at activation.
- **Rollway's version and range.** `lib.versions` and Flume's `[set]` name Rollway beside the other tools, its version the tag the lock pins, and `nix/tool-requirements.nix` names its range, from the pinned version to below the next breaking release. Each release's `versions.json` names it.
- **The one install adds Rollway.** `install.sh` adds the set's `rollway` with flume, sluice, herdr and its plugins and git, in its one `nix profile add`, and says so before it asks. `install.sh --uninstall` takes Rollway out with the set's other elements. The proposed version `the-one-install-is-a-script-that-adds-the-set-from-the-flake@cc8069611425` names Rollway in what the script adds.
- **The cache and the boot.** The cache's workflow builds and pushes `rollway` with every other package, by its list of the flake's packages. The booted system answers `rollway --version`, which names the revision of Rollway's tag.
- **The words.** The README, `CLAUDE.md` and `flake.nix`'s description name Rollway in the set.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `family-packages`: the set gives `rollway`, Rollway's flake's own package at its release tag, and `lib.versions`, the ranges and `versions.json` name Rollway.
- `service-modules`: the modules install Rollway by its own switch, replaceable or dropped, with the set's switch or without.
- `install`: the install adds the set's `rollway`, and the uninstall takes it out.
- `binary-cache`: the cache's workflow builds and pushes `rollway` with the set's other packages.
- `booted-system`: Rollway answers in the booted system, by its revision.

## Impact

- `flake.nix` and `flake.lock`: the input `rollway`, the package, and the description.
- `nix/modules/apps.nix`: Rollway's switch and package, beside Rex's and worktrunk's.
- `nix/tool-requirements.nix` and `nix/boot.nix`.
- `nix/tests`: `typecheck.nix`, `outputs.nix`, `tags.nix`, `packages.nix`, `versions.nix`, `workflow.nix`, `boot.nix` and `apps.nix`.
- `install.sh`, `check-install.sh` and `install-cases/profiles/release.json`.
- `README.md` and `CLAUDE.md`: Rollway in the set.
- Rollway's code does not change, and neither does the runner's. The set gives none of Rollway's plugins.
