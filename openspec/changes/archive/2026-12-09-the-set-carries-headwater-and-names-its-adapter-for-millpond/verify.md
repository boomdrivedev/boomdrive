# Verify: the-set-carries-headwater-and-names-its-adapter-for-millpond

Branch `change/the-set-carries-headwater-and-names-its-adapter-for-millpond` at `3ead1738`, cut from `bolt/the-set-gives-each-host-headwater`.

**Verdict: archived.** The whole checks pass in one run. OpenSpec's checks pass, and the work meets every requirement and scenario of the change's specs.

## The whole checks

The run was `devenv shell -- sluice exec main -- moon run :#check-static :#check-fast`. It was run once, and it exits 0: 41 tasks completed, 35 of them from moon's cache. moon caches a task only when it passes, keyed by the task's inputs. A cached task therefore passed at this tree.

- **`nix`**: `format`, `lint`, `typecheck` and `mac-sh` pass. `nix:test` reports "every case holds", and `nix:typecheck` reports "every case holds".
- **`root`**: `format`, `toolchain`, `specs` (32 passed, 0 failed), `changes` (1 open, valid under `--strict`, and it archives to specs that are valid), `commits`, `releases`, `versions`, `install` and `workflow` pass.
- **The crates**: `format`, `lint`, `typecheck` and `test` pass for each crate.
  - `boomdrive:test`: 940 of 940 tests pass, `flume_host::tests::a_subscription_waits_its_backoff_on_the_edge` among them.
  - `boomdrive-crew:test`: 197 of 197 pass.
  - `boomdrive-hosted:test`: 234 of 234 pass.
  - `boomdrive-control:test`: 48 of 48 pass.
- **`site`**: `check`, `build`, `test` and `workflow` pass.
- **`site-address`**: `format`, `lint`, `typecheck` and `test` (32 of 32) pass.
- **`models`**: `typecheck` passes.

The change touches nothing under `crates/` (`git diff main...HEAD -- crates` is empty).

## OpenSpec

- `openspec instructions apply --change the-set-carries-headwater-and-names-its-adapter-for-millpond --json` gives the state `all_done`, with 16 of 16 tasks complete.
- `openspec validate the-set-carries-headwater-and-names-its-adapter-for-millpond --strict` reports that the change is valid.
- `openspec archive the-set-carries-headwater-and-names-its-adapter-for-millpond --yes` archives the change. It is run after this report is committed.

## Requirements and scenarios against the work

Each scenario below, except "The README's words", has a case in `nix/tests`. Each case was read and matches its scenario. Each case holds in the run above, because `nix:test` and `nix:typecheck` both report "every case holds". "The README's words" is a read of the README, and was checked by that read.

### family-packages

- **The flake gives the family's host tools as packages.** `outputs.nix` and `typecheck.nix` name `headwater` and `headwater-boomdrive-plugin`. They prove "Every system's packages".
- **Each tool's version and least version.** `versions.nix` names headwater. `nix/least-versions.nix` gives `headwater = "0.4.0"`. They prove "Every system's versions".
- **Each tool by its release tag.** `flake.nix` names `github:boomdrivedev/headwater/v0.4.0`, and its `nixpkgs` and `rust-overlay` follow the set's. `tags.nix` covers headwater, and `typecheck.nix` proves "Each tag is the lock's". `packages.nix` holds the case "headwater named by no release tag".
- **headwater's git crates by hash.** `nix/packages/with-git-crates.nix` makes both millpond's and headwater's packages. It replaces only `cargoDeps`, with `importCargoLock` over the tag's `Cargo.lock`. `headwater-git-crates.nix` holds the hashes. The cases are "headwater through its own flake" and "A git crate held at another revision", in `headwater.nix`.
- **The plugin at headwater's tag.** `nix/packages/headwater-plugin.nix` copies `plugins/boomdrive` whole, at headwater's version. It has `dontFixup` and rewrites nothing. The cases are "The plugin at headwater's tag" and "A plugin other than its headwater".

### service-modules

- **No option that installs a tool its own module installs.** For "The README's words", the README's **Installing with nix** names each option that the scenario lists, among them `services.boomdrive.headwater.package` and `services.boomdrive.headwater.plugin`, and `nix develop github:boomdrivedev/boomdrive`. It names no `services.boomdrive.tools`, `services.crew.package` or `services.boomdrive.portless.package`.
- **Without the set's switch, only the tools turned on.** `apps.nix`'s "Every tool turned on without the runner" turns on `headwater` and expects the set's `headwater` in the profile.
- **headwater's own switch.** `nix/modules/headwater.nix` gives `enable`, which is on by default with `services.boomdrive.enable`, `package` and `plugin`. Both `darwin.nix` and `nixos.nix` import it. Each of the following cases is on nix-darwin and on NixOS:
  - "The set's headwater"
  - "headwater without the set's switch"
  - "headwater's switch off with the set's"
  - "No headwater"
- **The plugin only beside the set's headwater.** By default, `plugin` is the set's plugin only where `package` is the set's headwater. The cases are "The set's plugin beside the set's headwater", "A host's own headwater" and "A host's own plugin".
- **millpond's declarations.** The module sets `lib.mkDefault [ "${plugin}/adapter.toml" ]`. The cases are "The set's adapter declared" and "A host's own declarations". `millpond.nix`'s "millpond's host configuration" expects the adapter.
- **Flume's source `headwater`.** The module sets `lib.mkDefault "${plugin}/kinds"` and sets no roles. The cases are "The set's source of headwater's kinds" and "A host's own kinds folder".
- **No lock.** The module writes no lock, and it runs no `flume kinds lock`. The case "No lock at activation" reads nix-darwin's post-activation, and NixOS's activation and user activation scripts.
- **The tick's PATH.** On nix-darwin, the agent's `EnvironmentVariables.PATH` is `/run/current-system/sw/bin:/usr/bin:/bin:/usr/sbin:/sbin`. On NixOS, the service's `path` is `[ "/run/current-system/sw" ]`. The cases are "The tick's PATH on nix-darwin" and "The tick's PATH on NixOS".

### binary-cache

- **The runner is pushed with its tools.** `pushed` in `workflow.nix` names `headwater` and `headwater-boomdrive-plugin`. The workflow builds every package that the flake gives.

### booted-system

- **Each tool's answer.** `tools` in `nix/boot.nix` and the answers in `nix/tests/boot.nix` name `headwater` after `millpond`. They prove "Each tool's answer" and "Every tool installed answers".
