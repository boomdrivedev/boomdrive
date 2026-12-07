## ADDED Requirements

### Requirement: Each interval job of the set ends a run at its bound

Each job of the set's that the service manager starts on a timer SHALL end a run once it passes its bound, writing one line with the time in its log, so the next interval starts a fresh run. On NixOS, systemd's own limit SHALL end it. On nix-darwin, interval-bound.sh's lines, held in its plist and run by `/bin/sh`, SHALL end it, running no program from the Nix store. A run's processes SHALL have the job's grace after TERM before KILL.

#### Scenario: Each interval job of the set ends a run at its bound

- **WHEN** a system turns on `services.boomdrive`, its check caches and an inbox
- **THEN** on nix-darwin each launchd job named `boomdrive-*` that launchd starts on a timer, the refresh and the tick among them, runs `/bin/sh -c` with interval-bound.sh's lines, its name, its bound, its grace and its line; and on NixOS each service that a timer named `boomdrive-*` starts sets `TimeoutStartSec` and `TimeoutStopSec` in seconds

#### Scenario: A run that hangs is ended at its bound, and the next interval runs

- **WHEN** the bound's lines run, by macOS's `/bin/sh`, a job whose first run starts a child and hangs, with a bound of 1 second, and then run it again
- **THEN** the first run and its child are ended, the job's log holds one line, the time, then that the job ran past its bound of 1 seconds, so it is ended, the first run exits 143, and the second run runs to its end and exits 0

#### Scenario: A run that ignores TERM is killed after its grace

- **WHEN** the bound's lines run a job that ignores TERM, with a bound of 1 second and a grace of 1
- **THEN** the job is killed, its log holds the one line of an ending, and the run exits 137

#### Scenario: A run within its bound ends with its own exit

- **WHEN** the bound's lines run a job that says a word and exits 3, well within its bound
- **THEN** the run exits 3, the job's log holds only its word, and no timer of the bound is left

#### Scenario: launchd's stop ends the run

- **WHEN** the bound's lines run a job, and take TERM, as launchd stops a job
- **THEN** the job takes TERM and ends, the lines exit 143, and the job's log holds no line of an ending

## MODIFIED Requirements

### Requirement: The places' server starts again when no compile runs through it

With the caches on, the modules SHALL run the places' server's refresh, `boomdrive-sccache-places-refresh`, every 300 seconds, never twice at once, with a bound of 240 seconds and a grace of 90. It SHALL wait 120 seconds at most for no compile to hold the places' lock, then hold it exclusive, ignoring TERM, while it stops the places' server with `--stop-server`, until a server answers on the places' socket again or a minute has passed. It SHALL stop no other server.

#### Scenario: The places' server's refresh

- **WHEN** a system turns the caches on
- **THEN** it declares, on nix-darwin, the launchd user agent `boomdrive-sccache-places-refresh`, started every 300 seconds, neither kept alive nor run at load, whose line, run by the bound's lines with its name, `240` and `90`, waits for `/nix/store` and runs `nix/modules/caches-refresh.sh` by `/bin/sh` with flock, the package's `sccache`, socat, the places' lock, the places' socket and `120`; and, on NixOS, the systemd user service `boomdrive-sccache-places-refresh` of type `oneshot`, for the set's user alone, wanted by nothing, with `TimeoutStartSec` `240s` and `TimeoutStopSec` `90s`, running the same, with the systemd user timer `boomdrive-sccache-places-refresh`, wanted by `timers.target`, for the set's user alone, every `300s`

#### Scenario: The refresh waits for each compile through the places' server

- **WHEN** the refresh runs while a compile holds the places' lock shared
- **THEN** it stops no server while the compile holds it, and once the compile lets it go, stops the server on the places' socket and tries the socket, holding the lock exclusive each time, and ends with the lock free

#### Scenario: The refresh holds the lock until a server answers again

- **WHEN** the refresh runs and a server answers on the places' socket only at its third try
- **THEN** it stops the server on the places' socket and tries the socket three times, holding the lock exclusive each time, and ends with the lock free

#### Scenario: The refresh with no places' server

- **WHEN** the refresh runs and no server answers its stop
- **THEN** it says that no server answers on the places' socket, tries no socket, and ends with the lock free

#### Scenario: The refresh gives up its wait for the places' lock

- **WHEN** the refresh runs, waiting 1 second at most, while a compile holds the places' lock shared
- **THEN** it stops no server, says that it gives up its wait and stops nothing, and exits 0

#### Scenario: The bound ends a refresh that waits for the lock, which stops nothing

- **WHEN** the refresh runs under its bound's lines with a bound of 1 second while a compile holds the places' lock shared
- **THEN** it stops no server, its log holds the one line of an ending, and its job exits 143

#### Scenario: The bound never cuts the stop and the start again short

- **WHEN** the refresh runs under its bound's lines with a bound of 1 second, and a server answers on the places' socket only at its third try
- **THEN** it stops the server and tries the socket three times, holding the lock exclusive each time, says that the server started again, its log holds the one line of an ending, its job exits 0, and the lock is free

### Requirement: The service manager ticks each inbox millpond's configuration names

With millpond's switch on, its package, and an inbox named, the modules SHALL declare one job of the set's user, `boomdrive-millpond-tick`, which the service manager starts every 60 seconds and never twice at once, with a bound of 600 seconds and a grace of 10: a launchd user agent on nix-darwin, a oneshot user service with a user timer on NixOS. Each start SHALL run `millpond tick --inbox <name> --json` once for each inbox, in order (the-service-manager-ticks-millpond).

#### Scenario: The tick on nix-darwin

- **WHEN** a nix-darwin system turns on `services.boomdrive` and names the inboxes `home` and `work`
- **THEN** it declares the launchd user agent `boomdrive-millpond-tick`, started every 60 seconds, neither kept alive nor run at load, whose line, run by the bound's lines with its name, `600` and `10`, waits for `/nix/store` and ticks `home`, then `work`, with the installed millpond

#### Scenario: The tick on NixOS

- **WHEN** a NixOS system turns on `services.boomdrive` for `alice` and names the inboxes `home` and `work`
- **THEN** it declares the systemd user service `boomdrive-millpond-tick` of type `oneshot`, for `alice` alone, with `TimeoutStartSec` `600s` and `TimeoutStopSec` `10s`, ticking `home`, then `work`, and the user timer `boomdrive-millpond-tick`, wanted by `timers.target`, for `alice` alone, every `60s`

#### Scenario: No inbox, no tick

- **WHEN** a system turns on `services.boomdrive` and names no inbox, or sets `services.boomdrive.millpond.enable = false` and names inboxes
- **THEN** it declares no job `boomdrive-millpond-tick`, on nix-darwin and on NixOS
