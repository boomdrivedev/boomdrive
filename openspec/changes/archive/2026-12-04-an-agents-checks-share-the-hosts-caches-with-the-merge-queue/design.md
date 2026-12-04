# Design

## Context

See proposal.md for why. This design rests on the accepted rule `a-places-checks-share-the-hosts-caches-with-the-merge-queue@f5ff201723ee`. Its Decisions 1 to 5 are proposed to Boom as the decision `the-set-keeps-the-hosts-check-caches@d7519b7e8a58`, which waits on the person.

**How sluice gives a run its caches.** Each host declares sluice's `[[caches]]` in sluice's own settings, `services.sluice.settings.caches`. Each entry is a `dir` outside every checkout, a `socket` where the cache has a server, and an `env` that the cache's clients read. sluice gives every run, a candidate's or a session's, each entry's `env`, taken exactly as written. A sandboxed run may write each `dir` and reach each `socket`, and a sandboxed moon run may also write moon's shared store wherever moon finds it (`shared-caches-are-the-hosts-and-change-no-outcome`, `a-sandboxed-run-writes-only-where-its-profile-allows`). sluice names no tool of a cache and runs no cache's server: the host's keeper does. The set's modules give sluice no caches today. Each host writes its own entries, and on the family's host a client of sccache started the compiler cache server, which runs detached, its parent `launchd`.

**Where moon keeps what it shares.** With moon's shared worktree cache on, in a linked worktree, moon's store is the base checkout's `.moon/cache` where the base holds `.moon`, else `cache/shared` under moon's home. A repository's toolchain can move moon's home: boomdrive's devenv sets `MOON_HOME` to `<common dir>/moon-home`. moon 2.6.1 writes a task's archive to the checkout's own `.moon/cache/outputs`, which boomdrive's devenv links into the common dir. Flume's places and sluice's checkouts are linked worktrees of the host's one clone (`flume-hosts-clone-is-the-hosts-one-clone-of-a-repository`). So with sharing on, a place and a run of sluice on one repository find one store and one folder of archives.

**What an agent's checks get today.** An agent's environment is its login environment with its account's variables (`an-agent-gets-only-its-prompts-settings-identity-and-place-in-its-login-environment`). A check that it runs in its place outside sluice, `devenv shell -- moon run` or `cargo`, gets no cache variable. moon keeps the place's own store, so it finds none of the queue's manifests, and it writes its archives through the link into the folder that the queue reads. rustc runs with no wrapper.

**What was tried on 2026-12-04**, with the family host's builds, moon 2.6.1 and sccache 0.15.0:

- `MOON_CACHE=read` ran a task, wrote no archive, and kept the task's hash. A later run with `MOON_CACHE=read` replayed, as `cached`, the archive that a `read-write` run of the same hash wrote.
- An sccache server with `SCCACHE_LOCAL_RW_MODE=READ_ONLY`, started before its folder held any entry, hit on an entry that a read-write server on the same folder wrote after it started. On a new input it compiled, counted one refused write, and added nothing to the folder.
- A socket path in a deep scratch folder failed: `path must be shorter than SUN_LEN`.

## Goals / Non-Goals

**Goals:**

- Every check on a host the set configures reads the queue's moon cache and compiler cache.
- Only runs of sluice write those caches.
- No client starts a cache's server.

**Non-Goals:**

- A Mac that `boomdrive setup` sets up. It has no module, and its sluice file is the person's.
- A change to sluice, to Flume, or to a repository's devenv. The link of `.moon/cache/outputs` stays as each repository makes it.
- A remote cache, or a cache that leaves the host.
- A gate test that counts hits. The counts come from ops, on a host that took the release.

## Decisions

### Decision 1: every run of sluice is the queue's, a session's run among them

An agent that runs `sluice exec <branch> -- moon run …` from its place starts a run of sluice's own executor. sluice sandboxes it under the same grant as a candidate's run, and records its results under their keys only when its worktree holds exactly its head (`a-session-run-is-recorded-only-when-its-worktree-holds-exactly-its-head`). A gate counts its replay only through a pass that a signer it trusts signed (`a-replay-counts-only-through-a-trusted-pass-for-its-key`). The rule's own paragraph says a gate's pass rests only on runs that sluice made or that a trusted signer signed, and that a place's run is the one outside sluice's executor. So a session's run is a run that sluice made. It gets sluice's entries and writes both caches. "An agent's checks" in this change are the checks that an agent runs in its place outside sluice.

