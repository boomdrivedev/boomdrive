# Verify: the-set-turns-boom-on-with-its-own-switch

The work on `change/the-set-turns-boom-on-with-its-own-switch`, read at bfce38cd, holds, and the change is archived. The whole checks pass. OpenSpec reads every task done, and the change passes its strict check. The change's delta has 12 requirements and 43 scenarios, and a case of `nix/tests` asserts each scenario. The branch's merge base is f947de93, the tip of `bolt/the-set-turns-boom-on`.

## Checks

The whole checks ran once, through sluice, as the repository's instructions run them: `sluice exec main -- moon run :#check-fast`. It exited 0. moon completed 38 tasks, 26 of which replayed from the cache, and none failed:
- `boomdrive:test` ran 769 tests, and all passed.
- `nix:typecheck` passed. `nix:test` printed `nix: test: every case holds`.
- `nix:format`, `nix:lint`, `root:format`, `root:toolchain`, `root:changes`, `root:commits`, `root:releases` and `boomdrive-hosted:cloud-protocol` ran afresh and passed.
- `root:specs` replayed, with 28 passed and 0 failed.
- Every other `check-fast` task, of each crate, `nix:mac-sh`, `root:install`, `root:versions`, `root:workflow` and the site's, replayed a pass.

moon warned that the sandbox could not write its output archives into `.moon/cache/outputs`. That does not change a task's result.

## OpenSpec

- `devenv shell -- openspec instructions apply --change the-set-turns-boom-on-with-its-own-switch --json` gives `state: all_done`. All 12 tasks, 1.1 to 5.1, are done.
- `devenv shell -- openspec validate the-set-turns-boom-on-with-its-own-switch --strict` gives "Change 'the-set-turns-boom-on-with-its-own-switch' is valid".

## Tasks

What the tasks build stands in the tree:
- `flake.nix` names boom at `github:boomdrivedev/boom/v0.30.0`, following the set's `nixpkgs`, `rust-overlay` and `nix-darwin`. `flake.lock` adds only the node `boom`, locked at 887b64b3, and the root's input for it.
- `packagesOf` gives `boom` and `boom-claude-plugin` as `inputs.boom.packages.${system}` gives them, unchanged.
- `tools` gains `boom` after `timber`, so the platform's `boomdrive` module imports boom's module and the flake gives it again.
- `nix/modules/tools.nix` sets `services.boom.package` and `services.boom.plugin` by `lib.mkDefault`, outside the runner's `mkIf`. It sets no `services.boom.enable`.
- `nix/shell.nix` puts `set.boom` after `set.timber`.
- `nix/packages/claude-plugins.nix` changes only its header. The marketplace's list is unchanged.
- The README's **Installing with nix**, `CLAUDE.md` and the flake's `description` name boom, its module and its switch.

Nothing that the tasks say no task changes is touched: the runner's code, `.github/workflows/cache.yml`, `nix/modules/nixos.nix`, `nix/modules/apps.nix`, `nix/modules/activate.sh` and `site/`.

## Scenarios

`file: case` names a key of `nix/tests/<file>`. Each case with "on each platform" runs ` on nix-darwin` and ` on NixOS`.

### family-packages (5 requirements, 23 scenarios)

| Scenario | Proved by | Note |
|---|---|---|
| boom's plugin from boom's pin | `boom.nix`: same name | `drvPath` against boom's flake's own, and the version against the set's `boom` |
| A plugin other than its boom | `boom.nix`: same name | One failure naming `boom-claude-plugin`, `0.29.3` and `0.30.0` |
| Every system's packages | `typecheck.nix`'s `set`, run by `nix:typecheck` | `set` gains `boom` and `boom-claude-plugin`, 24 and `default` |
| No tool of the host's own | existing case | |
| A tag moved without the lock, A tool named by no release tag, herdr, portless, worktrunk and timber named by no release tag | existing cases | `tags.nix` holds `boom` to a release tag too |
| boom named by no release tag | `packages.nix`: same name | |
| Flume, sluice, crew, herdr, worktrunk and timber through their own flakes, portless from its source, portless other than its tag, The runner from this tree | existing cases | |
| boom through its own flake | `packages.nix`: same name | `drvPath`, `meta.mainProgram` `boom`, and the version `t.lockedVersion "boom"` |
| The marketplace's plugins | `companions.nix`: same name | The list is compared exactly to the eight, so no plugin named `boom` |
| No link into the store | existing case | |

