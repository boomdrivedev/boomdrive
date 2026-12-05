## MODIFIED Requirements

### Requirement: The service manager runs the places' read-only compiler cache server

With the caches on, the modules SHALL run a second sccache server the same way, `boomdrive-sccache-places`, over the same compiler cache on the places' socket, which only reads the cache and writes nothing to it. Its size SHALL be twice `services.boomdrive.caches.sccache.size`, so its listing of the compiler cache removes no entry that the queue's server keeps.

#### Scenario: The places' server

- **WHEN** a system turns the caches on
- **THEN** it declares the launchd user agent `boomdrive-sccache-places` on nix-darwin and the systemd user service `boomdrive-sccache-places` on NixOS, each running the package's `sccache` with `SCCACHE_START_SERVER` and `SCCACHE_NO_DAEMON` `1`, `SCCACHE_DIR` the compiler cache, `SCCACHE_SERVER_UDS` the places' socket, `SCCACHE_LOCAL_RW_MODE` `READ_ONLY`, `SCCACHE_IDLE_TIMEOUT` `0` and `SCCACHE_CACHE_SIZE` `40G`, twice the default size

### Requirement: Every login of the set's user reads the check caches and writes none

With the caches on, the modules SHALL put lines in `environment.extraInit` that, in a login shell whose `HOME` is the set's user's home, export `MOON_CACHE_SHARED_WORKTREE_CACHE=true` and `MOON_CACHE=read`, and, where the places' socket is a socket, `RUSTC_WRAPPER` rustc's wrapper `boomdrive-sccache-places`, `SCCACHE_DIR` the compiler cache, `SCCACHE_SERVER_UDS` the places' socket and `SCCACHE_LOCAL_RW_MODE=READ_ONLY`. The wrapper SHALL run the package's `sccache` while it holds the places' lock, `<dir>/sccache-places.lock`, shared, closing the lock's descriptor in `sccache`. A shell of another `HOME` SHALL keep its environment.

#### Scenario: The lines in every login

- **WHEN** a system turns the caches on
- **THEN** its `environment.extraInit` holds the lines, with the set's user's home, rustc's wrapper, the compiler cache and the places' socket, and the wrapper is a `/bin/sh` script that ends `exec <flock> -s -o <dir>/sccache-places.lock <the package's sccache> "$@"`, on nix-darwin and on NixOS

#### Scenario: The set's user, its places' server answering

- **WHEN** the lines run under `sh` with `HOME` the set's user's home and a socket at the places' socket's path
- **THEN** they export `MOON_CACHE_SHARED_WORKTREE_CACHE` `true`, `MOON_CACHE` `read`, `RUSTC_WRAPPER` rustc's wrapper, `SCCACHE_DIR`, `SCCACHE_SERVER_UDS` the places' socket and `SCCACHE_LOCAL_RW_MODE` `READ_ONLY`

#### Scenario: The set's user, no places' server

- **WHEN** the lines run under `sh` with `HOME` the set's user's home and nothing at the places' socket's path
- **THEN** they export `MOON_CACHE_SHARED_WORKTREE_CACHE` and `MOON_CACHE` alone, and leave `RUSTC_WRAPPER` and every `SCCACHE_` variable as they were

#### Scenario: Another user

- **WHEN** the lines run under `sh` with another `HOME`
- **THEN** they leave every variable as it was

### Requirement: With the caches off, the set keeps none of them

With `services.boomdrive.caches.enable` off, the modules SHALL declare no job of a compiler cache server or of the places' server's refresh, give sluice's caches no entry of their own, and put no line of the caches in `environment.extraInit`.

#### Scenario: The caches off

- **WHEN** a system turns on `services.boomdrive` and sets `services.boomdrive.caches.enable = false`
- **THEN** it declares no launchd user agent and no systemd user service named `boomdrive-sccache-queue`, `boomdrive-sccache-places` or `boomdrive-sccache-places-refresh`, and no systemd user timer named `boomdrive-sccache-places-refresh`, sluice's caches hold no entry of the set's, and its `environment.extraInit` names no `SCCACHE_` or `MOON_CACHE` variable, on nix-darwin and on NixOS

### Requirement: The README's example of the caches is a file a case evaluates

The README's **Installing with nix** SHALL show the caches' options by its own copy of `nix/tests/examples/caches.nix`, a host's configuration that keeps the set's caches with a larger compiler cache and keeps one cache of its own beside them, and a case SHALL evaluate that file on each platform.

#### Scenario: The example evaluates

- **WHEN** a system imports `nix/tests/examples/caches.nix` beside the set's modules, on nix-darwin and on NixOS
- **THEN** it evaluates with the caches on, the queue's server's `SCCACHE_CACHE_SIZE` the example's size, the places' server's twice it, and sluice's caches holding the example's own entry and both of the set's

## ADDED Requirements

### Requirement: The places' server starts again when no compile runs through it

With the caches on, the modules SHALL run the places' server's refresh, `boomdrive-sccache-places-refresh`, every 300 seconds, never twice at once. Once no compile holds the places' lock, the refresh SHALL hold it exclusive while it stops the places' server with `--stop-server`, until a server answers on the places' socket again or a minute has passed. It SHALL stop no other server.

#### Scenario: The places' server's refresh

- **WHEN** a system turns the caches on
- **THEN** it declares, on nix-darwin, the launchd user agent `boomdrive-sccache-places-refresh`, started every 300 seconds, neither kept alive nor run at load, whose program waits for `/nix/store` and runs `nix/modules/caches-refresh.sh` by `/bin/sh` with flock, the package's `sccache`, socat, the places' lock and the places' socket; and, on NixOS, the systemd user service `boomdrive-sccache-places-refresh` of type `oneshot`, for the set's user alone, wanted by nothing, running the same, with the systemd user timer `boomdrive-sccache-places-refresh`, wanted by `timers.target`, for the set's user alone, every `300s`

#### Scenario: The refresh waits for each compile through the places' server

- **WHEN** the refresh runs while a compile holds the places' lock shared
- **THEN** it stops no server while the compile holds it, and once the compile lets it go, stops the server on the places' socket and tries the socket, holding the lock exclusive each time, and ends with the lock free

#### Scenario: The refresh holds the lock until a server answers again

- **WHEN** the refresh runs and a server answers on the places' socket only at its third try
- **THEN** it stops the server on the places' socket and tries the socket three times, holding the lock exclusive each time, and ends with the lock free

#### Scenario: The refresh with no places' server

- **WHEN** the refresh runs and no server answers its stop
- **THEN** it says that no server answers on the places' socket, tries no socket, and ends with the lock free
