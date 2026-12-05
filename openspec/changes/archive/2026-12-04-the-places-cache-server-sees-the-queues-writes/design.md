# Design

## Context

See proposal.md for why. This design rests on the accepted rule `a-places-checks-share-the-hosts-caches-with-the-merge-queue@f5ff201723ee`, and on the design of the change `an-agents-checks-share-the-hosts-caches-with-the-merge-queue`, proposed to Boom as the decision `the-set-keeps-the-hosts-check-caches@d7519b7e8a58`: two sccache servers over one folder, each in the foreground of a job of the service manager, the queue's server reading and writing the folder and the places' server only reading it. Decisions 1 to 3 below are proposed to Boom as the decision `the-places-compiler-cache-server-starts-again-when-no-compile-runs-through-it@6f11fd68f741`, which waits on the person.

**What sccache 0.15 does**, read from its source at the tag `v0.15.0`. sccache 0.19.0, nixpkgs' sccache at the flake's lock, does the same in each point.

- **A server lists its folder once.** `DiskCache` holds a `LazyDiskCache`, which builds its `LruDiskCache` at the first lookup or write (`src/cache/lazy_disk_cache.rs`, `get_or_init`). `LruDiskCache::init` walks the folder once and records each file and its size (`src/lru_disk_cache/mod.rs`). A later lookup, `get`, finds only a file in that record or one that the server wrote itself (`get_file`). No option, no command and no signal makes a running server walk the folder again. A server started again walks it again at its first lookup.
- **The listing removes files.** `init` removes each file whose name starts with `.sccachetmp`, the temporary file of a write in flight, and records each other file through `add_file`, which first removes the oldest recorded files until the new one fits under the server's size (`make_space`). The size is `SCCACHE_CACHE_SIZE`, 10 GiB where unset. The rw mode does not change this: a server with `SCCACHE_LOCAL_RW_MODE=READ_ONLY` refuses only `put`.
- **A stop ends a compile that outlasts ten seconds.** `--stop-server` connects to the server and never starts one. The server takes the stop, drops its listener, waits at most ten seconds for its connections to end, and exits (`SccacheServer::run`). A client whose server ends after the compile started compiles alone. A client whose server ends before that fails its compile. An idle timeout, `SCCACHE_IDLE_TIMEOUT`, counts from the start of the last request, not from the end of the last compile, so it too can end a long compile.
- **A client starts a server where none answers.** A compile whose socket refuses it, or names no socket, starts a server of its own and detaches it (`connect_or_start_server`).

**What was tried on 2026-12-04**, on deneb with sccache 0.15.0, rustc 1.98.1, flock 0.4.0 and socat 1.8.1.3, in a scratch folder with a read-write server and a read-only server kept alive as launchd keeps a job alive:

- The read-only server listed the empty folder at its first compile. The read-write server then wrote an entry, and the read-only server missed it: 0 hits, 2 misses.
- `caches-refresh.sh` stopped the read-only server, and the loop started it again. The same compile through it then hit: 1 hit, 0 misses.
- With a compile holding the lock shared for four seconds, the refresh stopped the server only once the compile let the lock go.

## Goals / Non-Goals

**Goals:**

- The places' server finds an entry that the queue's server wrote within ten minutes of the write, where no compile holds the places' lock all that time.
- The refresh never ends a compile that runs through the places' server. Where a compile runs, it waits until none does.
- The refresh never stops the queue's server, and the places' server stays read-only on the shared folder.
- Both platforms, the launchd user agent and the systemd user service.

**Non-Goals:**

- A change to sccache.
- A server started by a client, which no job keeps (`connect_or_start_server`).
- A compile through the places' socket outside the login lines' wrapper, such as a repository that names `sccache` as rustc's wrapper itself.

## Decisions

### Decision 1: a job of the service manager starts the places' server again every five minutes

sccache 0.15 lists its folder again only in a new server. So a job of the service manager, `boomdrive-sccache-places-refresh`, stops the places' server with sccache's own `--stop-server`, and the places' job, which the service manager keeps alive, starts it again. The new server lists the folder at its first lookup.

The job runs every five minutes, so an entry is found within ten minutes of its write, with five minutes left for a compile that holds the lock. On nix-darwin it is a launchd user agent with `StartInterval` 300, never kept alive, whose line waits for `/nix/store` as the servers' lines do. launchd never starts it while it runs. On NixOS it is a systemd user service of type `oneshot`, for the set's user alone, which no timeout ends, started by a user timer of its own, wanted by `timers.target`, `OnActiveSec` and `OnUnitActiveSec` 300 seconds. systemd never starts it while it runs.

The job's program is `caches-refresh.sh`, run by `/bin/sh` with flock, the package's sccache, socat, the places' lock and the places' socket. Its only stop names the places' socket, so it never stops the queue's server. Each line it writes starts with the time, in `~/Library/Logs/boomdrive-sccache-places-refresh.log` on nix-darwin and in the user journal on NixOS.

Alternatives:

