# Spec Delta

## ADDED Requirements

### Requirement: The runner's switch keeps sluice's daemon running

With `services.boomdrive.enable`, the modules SHALL set `services.sluice.daemon.enable` true by default, a host's own value winning, so sluice's own module keeps `sluice daemon` running for the user who runs sluice (Boom: `the-service-manager-starts-each-resident`). Without the runner, they SHALL leave it to the host.

#### Scenario: sluice's daemon kept with the runner

- **WHEN** a system turns on `services.boomdrive` and sets no option of sluice's
- **THEN** `services.sluice.daemon.enable` is true, sluice's settings say `[daemon] managed = true`, nix-darwin's system declares the launchd user agent `sluice`, whose program runs `sluice daemon`, and NixOS's the systemd user service `sluice` for `alice`, who lingers

#### Scenario: A host that keeps sluice's daemon off

- **WHEN** a system turns on `services.boomdrive` and sets `services.sluice.daemon.enable = false`
- **THEN** `services.sluice.daemon.enable` is false, sluice's module is on, and the system declares no service of sluice's daemon, on nix-darwin and on NixOS

#### Scenario: sluice's daemon without the runner

- **WHEN** a system leaves `services.boomdrive` off and turns on sluice's module, naming no option of its daemon
- **THEN** `services.sluice.daemon.enable` is false and the system declares no service of sluice's daemon, on nix-darwin and on NixOS