*Not taken:* sluice gives a session's run read-only caches. sluice would need a second `env` for each cache, for session runs, and a run that sluice already trusts would keep nothing for the next one.

### Decision 2: moon reads in a place and reads and writes in sluice

Both sides turn moon's shared worktree cache on, `MOON_CACHE_SHARED_WORKTREE_CACHE=true`. sluice's moon entry sets `MOON_CACHE=read-write`. The login lines set `MOON_CACHE=read`. moon keeps the cache mode out of a task's hash, so a place's run and the queue's run of the same inputs have one key. The place's run replays the queue's result, and writes no manifest and no archive.

A place keeps no moon results of its own. A task that the queue never ran runs again at each run in the place. The place's own builds stay incremental in its own build folders, such as cargo's `target`, which are the place's own caches.

*Not taken:*

- moon's remote cache with `localReadOnly`. It needs a cache server and a `remote` table in each repository's `.moon/workspace.yml`, a repository's file that the set does not write.
- A place's own store, with sharing off. The place then reads nothing of the queue's.

### Decision 3: two compiler cache servers over one folder, each a job of the service manager

sccache's server holds the cache and its mode, so a place cannot read the queue's folder through the queue's server without writing to it. The modules run two servers over one folder, `<dir>/sccache`:

| Job | Socket | `SCCACHE_LOCAL_RW_MODE` | Clients |
|---|---|---|---|
| `boomdrive-sccache-queue` | `<dir>/sccache-queue.sock` | `READ_WRITE` | sluice's runs, by sluice's entry |
| `boomdrive-sccache-places` | `<dir>/sccache-places.sock` | `READ_ONLY` | every login of the set's user, by the login lines |

Each job runs as the set's user: a launchd user agent on nix-darwin, `RunAtLoad` and `KeepAlive`, as the runner's agent is, and a systemd user service on NixOS, wanted by `default.target`, `ConditionUser` the set's user, `Restart=always`. Its program makes `<dir>/sccache` where it is missing, removes a socket left at its path, and then runs the package's `sccache` by `exec` as the server, in the foreground: `SCCACHE_START_SERVER=1`, `SCCACHE_NO_DAEMON=1`, `SCCACHE_IDLE_TIMEOUT=0`, `SCCACHE_DIR` and `SCCACHE_SERVER_UDS`. On nix-darwin the line first waits for `/nix/store`, as the runner's agent's does. The queue's server also takes `SCCACHE_CACHE_SIZE`, `services.boomdrive.caches.sccache.size`. The places' server never writes, so it needs no size.

The set is the host's keeper of these caches, so sluice runs no server of a cache, as its rule says. No process of the jobs runs detached (`nothing-detached`).

*Not taken:*

- A server for each place. A client would start it, detached.
- The places using the queue's server. The places would write the queue's cache.
- No compiler cache for the places. The rule says the places read it.

### Decision 4: the login lines, in `environment.extraInit`

`nix/modules/caches.sh` holds the lines, as `plugin-dirs.sh` holds Pending You's. Every login shell runs `environment.extraInit`, and Flume reads each agent's environment from a login shell. The module writes four shell variables before the file's text: the set's user's home, the package's `sccache`, the compiler cache folder and the places' socket. The lines read them and unset them at their end.

- Where `HOME` is not the set's user's home, the lines change nothing.
- They export `MOON_CACHE_SHARED_WORKTREE_CACHE=true` and `MOON_CACHE=read`.
- Where the places' socket is a socket (`[ -S … ]`), they export `RUSTC_WRAPPER`, `SCCACHE_DIR`, `SCCACHE_SERVER_UDS` and `SCCACHE_LOCAL_RW_MODE=READ_ONLY`. A shell started while the places' server is down compiles with rustc alone, and no client of its starts a server.
- Where a client starts a server after the job died, the server it starts reads `SCCACHE_DIR` and `READ_ONLY`, so it never writes the queue's cache.

The person's own shells are logins of the set's user too. Their checks read the caches and write none, by the same rule. A person who wants otherwise sets the variables again in their own shell's files, which run after `environment.extraInit`.

