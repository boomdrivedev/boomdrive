# Proposal

## Why

The cloud's planning launch runs Rollway's kind `rollway/plan` on a host of the drive, and the kind's command stages run `rollway planning walk` and `rollway planning propose` there (`rollway-the-familys-planning-tool`, `a-planning-run-plans-new-work-by-reasoning-and-changed-work-by-cheap-packets`). The set installs `rollway` on every host, but it gives Flume no source of Rollway's kinds. So no host resolves `rollway/plan@<version>`, and each host declines every planning launch that the broker offers (`a-launch-is-offered-only-to-hosts-that-can-take-it`). The kind lies in Rollway's own tree, `plugins/boomdrive/kinds`, at the tag the set pins, which Rollway's flake gives no package of.

## What Changes

- The flake gives `rollway-boomdrive-plugin`: `plugins/boomdrive` of Rollway's tree at the tag `flake.nix` pins, copied whole, nothing in it rewritten, its version the set's Rollway's, the pinned tag without its `v`. It holds Flume's kind `plan` in its kinds folder. It is made as `headwater-boomdrive-plugin` is (`plugins-come-from-the-tools-flake`, `a-boomdrive-plugin-is-one-flake-across-the-tools`).
- Rollway's options move from `nix/modules/apps.nix` into a module of their own, `nix/modules/rollway.nix`, unchanged, and gain `services.boomdrive.rollway.plugin`: the set's `rollway-boomdrive-plugin` by default beside the set's own Rollway, and none beside a host's own Rollway. A host's own plugin replaces it, and `null` gives none.
- Where Rollway's switch is on with a package and a plugin, the modules give Flume's module the source `rollway`, its `kinds_dir` the plugin's kinds folder and no roles file, a host's own value of each key winning. Flume then resolves `rollway/plan@<version>` from the plugin. The kind's command stages find `rollway` in the system profile, which Flume's own module puts on `flume host`'s `PATH`.
- The set locks no kind of Rollway's. A host takes the cloud's planning launch once a person records `rollway/plan@<version>` in the host's lock with `flume kinds lock --host`, or a repository's lock records it, as the act of trust (`nothing-from-outside-runs-unlocked`). Until then the host declines the launch and names the missing lock, by Flume's own rule. The commit that gives the source carries a `Host-move:` footer that names this step, so the release's notes give it.
- The requirement that the modules run nothing of Rollway's keeps every part but one: the modules now give Flume the source `rollway`, and no other tool any setting of Rollway's.
- The cache's workflow builds and pushes `rollway-boomdrive-plugin` with the set's other packages, because it builds every package that the flake gives.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `family-packages`: the flake gives `rollway-boomdrive-plugin`, Rollway's Boomdrive plugin at Rollway's tag and version, among its packages.
- `service-modules`: Rollway's plugin option, Flume's source `rollway`, the set locks no kind of Rollway's, and the modules give Flume's source `rollway` as the one setting of Rollway's.
- `binary-cache`: the packages that each system's job builds and pushes include `rollway-boomdrive-plugin`.

## Impact

- `flake.nix`: the set gains `rollway-boomdrive-plugin`. `nix/packages/rollway-plugin.nix` is new.
- `nix/modules/rollway.nix` is new. `nix/modules/darwin.nix` and `nix/modules/nixos.nix` import it. Rollway's options leave `nix/modules/apps.nix`.
- `nix/tests`: a new `rollway.nix` holds Rollway's cases, and `outputs.nix`, `typecheck.nix` and `workflow.nix` name the plugin.
- `README.md` and `CLAUDE.md` say what the set gives Flume of Rollway's, and that a person locks the kind.
- No runner code, no workflow file, no file of Rollway's tree, and no `install.sh` changes. A host that `install.sh` sets up has no managed configuration. Such a host declares Flume's source `rollway` by hand, as it declares any source.
- The claims this rests on: `rollway-the-familys-planning-tool`, `a-planning-run-plans-new-work-by-reasoning-and-changed-work-by-cheap-packets`, `rollway-runs-on-hosts-and-in-the-cloud-and-never-in-ci`, `a-launch-is-offered-only-to-hosts-that-can-take-it`, `nothing-from-outside-runs-unlocked`, `a-hosts-sources-declare-where-its-packages-lie-and-holding-one-runs-nothing`, `the-set-gives-headwaters-plugin-to-millpond-and-flume-and-locks-no-kind`, `each-tool-of-the-set-has-a-switch-of-its-own`, `the-module-gives-each-tool-the-settings-the-set-knows` and `plugins-come-from-the-tools-flake`. The design proposes one decision to Boom: the set gives Rollway's plan kind to Flume and locks no kind of it.
