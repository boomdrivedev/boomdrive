# Verify: the-host-holds-rollway-and-its-plan-kind

Verified on `change/the-host-holds-rollway-and-its-plan-kind` at `9c31c58b`, against `bolt/the-host-runs-rollways-planning-launch` at `80f5d60`, on 2026-12-16.

Outcome: the checks pass, every task is done, the change passes OpenSpec's strict check, and the work meets each requirement and scenario of its specs. The change is ready to archive.

## The checks

`sluice exec bolt/the-host-runs-rollways-planning-launch`, run once with no command: **passed**, 34 tasks, 28 of them replayed from earlier results, and 6 results recorded under their keys for `9c31c58`. Among them: `nix:typecheck` ("every case holds"), `nix:format` and `nix:lint` (run again, since sluice had no result recorded for their replay), `root:commits` ("no errors in 10 commits"), `root:format` (867 files, 0 changed), and each crate's format, lint and type check, `boomdrive:count`, `site:check` and `site-address:typecheck`.

The bolt's gate is `check-static`. It runs no test, so `nix:test` did not run in this stage. The work holds the scenarios those tests prove, as read below.

## OpenSpec

- `openspec instructions apply --change the-host-holds-rollway-and-its-plan-kind --json`: state `all_done`. All 10 tasks are done (1.1 to 6.1).
- `openspec validate the-host-holds-rollway-and-its-plan-kind --strict`: "Change 'the-host-holds-rollway-and-its-plan-kind' is valid".

## The specs against the work

### family-packages

- **Every system's packages.** `flake.nix`'s `packagesOf` gives `rollway-boomdrive-plugin` beside `headwater-boomdrive-plugin`. `nix/tests/outputs.nix` and `nix/tests/typecheck.nix` name it, and the flake gives 22 packages for each system and `default`.
- **The plugin at Rollway's tag.** `nix/packages/rollway-plugin.nix` copies `${inputs.rollway}/plugins/boomdrive` whole with `dontFixup`, pname `rollway-boomdrive-plugin`. Its version is `lib.removePrefix "v"` of the tag `nix/pinned-tag.nix` reads for `rollway` in `flake.lock`, `v0.2.2`. The locked tree, `62b3b95f`, whose `narHash` matches the store path read, holds `plugins/boomdrive/kinds/plan@1/kind.toml`, and its stages run `rollway planning walk`. The case *The plugin at Rollway's tag* holds the source path, a `plan@<n>/kind.toml` in `kinds`, `dontFixup` and the version against `lib.versions.<system>.rollway.version`.
- **A plugin other than its Rollway.** The case runs `pluginHeld` on a plugin of `0.2.1` beside `0.2.2` and expects one failure naming `rollway-boomdrive-plugin`, `0.2.1` and `0.2.2`.
- **No tool of the host's own; Nothing of crew's.** Unchanged: the plugin is neither git nor anything of crew's.

### service-modules

