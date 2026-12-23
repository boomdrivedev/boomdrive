# agent-users Specification

## Purpose
The agents' two users on a host: the setting that turns them on, the two system users that the set's modules make with it, one for the operation phase and one for the inception and construction phases, and the grant that lets the set's user alone start a program as either.

## Requirements

### Requirement: The agents' two users are a setting, off by default

`services.boomdrive.agentUsers.enable` SHALL be `false` by default, with the set's switch or without, and a host's own value SHALL win. Where it is off, the modules SHALL make no agent user and give no grant, so a person's own computer with no cloud runs its agents as the person (a-persons-own-mac-with-no-cloud-runs-agents-as-the-person).

#### Scenario: Off with the set's switch

- **WHEN** a system turns on `services.boomdrive` and sets no key of `services.boomdrive.agentUsers`, with `services.boomdrive.user = "alice"` on NixOS
- **THEN** `services.boomdrive.agentUsers.enable` is `false`, `users.users` declares neither `boomdrive-operation` nor `boomdrive-construction`, and no sudo rule of the system names either, on nix-darwin and on NixOS

#### Scenario: Off without the set's switch

- **WHEN** a system imports the platform's module, leaves `services.boomdrive` off and sets no key of `services.boomdrive.agentUsers`
- **THEN** it evaluates, `users.users` declares neither `boomdrive-operation` nor `boomdrive-construction`, and no sudo rule of the system names either, on nix-darwin and on NixOS

### Requirement: With the setting on, the modules make the two agent users

Where `services.boomdrive.agentUsers.enable` is on, the modules SHALL declare two system users, each with a group of its own by its name: `services.boomdrive.agentUsers.operation.name`, `boomdrive-operation` by default, the operation phase's user, and `services.boomdrive.agentUsers.construction.name`, `boomdrive-construction` by default, the user of the inception and construction phases (agents-run-as-two-users-of-their-own).

#### Scenario: The two users

- **WHEN** a system turns on `services.boomdrive` and `services.boomdrive.agentUsers.enable`, with `services.boomdrive.user = "alice"` on NixOS
- **THEN** `users.users` declares `boomdrive-operation` and `boomdrive-construction`, each a system user whose group is the group of its own name, which `users.groups` declares, on nix-darwin and on NixOS

#### Scenario: The setting on without the set's switch

- **WHEN** a system leaves `services.boomdrive` off and turns on `services.boomdrive.agentUsers.enable`, with `services.boomdrive.user = "alice"` on NixOS
- **THEN** `users.users` declares `boomdrive-operation` and `boomdrive-construction`, on nix-darwin and on NixOS

#### Scenario: Names of the host's own

- **WHEN** the setting is on with `services.boomdrive.agentUsers.operation.name = "ops-agent"` and `services.boomdrive.agentUsers.construction.name = "build-agent"`
- **THEN** `users.users` declares `ops-agent` and `build-agent`, each with its own group, and neither `boomdrive-operation` nor `boomdrive-construction`, on nix-darwin and on NixOS

### Requirement: The two agent users are two users apart from the set's user

The two agent users' names SHALL differ from each other and from the set's user's. Where two of them are one name, evaluation SHALL fail, naming the options that give it.

#### Scenario: One name for both agent users

- **WHEN** the setting is on with `services.boomdrive.agentUsers.operation.name` and `services.boomdrive.agentUsers.construction.name` both `agent`
- **THEN** evaluation fails, naming `services.boomdrive.agentUsers.operation.name` and `services.boomdrive.agentUsers.construction.name`, on nix-darwin and on NixOS

#### Scenario: An agent user named as the set's user

- **WHEN** the setting is on with `services.boomdrive.agentUsers.operation.name = "alice"`, where alice is the set's user
- **THEN** evaluation fails, naming `services.boomdrive.agentUsers.operation.name` and `system.primaryUser` on nix-darwin, and `services.boomdrive.agentUsers.operation.name` and `services.boomdrive.user` on NixOS

### Requirement: Each agent user has a home that only it reads, and a login shell

Each agent user's home SHALL be made by the system and owned by that user, with mode 0700: `/Users/<name>` on nix-darwin and `/var/lib/<name>` on NixOS. Its shell SHALL be a login shell: `/bin/zsh` on nix-darwin and `users.defaultUserShell` on NixOS. On nix-darwin, the post-activation SHALL set each home's mode, as root, before any step runs as that user.

#### Scenario: The homes on nix-darwin

- **WHEN** a nix-darwin system whose primary user is alice turns on the setting
- **THEN** `boomdrive-operation`'s home is `/Users/boomdrive-operation` and `boomdrive-construction`'s `/Users/boomdrive-construction`, each with `createHome` and the shell `/bin/zsh`, and the post-activation sets each home's mode to 0700 before any step that runs as that user

#### Scenario: The homes on NixOS

- **WHEN** a NixOS system with `services.boomdrive.user = "alice"` turns on the setting
- **THEN** `boomdrive-operation`'s home is `/var/lib/boomdrive-operation` and `boomdrive-construction`'s `/var/lib/boomdrive-construction`, each with `createHome` and `homeMode` `700`, and each one's shell is `users.defaultUserShell`

