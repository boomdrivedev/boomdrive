# Spec Delta

## ADDED Requirements

### Requirement: The runner's switch keeps the host's check caches

`services.boomdrive.caches.enable` SHALL be true by default where `services.boomdrive.enable` is on and sluice's module is on with a package, a host's own value winning. Without the runner, or without sluice's module or its package, it SHALL be false by default (Boom: `a-places-checks-share-the-hosts-caches-with-the-merge-queue`).

#### Scenario: The caches kept with the runner

- **WHEN** a system turns on `services.boomdrive` and sets no option of `services.boomdrive.caches`
- **THEN** `services.boomdrive.caches.enable` is true, on nix-darwin and on NixOS

#### Scenario: A host that keeps its caches its own

- **WHEN** a system turns on `services.boomdrive` and sets `services.boomdrive.caches.enable = false`
- **THEN** `services.boomdrive.caches.enable` is false, on nix-darwin and on NixOS

#### Scenario: No caches without the runner or sluice

- **WHEN** a system leaves `services.boomdrive` off and turns on sluice's module, or turns on `services.boomdrive` and sets `services.sluice.package = null`
- **THEN** `services.boomdrive.caches.enable` is false, on nix-darwin and on NixOS

### Requirement: The caches' folder is under the set's user's home

`services.boomdrive.caches.dir` SHALL be `<home>/Library/Caches/boomdrive` on nix-darwin and `<home>/.cache/boomdrive` on NixOS by default, `<home>` the set's user's home. The compiler cache SHALL be `<dir>/sccache`, the queue's server's socket `<dir>/sccache-queue.sock` and the places' server's socket `<dir>/sccache-places.sock`. A `dir` that is not absolute, or a socket's path longer than 103 bytes, SHALL fail evaluation, naming `services.boomdrive.caches.dir`.

#### Scenario: The folder on nix-darwin

- **WHEN** a nix-darwin system whose primary user is `alice`, at home in `/Users/alice`, turns on `services.boomdrive`
- **THEN** `services.boomdrive.caches.dir` is `/Users/alice/Library/Caches/boomdrive`

#### Scenario: The folder on NixOS

- **WHEN** a NixOS system whose `services.boomdrive.user` is `alice`, at home in `/home/alice`, turns on `services.boomdrive`
- **THEN** `services.boomdrive.caches.dir` is `/home/alice/.cache/boomdrive`

#### Scenario: A folder too deep for a socket

- **WHEN** a system turns the caches on with a `dir` whose places' socket path is 104 bytes or longer, or with the `dir` `caches/boomdrive`
- **THEN** evaluation fails, naming `services.boomdrive.caches.dir`, on nix-darwin and on NixOS

### Requirement: The service manager runs the queue's compiler cache server

With the caches on, the modules SHALL run the sccache of `services.boomdrive.caches.sccache.package`, the system's `pkgs.sccache` by default, as a server in the foreground of a job kept alive by the service manager, as the set's user: the launchd user agent `boomdrive-sccache-queue` on nix-darwin and the systemd user service `boomdrive-sccache-queue` on NixOS. The server SHALL read and write the compiler cache, on the queue's socket, and never stop for idling.

#### Scenario: The queue's server on nix-darwin

- **WHEN** a nix-darwin system turns the caches on
- **THEN** it declares the launchd user agent `boomdrive-sccache-queue`, kept alive and run at load, whose program runs the package's `sccache` with `SCCACHE_START_SERVER` and `SCCACHE_NO_DAEMON` `1`, `SCCACHE_DIR` the compiler cache, `SCCACHE_SERVER_UDS` the queue's socket, `SCCACHE_LOCAL_RW_MODE` `READ_WRITE`, `SCCACHE_CACHE_SIZE` `services.boomdrive.caches.sccache.size`, `20G` by default, and `SCCACHE_IDLE_TIMEOUT` `0`

#### Scenario: The queue's server on NixOS

- **WHEN** a NixOS system turns the caches on, its `services.boomdrive.user` `alice`
- **THEN** it declares the systemd user service `boomdrive-sccache-queue`, wanted by `default.target`, for `alice` alone, restarted always, with the same program and environment

### Requirement: The service manager runs the places' read-only compiler cache server

With the caches on, the modules SHALL run a second sccache server the same way, `boomdrive-sccache-places`, over the same compiler cache on the places' socket, which only reads the cache and writes nothing to it.

#### Scenario: The places' server

- **WHEN** a system turns the caches on
- **THEN** it declares the launchd user agent `boomdrive-sccache-places` on nix-darwin and the systemd user service `boomdrive-sccache-places` on NixOS, each running the package's `sccache` with `SCCACHE_START_SERVER` and `SCCACHE_NO_DAEMON` `1`, `SCCACHE_DIR` the compiler cache, `SCCACHE_SERVER_UDS` the places' socket, `SCCACHE_LOCAL_RW_MODE` `READ_ONLY` and `SCCACHE_IDLE_TIMEOUT` `0`

### Requirement: Every run of sluice writes the host's check caches

With the caches on, `services.sluice.settings.caches` SHALL hold the set's compiler cache entry and its moon cache entry beside each entry the host gives, so every run of sluice, a candidate's or a session's, reads and writes both caches.

#### Scenario: The compiler cache's entry

- **WHEN** a system turns the caches on
- **THEN** sluice's caches hold an entry whose `dir` is the compiler cache, whose `socket` is the queue's socket, and whose `env` is `RUSTC_WRAPPER`, the package's `sccache`, `SCCACHE_DIR`, the compiler cache, `SCCACHE_SERVER_UDS`, the queue's socket, and `SCCACHE_LOCAL_RW_MODE`, `READ_WRITE`, and no other key, on nix-darwin and on NixOS