- **The modules run nothing of Rollway's.** `nix/modules/rollway.nix` installs `package` in the system profile and sets `services.flume.sources.rollway.kinds_dir` alone. It declares no unit, agent or activation step. *No step of Rollway's* stays in `nix/tests/apps.nix`, unchanged. *Flume's source alone* reads `services.flume.settings`, `services.sluice.settings` and `services.boomdrive.millpond.settings` as JSON for the store paths of the set's `rollway` and `rollway-boomdrive-plugin`, on each platform.
- **Rollway's plugin is the set's only beside the set's Rollway.** `plugin` is `nullOr package`, its default the set's `rollway-boomdrive-plugin` where `package == set.rollway` (derivations compare by `outPath`), and `null` otherwise, with a `defaultText`. The cases *The set's plugin beside the set's Rollway*, *A host's own Rollway with no plugin* and *A host's own Rollway plugin* run on nix-darwin and on NixOS.
- **Flume reads Rollway's kinds from the plugin.** `giving` is the switch on with a package and a plugin. Only then does the module set `kinds_dir` to `"${plugin}/kinds"` by `lib.mkDefault`, named once in `kindsOf`, and it sets no `roles`. The cases *The set's source of Rollway's kinds*, *A host's own kinds folder for Rollway*, *Rollway's switch off gives no source*, *No Rollway gives no source* and *No plugin gives no source* run on each platform. `nix/tests/lib.nix`'s Flume-alone system gives both sources, as the set does.
- **The set locks no kind of Rollway's.** No module writes a lock or runs `flume kinds lock`. *No lock of Rollway's kind at activation on nix-darwin* reads `postActivation.text`. *No lock of Rollway's kind at activation on NixOS* reads each `activationScripts` step and `userActivationScripts.script`. Both look for `flume kinds lock`, `flume.lock` and `rollway/plan`. The commit `2b55b3ed`, which gives the source, carries `Host-move: Run flume kinds lock --host rollway/plan@1 on each host that takes the cloud's planning launch.`
- **The plan kind's commands find the set's Rollway.** *flume host's PATH on nix-darwin* reads the `PATH` of `launchd.user.agents.flume-host`. *flume host's PATH on NixOS* reads the `PATH` of `systemd.user.services.flume-host` with the set's user alice. Each expects `/run/current-system/sw/bin` and the set's `rollway` in the system profile, and each comment cites `flume-hosts-service-path-ends-with-the-users-local-bin`.
- **Rollway's switch.** `enable` and `package` moved from `apps.nix` to `rollway.nix` with their defaults and descriptions unchanged. `apps.nix` lost `(installing "rollway")` and its header sentences on Rollway. `darwin.nix` and `nixos.nix` import `rollway.nix` after `headwater.nix`. The cases of `nix/tests/apps.nix` for Rollway's switch are unchanged.

### binary-cache

- **The runner is pushed with its tools.** `.github/workflows/cache.yml` is unchanged and builds every package the flake gives. `nix/tests/workflow.nix`'s `pushed` names `rollway-boomdrive-plugin` after `rollway`.

### The words

The README's **Installing with nix** names `rollway-boomdrive-plugin` in Rollway's item. Its item on Rollway's module names `services.boomdrive.rollway.plugin`, `services.flume.sources.rollway`, a host's own `kinds_dir` winning, the plugin only beside the set's Rollway, and the lock `flume kinds lock --host rollway/plan@1`. `CLAUDE.md`'s sentence on Rollway says the modules give its plan kind to Flume as the source `rollway` and lock no kind. Both cite `the-set-gives-rollways-plan-kind-to-flume-and-locks-no-kind`.

### What no task changes

The diff touches no crate, nothing under `.github/`, no `install.sh`, no `nix/boot.nix`, no `nix/modules/headwater.nix`, `tools.nix` or `drive-variables.nix`, no `nix/shell.nix`, nothing under `site/` and no file of Rollway's tree.

## Claims

The change relies on the proposed decision `the-set-gives-rollways-plan-kind-to-flume-and-locks-no-kind@687c2c2a0606`, which its design proposed. The person accepts it in Boom. Archiving does not wait for that.

Every other claim the change cites is accepted: `plugins-come-from-the-tools-flake`, `a-boomdrive-plugin-is-one-flake-across-the-tools`, `rollway-is-released-as-millpond-is`, `rollway-runs-on-hosts-and-in-the-cloud-and-never-in-ci`, `nothing-from-outside-runs-unlocked`, `a-launch-is-offered-only-to-hosts-that-can-take-it`, `the-set-gives-headwaters-plugin-to-millpond-and-flume-and-locks-no-kind`, `the-module-gives-each-tool-the-settings-the-set-knows`, `flume-hosts-service-path-ends-with-the-users-local-bin` and `an-update-lands-with-no-agent-only-where-no-release-asks-a-step-by-hand`.
