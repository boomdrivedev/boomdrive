# Spec Delta

## ADDED Requirements

### Requirement: The modules install boom by its own switch, replaceable or dropped

boom's own module SHALL install boom and load its plugin only where the host sets `services.boom.enable`, with the runner or without. The runner's switch SHALL NOT turn it on. The modules SHALL set `services.boom.package` and `services.boom.plugin` to the set's `boom` and `boom-claude-plugin` by default, a host's own value winning and `null` installing none. The Boomdrive module SHALL write no file of boom's.

#### Scenario: No boom with the runner alone

- **WHEN** a system turns on `services.boomdrive` and sets no option of boom's
- **THEN** `services.boom.enable` is false, its system profile holds no set's `boom` and no `share/boom`, and its `environment.extraInit` names no folder of boom's, on nix-darwin and on NixOS

#### Scenario: boom's package and plugin are the set's

- **WHEN** a system imports the platform's module and names no package or plugin of boom's, with the runner and again without it
- **THEN** `services.boom.package` is the set's `boom` and `services.boom.plugin` the set's `boom-claude-plugin`, each by the store path the set gives, on nix-darwin and on NixOS

#### Scenario: boom turned on with the runner

- **WHEN** a system turns on `services.boomdrive` and `services.boom`
- **THEN** it fails no assertion, its system profile holds the set's `boom` and the set's `boom-claude-plugin` at `share/boom/claude-code`, and its `environment.extraInit` puts `/run/current-system/sw/share/boom/claude-code` on `CLAUDE_CODE_PLUGIN_DIRS`, on nix-darwin and on NixOS

#### Scenario: boom turned on without the runner

- **WHEN** a system leaves `services.boomdrive` off and turns on `services.boom` alone, on nix-darwin with no primary user and on NixOS with no `services.boomdrive.user`
- **THEN** it fails no assertion, its system profile holds the set's `boom` and its plugin's link and no other package of the set's, and its activation runs no step of the set's as a user, on nix-darwin and on NixOS

#### Scenario: A host's own boom

- **WHEN** a system turns on `services.boom` and gives `services.boom.package` and `services.boom.plugin` a boom and a plugin of the host's own, of one version
- **THEN** its system profile holds them and neither the set's `boom` nor the set's `boom-claude-plugin`, on nix-darwin and on NixOS

#### Scenario: No boom of the set's

- **WHEN** a system turns on `services.boom` and sets `services.boom.package` to `null`
- **THEN** it evaluates, its system profile holds no `boom`, and it still holds the set's `boom-claude-plugin` at `share/boom/claude-code`, on nix-darwin and on NixOS

#### Scenario: No plugin of boom's

- **WHEN** a system turns on `services.boom` and sets `services.boom.plugin` to `null`
- **THEN** its system profile holds the set's `boom` and no `share/boom`, and its `environment.extraInit` names no folder of boom's, on nix-darwin and on NixOS

### Requirement: The Claude Code step leaves boom's plugin to boom's module

Where the runner and Flume are on, the activation's Claude Code step SHALL be given no plugin of boom's to install or to remove, whether `services.boom.enable` is on or off. boom's own module alone SHALL load boom's plugin, so Claude Code loads it once in each session.

#### Scenario: boom turned on with the runner and crew

- **WHEN** a system turns on `services.boomdrive`, `services.crew` and `services.boom`, and sets no package `null`
- **THEN** the step installs `flume`, `sluice`, `sluice-board`, `crew`, `timber`, `worktrunk`, `pendingyou` and `plannotator`, removes none, and names no plugin of boom's, on nix-darwin and on NixOS

## MODIFIED Requirements

### Requirement: The modules bring each tool's own module

`darwinModules.default` and `nixosModules.default`, each the same value as the platform's `boomdrive`, SHALL import the runner's module and the modules of Flume, sluice, crew, timber and boom, each as its tool's flake gives it at the release tag the lock names. Each option of each tool's `services.<tool>` SHALL be declared in that tool's input; this tree SHALL declare one again only to add to its submodule type a module giving facts the set knows (core.57).

#### Scenario: Each tool's options are its own flake's

