# Spec Delta

## MODIFIED Requirements

### Requirement: The Boomdrive module turns on Flume's, sluice's and timber's modules and leaves crew's to the host

With `services.boomdrive.enable`, the modules SHALL set `services.flume.enable`, `services.sluice.enable`, `services.sluice.daemon.enable` and `services.timber.enable` true by default, a host's own value winning, so sluice's own module keeps `sluice daemon` running for the user who runs sluice (Boom: `the-service-manager-starts-each-resident`). They SHALL leave `services.crew.enable` to the host, and, without the runner, `services.sluice.daemon.enable` too. On NixOS, wherever the host names `services.boomdrive.user`, with the runner or without, they SHALL set `services.flume.user`, `services.sluice.user`, `services.crew.user` and `services.timber.user` to it by default, a host's own value winning.

#### Scenario: A host with the runner alone

- **WHEN** a system turns on `services.boomdrive` and sets no option of Flume's, sluice's, crew's or timber's
- **THEN** `services.flume.enable`, `services.sluice.enable`, `services.sluice.daemon.enable` and `services.timber.enable` are true, `services.crew.enable` is false, and the system fails no assertion, on nix-darwin and on NixOS

#### Scenario: sluice's daemon kept with the runner

- **WHEN** a system turns on `services.boomdrive` and sets no option of sluice's
- **THEN** sluice's settings say `[daemon] managed = true`, nix-darwin's system declares the launchd user agent `sluice`, whose program runs `sluice daemon`, and NixOS's the systemd user service `sluice` for `alice`, who lingers

#### Scenario: A host that keeps sluice's daemon off

- **WHEN** a system turns on `services.boomdrive` and sets `services.sluice.daemon.enable = false`
- **THEN** `services.sluice.daemon.enable` is false, sluice's module is on, and the system declares no service of sluice's daemon, on nix-darwin and on NixOS

#### Scenario: sluice's daemon without the runner

- **WHEN** a system leaves `services.boomdrive` off and turns on sluice's module, naming no option of its daemon
- **THEN** `services.sluice.daemon.enable` is false, on nix-darwin and on NixOS

#### Scenario: A host that keeps its own Flume file

- **WHEN** a system turns on `services.boomdrive` and sets `services.flume.enable = false`
- **THEN** its activation links no file of Flume's, and its system profile holds no Flume of the set's

#### Scenario: The tools' user on NixOS

- **WHEN** the NixOS module is enabled for `alice`, with crew turned on with its host, its drives and its hosts, and again with `services.sluice.user = "bob"`
- **THEN** Flume's, sluice's, crew's and timber's `user` are `alice` in the first, and sluice's is `bob` in the second

#### Scenario: The tools' user without the runner

- **WHEN** a NixOS system leaves `services.boomdrive` off, sets `services.boomdrive.user = "alice"`, and turns on Flume's and sluice's modules, naming neither's user
- **THEN** Flume's and sluice's `user` are `alice`, and the system fails no assertion