### Decision 5: sluice's entries name every variable that the login lines set

The module adds two entries to `services.sluice.settings.caches` at the module's normal priority, so a host's own entries merge beside them:

- The compiler cache: `dir` `<dir>/sccache`, `socket` the queue's, `env` `RUSTC_WRAPPER`, `SCCACHE_DIR`, `SCCACHE_SERVER_UDS` the queue's socket and `SCCACHE_LOCAL_RW_MODE=READ_WRITE`.
- moon's cache: `dir` `<home>/.moon/cache/shared`, `env` `MOON_CACHE_SHARED_WORKTREE_CACHE=true` and `MOON_CACHE=read-write`. That `dir` is moon's own store where a toolchain leaves moon's home where it is. sluice opens moon's store wherever moon finds it, so the `dir` grants a write only in that case.

The two entries set each variable that the login lines set. So whatever environment a run of sluice starts from, sluice's entries decide where its caches are and that it writes them. A host's own entry that sets one of those variables fails evaluation, with a message that names the variable and the switch that keeps both caches the host's own. A second definition of one variable leaves the winner to the order of the entries, which no host reads.

This follows `the-module-gives-each-tool-the-settings-the-set-knows`: the folder, the sockets and the package are facts the set knows once it runs the servers, so the set gives them, through sluice's own option (`each-tools-module-writes-its-own-file-from-one-option-per-key`).

### Decision 6: one shared file for both platforms

`nix/modules/caches.nix` is a module that `darwin.nix` and `nixos.nix` import, as they import `collector.nix`. It declares `services.boomdrive.caches.enable`, `dir`, `sccache.package` and `sccache.size`, and gives sluice's entries, the login lines, the assertions, and each server's environment and program as data. `darwin.nix` and `nixos.nix` each set the default `dir` from the set's user's home, and declare the two jobs from that data.

The folder's default is `~/Library/Caches/boomdrive` on nix-darwin and `~/.cache/boomdrive` on NixOS, under the set's user's home. The sockets lie beside the compiler cache folder and not in it, so sccache's folder holds only its entries. A socket's path is at most 103 bytes, macOS's `sun_path` of 104 less its end byte. A longer path fails evaluation, naming `services.boomdrive.caches.dir`. `sccache.size` is `20G` by default, the size of the family's host. `sccache.package` is the system's `pkgs.sccache`.

## Risks / Trade-offs

- [A place's run and the queue's run differ in a variable that a task declares as an input, or in a tool's version] → The keys differ and the place misses. moon holds no absolute path in a key. Ops counts places' hits on the family's host once it takes the release, as on 2026-12-03.
- [sccache keys a compile by its paths] → The registry's crates compile alike in every place and hit. A repository's own crates are keyed by the place's path, miss, and build into the place's own `target`.
- [The queue's server is down when a run of sluice compiles] → The run's client starts a server on the queue's socket, detached, which reads and writes as sluice's entry says. The job's next start removes that socket and serves a new one at the path. The detached server then has no client, and ends once it is idle for sccache's default time. Ops sees such a server as an `sccache` whose parent is `launchd` or `systemd` and that no job names.
- [Drives share one compiler cache folder] → A hit needs inputs identical byte for byte, so a place finds only a compile of what it already has. Nothing leaves the host. Neither server waits on a drive (`no-drive-delays-another-drives-work`).
- [A place keeps no moon results of its own] → A task that the queue never ran runs again in the place. Its compiles stay incremental in the place's own build folders.

## Migration Plan

1. A host takes the release. With the runner and sluice on, the switch is on.
2. A host whose own configuration declares sluice's compiler cache or moon's cache fails evaluation, naming the variable. It drops those entries from `services.sluice.settings.caches`, or sets `services.boomdrive.caches.enable = false` to keep them its own.
3. After the switch, the host stops the compiler cache server that its clients started: `SCCACHE_SERVER_UDS=<its old socket> sccache --stop-server`. Its old folder can go.
4. The set's folder starts empty. The first runs of sluice fill it, and the places read it from then on.

The commit that changes the modules carries these steps in its footer, `Host-move:`, so the release's notes name them (`each-release-names-each-tools-least-version`).

Rollback: `services.boomdrive.caches.enable = false` takes the jobs, the entries and the lines away at the next switch. The folder stays until the host removes it.