### Requirement: Neither agent user is in any group but its own

The modules SHALL give each agent user no group but its own, and no group that the modules declare SHALL list it. So neither is an administrator, and neither reads a file that one of the set's user's groups reads.

#### Scenario: Each user in its own group alone

- **WHEN** the setting is on
- **THEN** each agent user has no `extraGroups` on NixOS and its `gid` is its own group's on nix-darwin, and no group of `users.groups` lists it as a member, on nix-darwin and on NixOS

### Requirement: On nix-darwin, each agent user and its group take an id that the host can change

On nix-darwin, `services.boomdrive.agentUsers.operation.uid` SHALL be 470 and `services.boomdrive.agentUsers.construction.uid` 471 by default, a host's own value winning. Each agent user's group SHALL take its user's id as its `gid`. Both users SHALL be in `users.knownUsers` and both groups in `users.knownGroups`, so nix-darwin makes them.

#### Scenario: The default ids

- **WHEN** a nix-darwin system whose primary user is alice turns on the setting
- **THEN** `boomdrive-operation` and its group take 470, `boomdrive-construction` and its group take 471, `users.knownUsers` holds both users and `users.knownGroups` both groups

#### Scenario: An id of the host's own

- **WHEN** the system also sets `services.boomdrive.agentUsers.operation.uid = 480`
- **THEN** `boomdrive-operation` and its group take 480, and `boomdrive-construction` and its group still take 471

### Requirement: The set's user alone may start a program as either agent user

With the setting on, the modules SHALL give one sudo rule: the set's user may run any program as either agent user, with no password. On NixOS it SHALL be in `security.sudo.extraRules`, and on nix-darwin one line of `security.sudo.extraConfig`. No rule that the modules give SHALL let an agent user run a program as another user.

#### Scenario: The rule on NixOS

- **WHEN** a NixOS system with `services.boomdrive.user = "alice"` turns on the setting
- **THEN** `security.sudo.extraRules` holds rules for alice, run as `boomdrive-operation` and as `boomdrive-construction`, each with the command `ALL` and the option `NOPASSWD`, and no rule whose users name an agent user

#### Scenario: The rule on nix-darwin

- **WHEN** a nix-darwin system whose primary user is alice turns on the setting
- **THEN** `security.sudo.extraConfig` holds the line `alice ALL=(boomdrive-operation,boomdrive-construction) NOPASSWD: ALL`, and no line of it begins with an agent user's name

#### Scenario: A host's own sudo lines kept

- **WHEN** a nix-darwin system also sets a line of its own in `security.sudo.extraConfig`
- **THEN** `security.sudo.extraConfig` holds the host's line and the set's line

### Requirement: The setting needs the set's user and sudo

With the setting on, evaluation SHALL fail where there is no set's user, naming the setting and what to set: on nix-darwin by `system.requiresPrimaryUser`, which names the setting, and on NixOS where `services.boomdrive.user` is not set. On NixOS it SHALL also fail where `security.sudo.enable` is off, naming it.

#### Scenario: No set's user on NixOS

- **WHEN** a NixOS system turns on the setting and sets no `services.boomdrive.user`
- **THEN** evaluation fails, naming `services.boomdrive.user` and `services.boomdrive.agentUsers.enable`

#### Scenario: No set's user on nix-darwin

- **WHEN** a nix-darwin system turns on the setting
- **THEN** `system.requiresPrimaryUser` names `services.boomdrive.agentUsers.enable`

#### Scenario: No sudo on NixOS

- **WHEN** a NixOS system with `services.boomdrive.user = "alice"` turns on the setting and sets `security.sudo.enable = false`
- **THEN** evaluation fails, naming `security.sudo.enable` and `services.boomdrive.agentUsers.enable`

### Requirement: The setting changes no tool's settings

With the setting on, the modules SHALL give Flume's, sluice's and timber's settings the same keys and values as with it off.

#### Scenario: Each tool's settings with the setting on

- **WHEN** a system turns on `services.boomdrive` and is evaluated once with the setting on and once with it off, with `services.boomdrive.user = "alice"` on NixOS
- **THEN** `services.flume.settings`, `services.sluice.settings` and `services.timber.settings` are the same in both, on nix-darwin and on NixOS

### Requirement: The README's example of the agents' users is a file a case evaluates

The README's **Installing with nix** SHALL show the setting by its own copy of `nix/tests/examples/agent-users.nix`, a host's configuration that turns on the setting and names SecretSpec's provider, and a case SHALL evaluate that file on each platform.

#### Scenario: The agents' users' example evaluates

- **WHEN** a system imports `nix/tests/examples/agent-users.nix` beside the set's modules, on nix-darwin and on NixOS
- **THEN** it evaluates with the setting on, `boomdrive-operation` and `boomdrive-construction` declared, the set's sudo rule given, and SecretSpec's provider the example's