### service-modules (6 requirements, 16 scenarios)

| Scenario | Proved by | Note |
|---|---|---|
| No boom with the runner alone | `apps.nix`, on each platform | `enable` false, no set's `boom`, no `boom-claude-code` link, no `/share/boom` linked, no `share/boom` in `extraInit` |
| boom's package and plugin are the set's | `apps.nix`, on each platform | With the runner and without, by `outPath` |
| boom turned on with the runner | `apps.nix`, on each platform | No failed assertion, the set's `boom`, one link of the set's plugin, `/share/boom` linked, `boom_plugin=/run/current-system/sw/share/boom/claude-code` on `CLAUDE_CODE_PLUGIN_DIRS` |
| boom turned on without the runner | `apps.nix`, on each platform | nix-darwin with `system.primaryUser` null, NixOS with no user. No other package of the set's, and no step as a user |
| A host's own boom | `apps.nix`, on each platform | Two `runCommand`s of `0.30.0`. Neither the set's `boom` nor its plugin |
| No boom of the set's | `apps.nix`, on each platform | The set's plugin is still linked |
| No plugin of boom's | `apps.nix`, on each platform | |
| boom turned on with the runner and crew | `sessions.nix`, on each platform | The eight plugins, none removed, and no step names the plugin's path or `share/boom` |
| Each tool's options are its own flake's | `tools.nix`, on each platform | `tools` gains `boom` |
| The tools' modules re-exported | `tools.nix`, on each platform | Expects `boom` among the seven |
| Imported twice | `tools.nix`, on each platform | |
| timber's own module beside the set's | `tools.nix`, on each platform | |
| boom's own module beside the set's | `tools.nix`, on each platform | No failed assertion, and the set's `boom` once in `systemPackages` |
| Nothing turned on | `apps.nix`, on each platform | `setsPackages` now holds `boom` |
| Only the tools turned on | `apps.nix`, on each platform | |
| Every tool turned on without the runner | `apps.nix`, on each platform | Turns on `services.boom` and expects the set's `boom` |

### way-in (1 requirement, 4 scenarios)

| Scenario | Proved by | Note |
|---|---|---|
| Every system's shell | `way-in.nix`, on each system | The list gains `boom` after `timber` |
| Entering the shell, A command through the shell, Inside herdr already | existing cases | |

## Requirements read in the code

Beyond the scenarios, these hold by reading:
- **The Boomdrive module writes no file of boom's.** `nix/modules/tools.nix` sets only `services.boom.package` and `services.boom.plugin`. No other file of `nix/modules` names boom.
- **The step leaves boom's plugin alone, with boom on or off.** The step's lists come from the marketplace, which lists no plugin of boom's. With boom off, *Every plugin with the runner and crew* holds the same eight.
- **The comments cite their decisions.** Each comment that relies on a decision of the design names the Decision and the claims by name. These are `the-flakes-set-is-each-tool-at-a-release-tag`, `plugins-come-from-the-tools-flake`, `each-tool-of-the-set-has-a-switch-of-its-own` and `the-set-installs-its-plugins-into-claude-code-only-by-claude-codes-own-commands`.

## Observations

None of these holds the change back:
- **The claim's new version waits for the person.** `the-set-installs-its-plugins-into-claude-code-only-by-claude-codes-own-commands@3606a9370223` is proposed and amends the accepted c432d04833cd. The work does not depart from the accepted version. boom's plugin goes into no Claude Code home. It is on `CLAUDE_CODE_PLUGIN_DIRS`, which boom's own module writes.
- **Two lines are left unwrapped.** The header of `flake.nix`, at its fourth line, and the README's line "once. Each but boom's writes its own tool's file…" are longer than their neighbours. nixfmt and treefmt pass them.
