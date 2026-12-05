# Proposal

## Why

The places' compiler cache server takes none of what the queue's server writes. On deneb under Boomdrive v0.43.1 and v0.43.2, the places' server had 0 hits in 2,305 compiles. After one start again at 02:38:59Z on 2026-12-05, it had 25 hits in 313. sccache 0.15 lists its folder once for each server, at the server's first lookup, and later finds only the entries that it wrote itself (`src/lru_disk_cache/mod.rs`, `init` through `get_or_init`, and `get`). The places' server writes no entry, so it never finds an entry that the queue's server wrote after that lookup.

This breaks the accepted rule `a-places-checks-share-the-hosts-caches-with-the-merge-queue@f5ff201723ee`: the checks of each place read the compiler cache that the merge queue writes.

The same listing removes the oldest entries past a server's size. The places' server sets no size, so sccache gives it 10 GiB, and the queue's server keeps the cache to 20 GiB. A listing of a cache larger than 10 GiB by the places' server removes entries that the queue's server keeps.

## What Changes

- **The places' server lists the compiler cache again every five minutes, when no compile runs through it.** A new job of each platform's service manager, `boomdrive-sccache-places-refresh`, runs every five minutes. It waits until no compile runs through the places' server, stops the server with sccache's own `--stop-server`, and waits until the service manager has started it again. The new server lists the folder again at its first lookup. The job never stops the queue's server.
- **Each compile through the places' server holds the places' lock.** The login lines name a new rustc wrapper, `boomdrive-sccache-places`, which runs sccache while it holds the places' lock, `<dir>/sccache-places.lock`, shared. The refresh takes the lock exclusive. So it waits for each compile through the places' server, and each compile that starts meanwhile waits for the refresh.
- **The places' server's listing removes no entry.** The places' server takes twice the queue's size, so its listing removes none of the entries that the queue's server keeps.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `service-modules`: the places' server takes twice the queue's size. A job of the service manager starts the places' server again every five minutes, once no compile runs through it. The login lines' rustc wrapper holds the places' lock shared for each compile.

## Impact

- `nix/modules/caches.nix`: the places' lock beside the sockets, the places' server's size, the refresh's program, rustc's wrapper and the login lines' wrapper.
- `nix/modules/caches-refresh.sh`, new: the refresh, which a Mac's `/bin/sh` reads.
- `nix/modules/caches.sh`: the login lines name the wrapper as rustc's wrapper.
- `nix/modules/darwin.nix`, `nix/modules/nixos.nix`: the refresh as a launchd user agent that launchd starts every five minutes, and as a systemd user service with a user timer.
- `nix/tests/caches.nix`, `nix/tests/caches.sh`, `nix/tests/caches-refresh.sh` (new) and `nix/check.sh`: the cases. `devenv.nix` pins flock for the refresh's cases.
- README's install with nix, and `CLAUDE.md`'s description of the modules.
- The set takes nixpkgs' `flock` and `socat` on a host with the caches on. No protocol, no file of sluice's or Flume's own, no option and no setting of `boomdrive setup` changes. sccache is unchanged. The queue's server's job is unchanged, so a switch does not start it again.
- A host takes the change with its next switch, and does nothing by hand.
