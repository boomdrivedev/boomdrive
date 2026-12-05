# Tasks

Work through the tasks in order. A task is done once the check it names passes, run as it names it.

- **The checks.** Every evaluated case runs against no store, as `nix/check.sh` does. A case named in a task is a key of a file under `nix/tests`, or a case of a script that `nix/check.sh test` runs, which `sluice exec main -- moon run nix:test` prints as `nix: <case>: <what>` where it fails, an evaluated case on each platform suffixed ` on nix-darwin` and ` on NixOS`. Each case named here is the spec's scenario of the same name. Every case of `nix:test` that held before still holds.
- **What no task changes.** sccache, sluice's file and Flume's, the queue's server's job, a repository's `devenv.nix` beyond flock's pin, `boomdrive setup`, the runner's protocol and the site. A comment that relies on a choice of the design cites its Decision and the claim by name.

## 1. The places' server's listing removes no entry

- [x] 1.1 `nix/modules/caches.nix` gives the places' server `SCCACHE_CACHE_SIZE` twice `services.boomdrive.caches.sccache.size`, a size that is not digits with a unit of K, M, G or T, or none, as it is (design Decision 3). `nix/tests/caches.nix`'s cases *The places' server* and *The example evaluates* expect `40G` and `100G`. True when `sluice exec main -- moon run nix:test` passes, proving those two.

## 2. Each compile through the places' server holds the places' lock

- [x] 2.1 `caches.nix` names the places' lock, `<dir>/sccache-places.lock`, beside the sockets, and gives rustc's wrapper, `boomdrive-sccache-places`, a `/bin/sh` script of the store that runs nixpkgs' `flock -s -o` on the lock with the package's `sccache` (design Decision 2). The login lines, `nix/modules/caches.sh`, read the wrapper instead of the package's `sccache` and name it as `RUSTC_WRAPPER`. `nix/tests/caches.nix`'s case *The lines in every login* reads the wrapper's text, and `nix/tests/caches.sh`'s cases name the wrapper. True when `sluice exec main -- moon run nix:test` passes, proving *The lines in every login*, *The set's user, its places' server answering*, *The set's user, no places' server* and *Another user*, and `sluice exec main -- moon run nix:mac-sh` passes, reading `caches.sh`.

## 3. The places' server starts again when no compile runs through it

- [x] 3.1 `nix/modules/caches-refresh.sh`, new, takes the places' lock exclusive on a descriptor of its own, stops the places' server with `sccache --stop-server` on the places' socket, and tries the socket with `socat` each second, the first a second after the stop, for at most a minute, before it ends and lets the lock go. Where no server answers the stop, it says so and ends (design Decisions 1 and 2). `nix/tests/caches-refresh.sh`, new, runs it by `sh` in a scratch folder with devenv's flock, a fake sccache and a fake socat, and `nix/check.sh test` runs it beside `caches.sh`. `devenv.nix` pins nixpkgs' `flock` 0.4.0. True when `sluice exec main -- moon run nix:test` passes, proving *The refresh waits for each compile through the places' server*, *The refresh holds the lock until a server answers again* and *The refresh with no places' server*, and `sluice exec main -- moon run nix:mac-sh` passes, reading `caches-refresh.sh`.
- [x] 3.2 With the caches on, `caches.nix`'s `refreshOf` gives the refresh's program, and `darwin.nix` declares the launchd user agent `boomdrive-sccache-places-refresh`, started every 300 seconds, whose line waits for `/nix/store`, and `nixos.nix` the systemd user service of that name, of type `oneshot` for the set's user alone with no start timeout, and its user timer, wanted by `timers.target`, every 300 seconds (design Decision 1). `nix/tests/caches.nix` gains the case *The places' server's refresh*, and its case *The caches off* expects none of them. True when `sluice exec main -- moon run nix:test` passes, proving those two, and `sluice exec main -- moon run nix:lint` passes.
- [x] 3.3 README's **Installing with nix** names the refresh, its job on each platform and its log, the places' lock and rustc's wrapper, and the places' server's size. `CLAUDE.md`'s description of the modules names the refresh. True when `sluice exec main -- moon run root:format` passes.

## 4. The specs

- [x] 4.1 The change's delta passes OpenSpec's strict check. True when `devenv shell -- openspec validate the-places-cache-server-sees-the-queues-writes --strict` passes.

## Workflow follow-up

- Archive the change with `devenv shell -- openspec archive the-places-cache-server-sees-the-queues-writes --yes` once its tasks are done, and hold the archived specs to `devenv shell -- openspec validate --specs --strict`.