- **WHEN** a system imports the platform's `default` module
- **THEN** every option of `services.flume`, `services.sluice`, `services.crew`, `services.timber` and `services.boom` is declared in a file of that tool's input; none is declared again in a file of this tree but `services.crew.settings` and its `drives`, each in `nix/modules/crew-drives.nix`, setting no description, default or example; and every other option of crew's settings, and every option of a drive of crew's, is declared in crew's input alone, on nix-darwin and on NixOS

### Requirement: The flake re-exports each tool's module

The flake SHALL give each of Flume's, sluice's, crew's, timber's and boom's modules, as that tool's flake gives it, as `darwinModules.<tool>` and `nixosModules.<tool>`, beside `boomdrive` and `default`.

#### Scenario: The tools' modules re-exported

- **WHEN** the flake's `darwinModules` and `nixosModules` are listed, and a system imports the platform's `sluice` module alone
- **THEN** each gives `boom`, `boomdrive`, `crew`, `default`, `flume`, `sluice` and `timber`, and the system declares `services.sluice` from sluice's input and no `services.boomdrive`

### Requirement: The Boomdrive module is taken once however often it is imported

The platform's `boomdrive` module SHALL carry the key `github:agentplot/boomdrive#<platform>Modules.boomdrive`, so a system that imports it more than once, as `default` and as `boomdrive`, takes it and the tools' modules it imports once. A system that imports the platform's `default` module and timber's or boom's flake's own module for the platform SHALL take that tool's module once.

#### Scenario: Imported twice

- **WHEN** a system imports the platform's `default` module and its `boomdrive` module
- **THEN** it evaluates, failing no assertion, on nix-darwin and on NixOS

#### Scenario: timber's own module beside the set's

- **WHEN** a system turns on `services.boomdrive`, importing the platform's `default` module and timber's flake's own `darwinModules.timber` or `nixosModules.timber`
- **THEN** it evaluates, failing no assertion, on nix-darwin and on NixOS

#### Scenario: boom's own module beside the set's

- **WHEN** a system turns on `services.boomdrive` and `services.boom`, importing the platform's `default` module and boom's flake's own `darwinModules.boom` or `nixosModules.boom`
- **THEN** it evaluates, failing no assertion, and its system profile holds the set's `boom` once, on nix-darwin and on NixOS

### Requirement: Without the runner, the modules install only the tools the host turns on

A system that imports the platform's module and leaves `services.boomdrive` off SHALL get from the set only the tools it turns on, each by its own module's `enable` or by the Boomdrive module's switch for it, each as its `package`, and their herdr plugins. With none turned on, its system profile SHALL hold no package of the set's, and its activation SHALL run no step of the set's as a user.

#### Scenario: Nothing turned on

- **WHEN** a system imports the platform's module, leaves `services.boomdrive` off and turns on no tool, on nix-darwin with no primary user and on NixOS with no `services.boomdrive.user`
- **THEN** it evaluates, failing no assertion, its system profile holds no package of the set's, and its activation runs no step of the set's as a user, on nix-darwin and on NixOS

#### Scenario: Only the tools turned on

- **WHEN** a system leaves `services.boomdrive` off and turns on Flume's module and `services.boomdrive.herdr.enable`, with `services.boomdrive.user = "alice"` on NixOS
- **THEN** its system profile holds the set's `flume` and `herdr` and no other package of the set's, and its activation links the set's `flume-herdr-plugin` alone, on nix-darwin and on NixOS

#### Scenario: Every tool turned on without the runner

- **WHEN** a system leaves `services.boomdrive` off and turns on Flume's, sluice's, crew's, timber's and boom's modules and every switch of the Boomdrive module's, naming no package, with `services.boomdrive.user = "alice"` on NixOS
- **THEN** its system profile holds the set's `flume`, `sluice`, `crew`, `timber`, `boom`, `herdr`, `rex`, `ghostty`, `boomdrive-launcher`, `portless`, `worktrunk`, `pendingyou`, `plannotator` and `plannotator-tui`, each by the store path the set gives, and no `boomdrive`, on nix-darwin and on NixOS
