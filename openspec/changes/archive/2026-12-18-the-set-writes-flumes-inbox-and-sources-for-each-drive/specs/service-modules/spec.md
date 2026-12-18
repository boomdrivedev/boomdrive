# Spec Delta

## ADDED Requirements

### Requirement: Where the modules tick a drive's millpond, Flume's configuration names the inbox and those drives

Where `services.flume.enable` is on, with the set's switch or without, and the modules write millpond's host configuration, they SHALL give `services.flume.settings.host.inbox = "millpond"` and `services.flume.settings.host.sources`, the drives `services.boomdrive.millpond.drives` names, in order, for Flume's module to write, so flume host records each standing follow of those drives as a source of the drive's settings (`a-drive-follows-releases-by-one-choice-and-one-yes@46f567924b04`).

#### Scenario: The inbox and sources with the set's switch

- **WHEN** a system turns on `services.boomdrive` and names the drives `home` and `work`
- **THEN** Flume's `settings.host.inbox` is `millpond` and its `settings.host.sources` is `[ "home" "work" ]`, and the system fails no assertion, on nix-darwin and on NixOS

#### Scenario: The inbox and sources without the set's switch

- **WHEN** a system leaves `services.boomdrive` off, turns on `services.flume` and `services.boomdrive.millpond`, and names the drive `home`
- **THEN** Flume's `settings.host.inbox` is `millpond` and its `settings.host.sources` is `[ "home" ]`, and the system fails no assertion, on nix-darwin and on NixOS

#### Scenario: flume host finds the set's millpond

- **WHEN** a system turns on `services.boomdrive` and names the drive `home`
- **THEN** the system profile holds the set's `millpond`, and the `PATH` of flume host's service names `/run/current-system/sw/bin`: the `EnvironmentVariables` of the launchd agent `flume-host` on nix-darwin, and the environment of the systemd user service `flume-host` on NixOS

### Requirement: A host that ticks no drive's millpond gets neither key

Where the modules write no host configuration of millpond's, with no drive named, millpond's switch off or its package `null`, or where Flume is off, they SHALL give neither `services.flume.settings.host.inbox` nor `services.flume.settings.host.sources`.

#### Scenario: No drive, no inbox

- **WHEN** a system turns on `services.boomdrive` and names no drive
- **THEN** Flume's `settings.host` holds neither `inbox` nor `sources`, on nix-darwin and on NixOS

#### Scenario: No millpond, no inbox

- **WHEN** a system turns on `services.boomdrive`, names the drive `home` and sets `services.boomdrive.millpond.enable = false`, and again with `services.boomdrive.millpond.package = null`
- **THEN** Flume's `settings.host` holds neither `inbox` nor `sources`, on nix-darwin and on NixOS

#### Scenario: No Flume, no inbox

- **WHEN** a system turns on `services.boomdrive`, names the drive `home` and sets `services.flume.enable = false`
- **THEN** Flume's `settings.host` holds neither `inbox` nor `sources`, on nix-darwin and on NixOS

### Requirement: A host's own inbox or sources wins whole

The modules SHALL give `inbox` and `sources` each as a default, so a host's own `services.flume.settings.host.inbox` or `services.flume.settings.host.sources` wins whole. A host that ticks a drive whose sources another host of the drive runs names its own `sources` without that drive.

#### Scenario: A host's own sources

- **WHEN** a system turns on `services.boomdrive`, names the drives `home` and `work`, and sets `services.flume.settings.host.sources = [ "work" ]`
- **THEN** Flume's `settings.host.sources` is `[ "work" ]` and its `settings.host.inbox` is `millpond`, and the system fails no assertion, on nix-darwin and on NixOS

#### Scenario: A host that runs no drive's sources

- **WHEN** a system turns on `services.boomdrive`, names the drive `home`, and sets `services.flume.settings.host.sources = [ ]`
- **THEN** Flume's `settings.host.sources` is `[ ]`, and the system fails no assertion, on nix-darwin and on NixOS

### Requirement: The signed copy gives the version its package installed

Each activation that keeps the signed copy SHALL keep `flume.version` beside it, the same bytes as `<package>/bin/flume.version`, put in place before `flume.source` is written, so the copy that flume host's agent runs gives the version its package installed (`a-tool-reads-its-version-from-the-package-that-installed-it@d44b4debc5ef`). Where the package holds no `bin/flume.version`, the step SHALL leave no `flume.version` in the folder.

#### Scenario: A new build with its version

- **WHEN** the step runs for a program other than the one `flume.source` names, and `bin/flume.version` beside the program says `0.57.1`
- **THEN** `flume.version` beside the copy says `0.57.1`, and it is in place before `flume.source` is written

#### Scenario: The same build with another version beside it

- **WHEN** the step runs for the program `flume.source` names, the copy is signed with the identity, and `flume.version` beside it is missing or says `0.55.0` while the package's says `0.57.1`
- **THEN** it signs nothing, writes `flume.version` as the package's, `0.57.1`, changes no other file, and says one line naming it

#### Scenario: A package that names no version

- **WHEN** the step runs for a program with no `flume.version` beside it, and `flume.version` from an earlier build is beside the copy
- **THEN** no `flume.version` is in the folder once the step ends

#### Scenario: A version not put in place

- **WHEN** the step runs for a new build and `flume.version` cannot be put in place
- **THEN** `flume.source` is not written, no other file is left in the folder, and the step says one line with the words of what failed and exits 1, so the agent runs the package's own flume

## MODIFIED Requirements

### Requirement: On nix-darwin flume host keeps one code identity across builds

Wherever Flume's module declares its agent `flume-host`, each activation SHALL, as root and before nix-darwin loads its agents, keep a copy of `<package>/bin/flume` at `/Library/Application Support/Boomdrive/flume`, signed with the host's code-signing identity under the identifier `flume`, and name its program in `flume.source` beside it. It SHALL make a copy only where none is there, or where it was made from another program or is not signed with the identity.

#### Scenario: The step runs before the agents load

- **WHEN** a nix-darwin system turns on `services.boomdrive`
- **THEN** `system.activationScripts.extraActivation.text` runs `activate.sh sign` with `/Library/Keychains/System.keychain`, `/Library/Application Support/Boomdrive` and Flume's package's `bin/flume`, its failure stopping nothing, and `postActivation.text` runs no `sign`

#### Scenario: A new build

- **WHEN** the step runs for a program other than the one `flume.source` names
- **THEN** it copies the program, signs the copy by the identity's SHA-1 with `--identifier flume`, `--timestamp=none` and the keychain, removes `flume.source`, puts the copy at `flume` by a rename, puts `flume.version` in place as the package's, then writes the program's path to `flume.source`, and says one line naming the program

#### Scenario: The same build

- **WHEN** the step runs for the program `flume.source` names, the copy is signed with the identity, and `flume.version` beside it is the same bytes as the package's, or neither is there
- **THEN** it signs nothing, changes no file and says nothing

#### Scenario: A copy signed with another identity

- **WHEN** the step runs for the program `flume.source` names, and the copy is not signed with the identity
- **THEN** it signs a new copy, as for a new build
