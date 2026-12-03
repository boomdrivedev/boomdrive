# Proposal

## Why

boomdrive's repository is the family's distribution (boomdrive-is-the-familys-distribution), and Boom is a tool of the family that the set does not carry. Boom's flake now gives boom, its Claude Code plugin at boom's version, and a host module, `services.boom`, that installs both (a-boom-release-is-a-tag-on-a-release-commit-and-its-flake-gives-boom-and-its-plugin-at-one-version). So a host on the set can turn Boom on by a switch of its own, as it turns on Flume, sluice and timber (each-tool-of-the-set-has-a-switch-of-its-own), and take boom and its plugin from boom's flake at one release (plugins-come-from-the-tools-flake).

## What Changes

- **boom joins the set.** `flake.nix` names boom's flake by its release tag, the first tag whose flake gives `darwinModules.boom` and `nixosModules.boom`, following the set's `nixpkgs`, `rust-overlay` and `nix-darwin`. The lock locks that tag. The set gives `boom` and `boom-claude-plugin` for each system, each boom's flake's own package, unchanged, so the cache's workflow builds and pushes both.
- **boom's own module, imported and re-exported.** The platform's `boomdrive` module, and so `default`, imports boom's `<platform>Modules.boom`, beside Flume's, sluice's, crew's and timber's. The flake gives it again as `darwinModules.boom` and `nixosModules.boom`. boom's module carries its own key, so a host that imports it from boom's flake too takes it once.
- **Its switch is `services.boom.enable`, boom's own, and only the host turns it on.** The runner's switch does not turn it on. With it off, the set installs no boom and loads no plugin of boom's.
- **boom's package and plugin are the set's unless the host gives its own.** The Boomdrive module sets `services.boom.package` and `services.boom.plugin` to the set's `boom` and `boom-claude-plugin` by default, whether or not the runner is on. A host's own value wins, and `null` installs none.
- **boom's plugin comes by boom's own module alone.** boom's module links it in the system profile and puts it on each login's `CLAUDE_CODE_PLUGIN_DIRS`. The set's marketplace does not list it, and the activation's Claude Code step neither installs it nor removes it. Thus Claude Code loads it once in each session.
- **The flake's shell holds boom.** `devShells.<system>.default` puts the set's `boom` on its `PATH`, beside the set's other tools.
- **The words.** The README's **Installing with nix** and `CLAUDE.md` name boom among the set's tools, its module and its switch.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `family-packages`: the set gives `boom` and `boom-claude-plugin` through boom's own flake at its release tag, the lock names that tag, and the marketplace lists every tool's plugin but boom's.
- `service-modules`: the modules bring and re-export boom's own module, set its package and plugin to the set's by default, leave its switch to the host with the runner or without, and the Claude Code step leaves boom's plugin to boom's module.
- `way-in`: the flake's shell holds boom on its `PATH`.

## Impact

- `flake.nix` and `flake.lock`: the input `boom`, the two packages, `boom` in the modules' `tools`, and the shell.
- `nix/modules/tools.nix`: boom's package and plugin by default.
- `nix/shell.nix`: boom on the shell's `PATH`.
- `nix/packages/claude-plugins.nix`: its header names boom's plugin as the one the marketplace leaves to boom's module.
- `nix/tests`: `typecheck.nix`, `tags.nix`, `packages.nix`, a new `boom.nix` with `default.nix`, `tools.nix`, `apps.nix`, `sessions.nix` and `way-in.nix`.
- `README.md` and `CLAUDE.md`: boom in the set.
- Boom: a new version of the claim the-set-installs-its-plugins-into-claude-code-only-by-claude-codes-own-commands, which names boom's plugin as the one that boom's own module loads.
- The runner's code does not change.
