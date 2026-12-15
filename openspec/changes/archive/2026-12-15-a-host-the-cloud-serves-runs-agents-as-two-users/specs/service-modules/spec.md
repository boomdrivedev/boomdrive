# Spec Delta

## MODIFIED Requirements

### Requirement: The modules hold no option that installs a tool its own module installs

The modules SHALL hold no option of their own that installs a tool whose own module installs it: setting `services.boomdrive.tools` SHALL fail evaluation, naming `services.flume.package` and `services.sluice.package`. Their own options SHALL install herdr, Rex, Ghostty, worktrunk, millpond, headwater, SecretSpec and the launcher. The README's install with nix SHALL name each option that installs a tool of the set, and the shell, and no `services.boomdrive.tools`.

#### Scenario: The tools option is gone

- **WHEN** a system sets `services.boomdrive.tools = [ ]`
- **THEN** evaluation fails, naming `services.flume.package` and `services.sluice.package`

#### Scenario: The README's words

- **WHEN** the README's install with nix is read
- **THEN** it names `services.flume.package`, `services.sluice.package`, `services.boomdrive.herdr.package`, `services.boomdrive.herdr.plugins`, `services.boomdrive.rex.package`, `services.boomdrive.ghostty.package`, `services.boomdrive.worktrunk.package`, `services.boomdrive.headwater.package`, `services.boomdrive.headwater.plugin`, `services.boomdrive.secretspec.package`, `services.boomdrive.launcher.package` and `nix develop github:boomdrivedev/boomdrive`, and no `services.boomdrive.tools`, `services.crew.package` or `services.boomdrive.portless.package`

### Requirement: Without the set's switch, the modules install only the tools the host turns on

A system that imports the platform's module and leaves `services.boomdrive` off SHALL get from the set only the tools it turns on, each by its own module's `enable` or by the Boomdrive module's switch for it, each as its `package`, and their herdr plugins. With none turned on, its system profile SHALL hold no package of the set's, and its activation SHALL run no step of the set's as a user.

#### Scenario: Nothing turned on

- **WHEN** a system imports the platform's module, leaves `services.boomdrive` off and turns on no tool, on nix-darwin with no primary user and on NixOS with no `services.boomdrive.user`
- **THEN** it evaluates, failing no assertion, its system profile holds no package of the set's, and its activation runs no step of the set's as a user, on nix-darwin and on NixOS

#### Scenario: Only the tools turned on

- **WHEN** a system leaves `services.boomdrive` off and turns on Flume's module and `services.boomdrive.herdr.enable`, with `services.boomdrive.user = "alice"` on NixOS
- **THEN** its system profile holds the set's `flume` and `herdr` and no other package of the set's, and its activation links the set's `flume-herdr-plugin` alone, on nix-darwin and on NixOS

#### Scenario: Every tool turned on without the runner

- **WHEN** a system leaves `services.boomdrive` off and turns on Flume's, sluice's, timber's and boom's modules and every switch of the Boomdrive module's, naming no package, with `services.boomdrive.user = "alice"` on NixOS
- **THEN** its system profile holds the set's `flume`, `sluice`, `timber`, `boom`, `herdr`, `rex`, `ghostty`, `boomdrive-launcher`, `worktrunk`, `headwater` and `secretspec`, each by the store path the set gives, and no `boomdrive`, on nix-darwin and on NixOS