- **An idle timeout on the places' server.** sccache ends an idle server itself, and the service manager starts it again. The timeout counts from the start of the last request, so a compile that outlasts it, with no request after it, ends ten seconds into the shutdown. Rejected: it ends compiles.
- **Two places' servers taking turns behind one socket's link.** No compile ever waits. It needs two jobs, a link that the refresh swaps, and still a wait for the old server's compiles. Rejected for its weight.
- **A folder of the places' own, of hard links to the queue's entries, made again before each start.** The places' listing would then touch only the places' own folder, the queue's temporary files among none of it. It needs a copy of the folder's tree at each refresh, and the places' server and the login lines would name another folder. Rejected for its weight against the risk it removes (Risks).

### Decision 2: each compile through the places' server holds the places' lock shared, and the refresh takes it exclusive

The refresh must know that no compile runs through the places' server, and nothing that sccache 0.15 says tells it: its statistics count requests, not compiles in flight. So each compile holds a lock. The login lines name a new rustc wrapper, `boomdrive-sccache-places`, a script of the store: `exec flock -s -o <dir>/sccache-places.lock sccache "$@"`. It holds the lock shared from before its client reaches the server until the compile ends. `-o` closes the lock's descriptor in sccache, so a server that a client starts never holds the lock.

The refresh opens the lock on a descriptor of its own and takes it exclusive with `flock -x`, waiting as long as any compile holds it. Holding it, it stops the server, and lets the lock go only once a server answers on the socket again: it tries the socket with `socat -u OPEN:/dev/null UNIX-CONNECT:<socket>` each second, the first a second after the stop, for at most a minute. sccache drops its listener when it takes the stop, before its answer reaches the client, so a server that answers after the stop is the new one. A compile that starts while the refresh holds the lock waits for it, so it never finds the socket without a server and starts one of its own. Where no server answers the stop, the refresh says so and ends.

The lock is a file beside the sockets, `<dir>/sccache-places.lock`, not in sccache's folder. flock and socat are nixpkgs' `flock` and `socat`, one build on both platforms. The flock locks of macOS and Linux both belong to the open file, so a lock that a command takes on an inherited descriptor holds until the last descriptor of it closes.

Alternatives:

- **Counting the server's open connections**, from `/proc/net/unix` on Linux and `netstat` or `lsof` on macOS. Each platform reads it its own way, and a compile that connects between the count and the stop ends with the server. Rejected: a race that ends compiles.
- **Counting the server's child processes.** A compile has no child while it looks the cache up or before it runs rustc. Rejected for the same race.
- **sccache's statistics**, requests less finished compiles. Several counters can count one compile, and no sum of them is the compiles in flight. Rejected.
- **The refresh letting the lock go at the stop.** A compile in the gap before the new server finds a socket that refuses it, and starts a detached server of its own. Rejected: `nothing-detached`.

### Decision 3: the places' server takes twice the queue's size

The places' server's listing removes the oldest files past its own size. Its `SCCACHE_CACHE_SIZE` is twice `services.boomdrive.caches.sccache.size`, `40G` for the default `20G`, so its listing removes none of the entries that the queue's server keeps, those that the queue's server adds and drops while the listing walks the folder among them. A size that is not digits with a unit of K, M, G or T, or none, stays as it is: sccache reads it as it reads the queue's.

Alternative: **the queue's size.** The listing walks the folder over many directories, and can count an entry that the queue's server dropped beside one that it added since. At the queue's size, that sum can pass it, and the listing removes the queue's oldest entries. Rejected.

## Risks / Trade-offs

- **The listing removes a temporary file of the queue's write in flight.** sccache's listing removes each `.sccachetmp` file that it walked, once its walk ends. A write by the queue's server whose temporary file outlasts the whole walk then fails, and that one entry is not written: the queue's server counts a write error, and the queue's next run of that compile writes it. A write outlasts a walk only for a large entry, and only at a listing, once in each refresh at most. No sccache setting avoids it. Decision 1's rejected folder of hard links would.
- **The places' statistics count from the last refresh.** A new server starts its counts at zero, so `sccache --show-stats` on the places' socket shows at most the last five minutes and the time the refresh waited.
- **A host whose compiles never stop waits.** The refresh waits until no compile holds the lock, so places that compile without a gap delay the refresh, as Decision 1 allows. A compile that starts while the refresh holds the lock waits for it, about a second on nix-darwin and the restart's five seconds on NixOS, a minute at most.
- **A compile outside the wrapper.** A compile that names the places' socket but runs sccache itself holds no lock, and the refresh can stop the server under it. sccache then compiles alone, or fails where the server ended before the compile started.

## Migration Plan

1. A host takes the change at its next switch, and does nothing by hand.
2. The switch changes the places' server's job, for its new size, so the service manager starts it again once. A compile through it at that moment can end. The queue's server's job is unchanged, so the switch does not start it again.
3. Each login started after the switch names the new wrapper. A shell started before it keeps the old one, sccache with no lock, until it ends.

Rollback is the previous release's switch. It removes the refresh's job and the wrapper, and the places' server lists the folder once again.
