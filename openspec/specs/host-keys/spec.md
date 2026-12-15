# host-keys Specification

## Purpose
Where SecretSpec reads each key that a host holds for a reader or an MCP server: SecretSpec in the set by its own switch, and SecretSpec's user-global file, which the set's modules write from the provider that the host names, for the set's user and each agent user.

## Requirements

### Requirement: The modules install SecretSpec by its own switch, replaceable or dropped

`services.boomdrive.secretspec.enable` SHALL be `services.boomdrive.enable` by default, a host's own value winning. Where it is on, with the set's switch or without, the modules SHALL put `services.boomdrive.secretspec.package` in the system profile: the set's `secretspec` for the host's system by default, a host's own replacing it, and none for `null`. Where it is off, they SHALL install no SecretSpec.

#### Scenario: SecretSpec with the set's switch

- **WHEN** a system turns on `services.boomdrive` and names no SecretSpec, with `services.boomdrive.user = "alice"` on NixOS
- **THEN** the system profile holds the set's `secretspec`, on nix-darwin and on NixOS

#### Scenario: A host's own SecretSpec

- **WHEN** `services.boomdrive.secretspec.package` is a package of the host's own
- **THEN** the system profile holds it and not the set's `secretspec`, on nix-darwin and on NixOS

#### Scenario: No SecretSpec of the set's

- **WHEN** `services.boomdrive.secretspec.package` is `null`
- **THEN** the system evaluates and its profile holds no `secretspec` of the set's, on nix-darwin and on NixOS

#### Scenario: SecretSpec without the set's switch

- **WHEN** a system leaves `services.boomdrive` off and turns on `services.boomdrive.secretspec.enable`
- **THEN** its system profile holds the set's `secretspec`, on nix-darwin and on NixOS

#### Scenario: SecretSpec's switch off with the set's

- **WHEN** a system turns on `services.boomdrive` and sets `services.boomdrive.secretspec.enable = false`
- **THEN** its system profile holds no `secretspec` of the set's, on nix-darwin and on NixOS

### Requirement: The host names where SecretSpec reads

`services.boomdrive.secretspec.provider` SHALL be `null` by default. Where SecretSpec is on with a package and the host names a provider, the activation SHALL write SecretSpec's user-global file for the set's user, as that user under their home, with the set's switch or without. The file SHALL hold `[defaults]` with `provider`, the host's provider, and no other key (secretspec-reads-each-key-a-host-holds-for-a-reader-or-an-mcp-server).

#### Scenario: The set's user's file on nix-darwin

- **WHEN** a nix-darwin system whose primary user is alice, at `/Users/alice`, turns on `services.boomdrive` and sets `services.boomdrive.secretspec.provider = "onepassword+token://drive-keys"`
- **THEN** the post-activation runs `activate.sh secretspec <file> || true` as alice under `/Users/alice`, and the file holds `[defaults]` with `provider = "onepassword+token://drive-keys"` alone

#### Scenario: The set's user's file on NixOS

- **WHEN** a NixOS system with `services.boomdrive.user = "alice"` turns on `services.boomdrive` and sets the same provider
- **THEN** the set's user activation runs `activate.sh secretspec <file> || true` where the user is alice, and the file holds `[defaults]` with `provider = "onepassword+token://drive-keys"` alone

#### Scenario: The provider without the set's switch

- **WHEN** a system leaves `services.boomdrive` off, turns on `services.boomdrive.secretspec.enable` and sets the same provider, with `services.boomdrive.user = "alice"` on NixOS
- **THEN** the activation runs the same step as alice, on nix-darwin and on NixOS

### Requirement: With the agents' users on, SecretSpec's file is written for each agent user

Where the provider's file is written and `services.boomdrive.agentUsers.enable` is on, the activation SHALL also run the same step as each agent user, under that user's own home: on nix-darwin in the post-activation, after each home's mode is set, and on NixOS in a system activation script that runs after the system's users are made.

#### Scenario: The agent users' files on nix-darwin

- **WHEN** a nix-darwin system whose primary user is alice turns on `services.boomdrive`, the agents' users and a provider
- **THEN** the post-activation runs `activate.sh secretspec <file> || true` as `boomdrive-operation` under `/Users/boomdrive-operation` and as `boomdrive-construction` under `/Users/boomdrive-construction`, each after that home's mode is set

#### Scenario: The agent users' files on NixOS

- **WHEN** a NixOS system with `services.boomdrive.user = "alice"` turns on `services.boomdrive`, the agents' users and a provider
- **THEN** a system activation script that depends on `users` runs `activate.sh secretspec <file> || true` as `boomdrive-operation` under `/var/lib/boomdrive-operation` and as `boomdrive-construction` under `/var/lib/boomdrive-construction`

#### Scenario: No agent user's file without the setting

