# Tasks

Work through the tasks in order. A task is done once the check it names passes, run as it names it.

- **The checks.** Every evaluated case runs against no store, as `nix/check.sh` does. A case named in a task is a key of a file under `nix/tests`, which `sluice exec main -- moon run nix:test` prints as `nix: <case>: <what>` where it fails, a case on each platform suffixed ` on nix-darwin` and ` on NixOS`.
- **What no task changes.** sluice's file, Flume's, the runner's protocol, `boomdrive enroll`, and the site's pages. A comment that relies on a choice of the design cites its Decision and the claim by name.

## 1. The modules keep sluice's daemon with the runner

- [x] 1.1 `nix/modules/tools.nix` sets `services.sluice.daemon.enable` by `lib.mkDefault true` where `services.boomdrive.enable` is on, and its header says why, citing `the-service-manager-starts-each-resident` (design Decision 1). `nix/tests/lib.nix`'s tools' own systems turn sluice's daemon on, as the runner's now do. `nix/tests/tools.nix`'s *A host with the runner alone* expects the daemon on, and it gains the cases *sluice's daemon kept with the runner*, *A host that keeps sluice's daemon off* and *sluice's daemon without the runner*. True when `sluice exec main -- moon run nix:test nix:format nix:lint` passes, proving those four and "The tools' activation is their own on nix-darwin" and "on NixOS".

## 2. Setup loads sluice's daemon's agent

- [x] 2.1 `crates/boomdrive/src/setup.rs` renders sluice's daemon's plist under `io.github.agentplot.sluice` and loads it before the runner's by the steps the runner's agent is loaded by, and its answer holds it as `sluice_daemon` (design Decision 2). Its unit test holds the plist to the spec's "The daemon's agent". `tests/setup.rs` holds "First loaded", "Changed and loaded", "Loaded and unchanged", "The daemon's agent in the answer" and "Run again" for both agents. True when `devenv shell -- cargo test -p boomdrive --lib setup::` and `devenv shell -- cargo test -p boomdrive --test setup` pass.

## 3. The quick start's landing runs setup's daemon

- [x] 3.1 `a_change_the_drive_is_given_lands` starts `sluice daemon` by the program line of the plist setup wrote, as a resident of the scratch host, before the runner's passes (design Decision 3). True when `devenv shell -- cargo test -p boomdrive --features stand-in --test quick_start a_change_the_drive_is_given_lands` passes with no `sluice daemon` started by hand.

## 4. The words

- [x] 4.1 README's module section says the runner's switch turns on sluice's daemon, a host's `false` winning, and its setup section names the daemon's agent, loaded before the runner's. `CLAUDE.md`'s description of the modules and of setup's agent says the same. True when `sluice exec main -- moon run root:format` passes.

## 5. The specs

- [x] 5.1 The change's delta passes OpenSpec's strict check. True when `devenv shell -- openspec validate a-runner-host-keeps-sluices-daemon-running --strict` passes.

## Workflow follow-up

- Archive the change with `devenv shell -- openspec archive a-runner-host-keeps-sluices-daemon-running --yes` once its tasks are done, and hold the archived specs to `devenv shell -- openspec validate --specs --strict`.
