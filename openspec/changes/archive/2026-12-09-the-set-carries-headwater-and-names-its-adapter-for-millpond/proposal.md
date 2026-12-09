# Proposal

## Why

A new release reaches every machine by the update path: headwater sees the release, a millpond rule launches the next repository's update through Flume, sluice lands it, and timber publishes the release (how-a-set-release-reaches-each-host). headwater's Boomdrive plugin is the one package for that path: millpond's adapter, the kind `headwater/bump`, and the default rules (headwaters-plugin-carries-the-whole-update-path-as-one-package). The set carries neither headwater nor its plugin today, so no host's millpond can run the adapter and no host's Flume can read the kind. The set is the family's distribution, and each tool of it comes at a release tag (the-flakes-set-is-each-tool-at-a-release-tag), so the set is where a host takes them.

## What Changes

- **headwater joins the set.** `flake.nix` names headwater's flake by its first release tag whose tree holds the kind `headwater/bump` in its Boomdrive plugin, following the set's `nixpkgs` and `rust-overlay`. The lock locks that tag. The set gives `headwater`, headwater's flake's package with its git crates fetched by hashes held here, as millpond's are, so the set still evaluates against no store.
- **headwater's plugin joins the set at headwater's version.** The set gives `headwater-boomdrive-plugin`: headwater's flake's own package of the plugin where the tag's flake gives one, and otherwise `plugins/boomdrive` of headwater's source at the tag, copied whole at headwater's version, as a tool's herdr plugin is copied.
- **headwater has a switch of its own.** `services.boomdrive.headwater.enable` is on by default where the set's switch is, a host's own value winning, with the set's switch or without. `services.boomdrive.headwater.package` installs the set's headwater by default; a host's own replaces it, and `null` installs none. `services.boomdrive.headwater.plugin` is the set's plugin by default, only beside the set's own headwater; a host's own replaces it, and `null` gives none.
- **millpond's module names the plugin's adapter.** Where headwater is on with a plugin, `services.boomdrive.millpond.settings.declarations` holds the plugin's `adapter.toml` by default, so millpond's host configuration declares headwater's adapter. A host's own list replaces the default whole.
- **The tick finds the adapter's program.** The job `boomdrive-millpond-tick` runs with the system profile's programs first on its `PATH`, so millpond starts the adapter's `headwater capture` from the headwater the host installs.
- **Flume reads the plugin's kinds.** Where headwater is on with a plugin, the modules give Flume's module the source `headwater`, `services.flume.sources.headwater.kinds_dir` the plugin's kinds folder, a host's own value winning. So Flume resolves `headwater/bump@<version>` from the set's plugin. The set locks no kind: a repository or a person locks it, as the act of trust (nothing-from-outside-runs-unlocked).
- **headwater's version and least version.** `lib.versions` names headwater beside the other tools, and `nix/least-versions.nix` names headwater's least version, the pinned release's.
- **The boot and the words.** The booted system answers `headwater --version`. The README's **Installing with nix** and `CLAUDE.md` name headwater, its plugin and its switch.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `family-packages`: the set gives `headwater` and `headwater-boomdrive-plugin`, headwater named by its release tag, its git crates by hash, its plugin at its version, and `lib.versions` names headwater.
- `service-modules`: the modules install headwater and its plugin by headwater's own switch, name the plugin's adapter in millpond's declarations, declare the plugin's kinds to Flume as the source `headwater`, and run the tick with the system profile's programs on its `PATH`.
- `binary-cache`: the cache's workflow builds and pushes `headwater` and `headwater-boomdrive-plugin` with the set's other packages.
- `booted-system`: headwater answers in the booted system.

## Impact

- `flake.nix` and `flake.lock`: the input `headwater`, the two packages, and the description.
- `nix/packages`: a recipe for a tool's package with its git crates by hash, shared by millpond and headwater; `headwater-git-crates.nix`; the plugin's copy where headwater's flake gives none.
- `nix/modules`: `millpond.nix` (declarations' default, the tick's `PATH`), a headwater switch with its package and plugin, and Flume's source `headwater`.
- `nix/least-versions.nix` and `nix/boot.nix`.
- `nix/tests`: `typecheck.nix`, `outputs.nix`, `tags.nix`, `packages.nix`, `versions.nix`, `workflow.nix`, `boot.nix`, `millpond.nix`, `apps.nix`, and a new `headwater.nix` with `default.nix`.
- `README.md` and `CLAUDE.md`: headwater in the set.
- headwater: the set waits on headwater's release that carries the kind `headwater/bump` (the change headwaters-plugin-carries-the-bump-kind in headwater).
- The runner's code does not change.
