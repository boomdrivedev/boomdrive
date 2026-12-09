# Verify: the-set-carries-headwater-and-names-its-adapter-for-millpond

Branch `change/the-set-carries-headwater-and-names-its-adapter-for-millpond` at `f65c79f7`, cut from `bolt/the-set-gives-each-host-headwater`.

**Verdict: not archived.** The whole checks fail: `boomdrive:test` fails one test, and its failure cancels `boomdrive-crew:test` and `nix:test`. `nix:test` holds this change's own cases, so this run proves none of them. OpenSpec's checks pass, and the work as read meets every requirement and scenario of the change's specs.

## The whole checks

The run was `devenv shell -- sluice exec main -- moon run :#check-static :#check-fast`. It was run once, and it exits 1.

### Failed

- **`boomdrive:test`**: 808 of 940 tests run, 807 passed, 1 failed. The other 132 were cancelled.
  - `boomdrive flume_host::tests::a_subscription_waits_its_backoff_on_the_edge`, at `crates/boomdrive/src/flume_host.rs:707:9`:

    ```
    assertion `left == right` failed
      left: ["boomdrive: flume host does not answer: no flume host answers on /private/tmp/sluice-501/b682b192ee/bd8cae270e/.tmpb25UX9/host.sock: Socket operation on non-socket (os error 38)"]
     right: ["boomdrive: flume host does not answer: flume host has sent no status since the runner started"]
    ```

  - This test is in the runner's code, which this change does not touch (`git diff main...HEAD` changes nothing under `crates/`).

### Cancelled by that failure

- **`boomdrive-crew:test`**: 197 tests run, 183 passed. The other 14 ended by SIGTERM when moon cancelled the run, and none failed an assertion.
- **`nix:test`**: ran for more than 90 s and was cancelled with no result. This suite holds every case the change's tasks name, so this run proves none of those cases.

### Passed

- **`nix`**: `format`, `lint`, `typecheck` and `mac-sh`. `nix:typecheck` proves "Every system's packages" and "Each tag is the lock's".
- **`root`**: `format`, `toolchain`, `specs` (32 passed, 0 failed), `changes` (1 open, valid under `--strict`), `commits`, `releases`, `versions`, `install` and `workflow`.
- **The crates**: `format`, `lint` and `typecheck` of `boomdrive`, `boomdrive-control`, `boomdrive-crew` and `boomdrive-hosted`.
  - `boomdrive-control:test` passed 48 of 48 tests.
  - `boomdrive-hosted:test` passed 234 of 234 tests.
- **`site`**: `check`, `build`, `test` and `workflow`.
- **`site-address`**: `format`, `lint`, `typecheck` and `test`.
- **`models`**: `typecheck`.

## OpenSpec

- `openspec instructions apply --change the-set-carries-headwater-and-names-its-adapter-for-millpond --json` gives the state `all_done`, with 15 of 15 tasks complete.
- `openspec validate the-set-carries-headwater-and-names-its-adapter-for-millpond --strict` reports that the change is valid.
- `openspec archive` was not run, because the whole checks fail.

## Requirements and scenarios against the work

Each scenario below has a case in `nix/tests`. Each case was read and matches its scenario. This run proves only the cases of `nix:typecheck`, because `nix:test` was cancelled.

### family-packages

- **The flake gives the family's host tools as packages.** The scenario "Every system's packages" is proven by `outputs.nix` and `typecheck.nix`, which name `headwater` and `headwater-boomdrive-plugin`, and by `nix:typecheck`, which passed.
- **Each tool's version and least version.** `versions.nix` names headwater, and `nix/least-versions.nix` gives `headwater = "0.4.0"`.
- **Each tool by its release tag.** `flake.nix` names `github:boomdrivedev/headwater/v0.4.0` with `nixpkgs` and `rust-overlay` following the set's, and `tags.nix` covers headwater. The case "headwater named by no release tag" is in `packages.nix`.
- **headwater's git crates by hash.** `nix/packages/with-git-crates.nix` makes both millpond's and headwater's packages, and `headwater-git-crates.nix` holds the 8 `weir-*` crates. The cases are "headwater through its own flake" and "A git crate held at another revision".
- **The plugin at headwater's tag.** `nix/packages/headwater-plugin.nix` copies `plugins/boomdrive` whole at headwater's version, with `dontFixup`. The cases are "The plugin at headwater's tag" and "A plugin other than its headwater".

### service-modules

- **The README's words.** `README.md` names `services.boomdrive.headwater.package` and `services.boomdrive.headwater.plugin`.
- **Every tool turned on without the runner.** `apps.nix` turns on `headwater` and expects the set's `headwater` in the profile.
- **headwater's own switch.** `nix/modules/headwater.nix` gives `enable` (on by default with `services.boomdrive.enable`), `package` and `plugin`. Both `darwin.nix` and `nixos.nix` import it. The cases are "The set's headwater", "headwater without the set's switch", "headwater's switch off with the set's" and "No headwater", each on nix-darwin and on NixOS.
- **The plugin only beside the set's headwater.** The cases are "The set's plugin beside the set's headwater", "A host's own headwater" and "A host's own plugin".
- **millpond's declarations.** The module sets `lib.mkDefault [ "${plugin}/adapter.toml" ]`. The cases are "The set's adapter declared" and "A host's own declarations", and `millpond.nix`'s "millpond's host configuration" expects the adapter.
- **Flume's source `headwater`.** The module sets `lib.mkDefault "${plugin}/kinds"` and no roles. The cases are "The set's source of headwater's kinds" and "A host's own kinds folder".
- **No lock.** The module writes no lock and runs no `flume kinds lock`. The case is "No lock at activation", on nix-darwin and on NixOS.
- **The tick's PATH.** On nix-darwin it is `EnvironmentVariables.PATH = /run/current-system/sw/bin:/usr/bin:/bin:/usr/sbin:/sbin`. On NixOS it is `path = [ "/run/current-system/sw" ]`. The cases are "The tick's PATH on nix-darwin" and "The tick's PATH on NixOS".

### binary-cache

- **The runner is pushed with its tools.** `pushed` in `workflow.nix` names `headwater` and `headwater-boomdrive-plugin`, and the workflow builds every package the flake gives.

### booted-system

- **Each tool's answer.** `tools` in `nix/boot.nix` and the answers in `nix/tests/boot.nix` name `headwater` after `millpond`.

## What goes back to the code stage

The whole checks must pass in one run before the change can be archived:

- `boomdrive:test` fails `flume_host::tests::a_subscription_waits_its_backoff_on_the_edge` (`crates/boomdrive/src/flume_host.rs:707`). The test is in runner code that this change does not touch.
- Because of that failure, `nix:test`, the suite that proves this change's cases, never reported a result.