- **WHEN** a system turns on `services.boomdrive` and a provider, and leaves the agents' users off
- **THEN** no step of the activation runs as `boomdrive-operation` or `boomdrive-construction`, on nix-darwin and on NixOS

### Requirement: The step writes SecretSpec's file only where the user has none

`activate.sh secretspec <source>` SHALL write `<source>` to `$XDG_CONFIG_HOME/secretspec/config.toml`, else `~/.config/secretspec/config.toml`, with mode 0644, only where nothing stands at that path, nor at `~/Library/Application Support/secretspec/config.toml`, the earlier path that SecretSpec moves on macOS. It SHALL say one line where it wrote, nothing where something stood, and one line for a write that fails. It SHALL exit 0.

#### Scenario: A home with no file

- **WHEN** the step runs in a home with nothing at either path
- **THEN** `~/.config/secretspec/config.toml` holds the source's bytes with mode 0644, and the step says one line naming that path and exits 0

#### Scenario: A home's own file

- **WHEN** the step runs in a home whose `~/.config/secretspec/config.toml` is a file, a link, even one to nothing, or a folder
- **THEN** it changes nothing there, says nothing, and exits 0

#### Scenario: A home's own file at SecretSpec's earlier path

- **WHEN** the step runs in a home with nothing at `~/.config/secretspec/config.toml` and a file at `~/Library/Application Support/secretspec/config.toml`
- **THEN** it writes no file, changes neither path, says nothing, and exits 0

#### Scenario: XDG_CONFIG_HOME set

- **WHEN** the step runs with `XDG_CONFIG_HOME` set to a folder that holds no `secretspec/config.toml`
- **THEN** it writes the file at `$XDG_CONFIG_HOME/secretspec/config.toml` and nothing at `~/.config`

#### Scenario: A write that fails

- **WHEN** the folder the file goes in cannot be written
- **THEN** the step says one line naming the path and why, and exits 0

### Requirement: A provider that holds a credential fails evaluation

Where `services.boomdrive.secretspec.provider` is empty, or is an address whose part before its `@` holds a `:`, as a password or a token does, evaluation SHALL fail, naming the option and never its value (no-credential-in-the-repository).

#### Scenario: A token in the address

- **WHEN** a system sets `services.boomdrive.secretspec.provider = "onepassword+token://user:not-a-real-token@drive-keys"`
- **THEN** evaluation fails, naming `services.boomdrive.secretspec.provider`, and its words hold no `not-a-real-token`, on nix-darwin and on NixOS

#### Scenario: An address with an account and no secret

- **WHEN** a system sets `services.boomdrive.secretspec.provider = "onepassword://work@drive-keys"`
- **THEN** it evaluates, and the file holds that provider, on nix-darwin and on NixOS

#### Scenario: An empty provider

- **WHEN** a system sets `services.boomdrive.secretspec.provider = ""`
- **THEN** evaluation fails, naming `services.boomdrive.secretspec.provider`, on nix-darwin and on NixOS

### Requirement: Without a provider or without SecretSpec, the set writes no SecretSpec file

Where `services.boomdrive.secretspec.provider` is `null`, where SecretSpec's switch is off, or where its package is `null`, the activation SHALL run no `activate.sh secretspec` step as any user.

#### Scenario: No provider

- **WHEN** a system turns on `services.boomdrive` and the agents' users and names no provider, with `services.boomdrive.user = "alice"` on NixOS
- **THEN** no activation script of the system runs `activate.sh secretspec`, on nix-darwin and on NixOS

#### Scenario: A provider with SecretSpec off

- **WHEN** a system turns on `services.boomdrive`, names a provider and sets `services.boomdrive.secretspec.enable = false`, with `services.boomdrive.user = "alice"` on NixOS
- **THEN** no activation script of the system runs `activate.sh secretspec`, on nix-darwin and on NixOS

### Requirement: SecretSpec's file needs the set's user

Where the provider's file is written, evaluation SHALL fail where there is no set's user: on nix-darwin `system.requiresPrimaryUser` SHALL name `services.boomdrive.secretspec.provider`, and on NixOS evaluation SHALL fail where `services.boomdrive.user` is not set, naming it and `services.boomdrive.secretspec.provider`.

#### Scenario: No set's user for SecretSpec's file on NixOS

- **WHEN** a NixOS system turns on `services.boomdrive.secretspec.enable`, names a provider and sets no `services.boomdrive.user`
- **THEN** evaluation fails, naming `services.boomdrive.user` and `services.boomdrive.secretspec.provider`

#### Scenario: The primary user on nix-darwin

- **WHEN** a nix-darwin system turns on `services.boomdrive.secretspec.enable` and names a provider
- **THEN** `system.requiresPrimaryUser` names `services.boomdrive.secretspec.provider`