#### Scenario: moon's cache's entry

- **WHEN** a system turns the caches on, the set's user's home `/home/alice`
- **THEN** sluice's caches hold an entry whose `dir` is `/home/alice/.moon/cache/shared`, with no `socket`, and whose `env` is `MOON_CACHE_SHARED_WORKTREE_CACHE`, `true`, and `MOON_CACHE`, `read-write`, and no other key

#### Scenario: A host's other caches beside the set's

- **WHEN** a system turns the caches on and gives sluice's caches an entry whose `dir` is `/home/alice/.cargo` and whose `env` is empty
- **THEN** sluice's caches hold that entry and both of the set's, on nix-darwin and on NixOS

### Requirement: A host's own entry for the set's caches fails evaluation

With the caches on, an entry of `services.sluice.settings.caches` other than the set's two whose `env` names `RUSTC_WRAPPER`, `SCCACHE_DIR`, `SCCACHE_SERVER_UDS`, `SCCACHE_LOCAL_RW_MODE`, `MOON_CACHE` or `MOON_CACHE_SHARED_WORKTREE_CACHE` SHALL fail evaluation, naming the variable and `services.boomdrive.caches.enable`.

#### Scenario: A host's own compiler cache

- **WHEN** a system turns the caches on and gives sluice's caches an entry whose `env` sets `RUSTC_WRAPPER`
- **THEN** evaluation fails, naming `RUSTC_WRAPPER` and `services.boomdrive.caches.enable`, on nix-darwin and on NixOS

#### Scenario: A host's own moon cache

- **WHEN** a system turns the caches on and gives sluice's caches an entry whose `env` sets `MOON_CACHE_SHARED_WORKTREE_CACHE`
- **THEN** evaluation fails, naming `MOON_CACHE_SHARED_WORKTREE_CACHE` and `services.boomdrive.caches.enable`

#### Scenario: The host's own caches with the switch off

- **WHEN** a system turns on `services.boomdrive`, sets `services.boomdrive.caches.enable = false`, and gives sluice's caches an entry whose `env` sets `RUSTC_WRAPPER`
- **THEN** the system evaluates, and sluice's caches hold that entry alone

### Requirement: Every login of the set's user reads the check caches and writes none

With the caches on, the modules SHALL put lines in `environment.extraInit` that, in a login shell whose `HOME` is the set's user's home, export `MOON_CACHE_SHARED_WORKTREE_CACHE=true` and `MOON_CACHE=read`, and, where the places' socket is a socket, `RUSTC_WRAPPER` the package's `sccache`, `SCCACHE_DIR` the compiler cache, `SCCACHE_SERVER_UDS` the places' socket and `SCCACHE_LOCAL_RW_MODE=READ_ONLY`. A shell of another `HOME` SHALL keep its environment.

#### Scenario: The lines in every login

- **WHEN** a system turns the caches on
- **THEN** its `environment.extraInit` holds the lines, with the set's user's home, the compiler cache, the places' socket and the package's `sccache`, on nix-darwin and on NixOS

#### Scenario: The set's user, its places' server answering

- **WHEN** the lines run under `sh` with `HOME` the set's user's home and a socket at the places' socket's path
- **THEN** they export `MOON_CACHE_SHARED_WORKTREE_CACHE` `true`, `MOON_CACHE` `read`, `RUSTC_WRAPPER`, `SCCACHE_DIR`, `SCCACHE_SERVER_UDS` the places' socket and `SCCACHE_LOCAL_RW_MODE` `READ_ONLY`

#### Scenario: The set's user, no places' server

- **WHEN** the lines run under `sh` with `HOME` the set's user's home and nothing at the places' socket's path
- **THEN** they export `MOON_CACHE_SHARED_WORKTREE_CACHE` and `MOON_CACHE` alone, and leave `RUSTC_WRAPPER` and every `SCCACHE_` variable as they were

#### Scenario: Another user

- **WHEN** the lines run under `sh` with another `HOME`
- **THEN** they leave every variable as it was

### Requirement: With the caches off, the set keeps none of them

With `services.boomdrive.caches.enable` off, the modules SHALL declare no job of a compiler cache server, give sluice's caches no entry of their own, and put no line of the caches in `environment.extraInit`.

#### Scenario: The caches off

- **WHEN** a system turns on `services.boomdrive` and sets `services.boomdrive.caches.enable = false`
- **THEN** it declares no launchd user agent and no systemd user service named `boomdrive-sccache-queue` or `boomdrive-sccache-places`, sluice's caches hold no entry of the set's, and its `environment.extraInit` names no `SCCACHE_` or `MOON_CACHE` variable, on nix-darwin and on NixOS

### Requirement: The README's example of the caches is a file a case evaluates

The README's **Installing with nix** SHALL show the caches' options by its own copy of `nix/tests/examples/caches.nix`, a host's configuration that keeps the set's caches with a larger compiler cache and keeps one cache of its own beside them, and a case SHALL evaluate that file on each platform.

#### Scenario: The example evaluates

- **WHEN** a system imports `nix/tests/examples/caches.nix` beside the set's modules, on nix-darwin and on NixOS
- **THEN** it evaluates with the caches on, the queue's server's `SCCACHE_CACHE_SIZE` the example's size, and sluice's caches holding the example's own entry and both of the set's
