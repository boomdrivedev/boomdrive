# Design

## Context

See proposal.md for why. The set's modules, `nix/modules/darwin.nix` and `nix/modules/nixos.nix`, set up one user, the set's user: nix-darwin's primary user, or `services.boomdrive.user` on NixOS. Flume's own module runs `flume host` as that user's service. Flume starts every agent in that user's login environment (an-agent-gets-only-its-prompts-settings-identity-and-place-in-its-login-environment). Each place's worktree, the clone it shares, and the sockets of flume host, sluice and herdr belong to that user.

Four accepted claims bind this change:

- `agents-run-as-two-users-of-their-own`: on a host that Boomdrive Cloud serves, agents run as two system users apart from the person's, one for the operation phase and one for the inception and construction phases.
- `a-persons-own-mac-with-no-cloud-runs-agents-as-the-person`: with no cloud, agents run as the person. The two users are a setting, which the cloud's setup turns on for a host that nobody sits at.
- `secretspec-reads-each-key-a-host-holds-for-a-reader-or-an-mcp-server`: SecretSpec reads each key that the host holds for a reader or an MCP server, and each host names where SecretSpec reads.
- `an-agents-identity-names-its-drive-phase-and-place`: the host gives an agent's identity only to an agent that runs as that phase's user. Flume does that part.

The spike's split of the work, `design/research/2026-12-14-code-mode-gateway-spike/README.md` in boomdrive-cloud, "What a real build needs of each tool", gives boomdrive the two system users and the setting. The planner's answer to this change's question sets its scope: the set's part alone. Flume's part is planned on its own once it is designed: it starts each agent as its phase's user, gives that user its place and the host's sockets, and names the key that names the users. This change names no key of Flume's.

SecretSpec 0.21.1 is in the flake's nixpkgs, licensed Apache-2.0. It reads its user-global file at `$XDG_CONFIG_HOME/secretspec/config.toml`, else `~/.config/secretspec/config.toml`. On its first run on macOS it moves a file at its earlier path, `~/Library/Application Support/secretspec/config.toml`, to the first. Its `onepassword+token://<vault>` provider refuses a token in the address, and reads the service account's token from `OP_SERVICE_ACCOUNT_TOKEN` or from a credential that `secretspec config provider` keeps.

## Goals / Non-Goals

**Goals:**

- A host that turns on the setting has the two agent users, each with a home that only it reads, and a grant that lets the set's user alone start a program as either.
- A host that names SecretSpec's provider has SecretSpec, and SecretSpec's file names that provider for the set's user and for each agent user.
- A host that leaves the setting off, as a person's own Mac does by default, has no agent user and no grant, and its agents run as the person.

**Non-Goals:**

- Starting an agent as its phase's user, an agent user's access to its place and to the host's sockets, the agent's identity, and the key of Flume's that names the users. Each is Flume's part.
- The Claude Code plugins in an agent user's Claude Code homes. Flume's accounts under each user come with Flume's part, and the set's install into them comes with the change that fills Flume's key.
- The cloud's setup, which turns the setting on for a host that nobody sits at. It is the cloud's, and no file of this tree holds it.
- The service account's token, and each key that SecretSpec reads. Each is the host's, kept in the host's credential store.

## Decisions

### Decision 1: The set's part alone, and nothing given to Flume

The modules make the users and the grant, install SecretSpec and write its file. They give Flume, sluice and timber no setting of the agents' users, and a case holds each tool's settings the same with the setting on and off. Flume's part needs a design of its own: how a phase's user writes its place, reaches the clone and the sockets of flume host, sluice and herdr, and takes its identity. A key given now would name a design that does not stand.

- *Alternative: give Flume a key for each phase's user now.* Not taken: Flume reads no such key, and Flume refuses or names a key it does not read. The key's name and form are Flume's to decide.

### Decision 2: The setting is a switch of its own, off by default

`services.boomdrive.agentUsers.enable` is `false` by default, with the set's switch or without, and a host's own value wins. It is not on with the set's switch, since a person's own Mac with the set's switch runs its agents as the person (`a-persons-own-mac-with-no-cloud-runs-agents-as-the-person`). The cloud's setup writes `true` into the configuration of a host that nobody sits at.

- *Alternative: on by default on NixOS, as a host that nobody sits at.* Not taken: a NixOS desktop has a person at it, and only the cloud's setup knows which host is which.
- *Alternative: on by default with the set's switch.* Not taken, for the claim above.

### Decision 3: Two system users, each in its own group alone

`services.boomdrive.agentUsers.operation.name`, `boomdrive-operation` by default, is the operation phase's user. `services.boomdrive.agentUsers.construction.name`, `boomdrive-construction` by default, is the user of the inception and construction phases. The key `construction` names the second user by the later of its two phases.

Each is a system user with a group of its own by its name and no other group. So neither is an administrator, and neither reads a file that the set's user's groups read. Each has a login shell, since Flume runs an agent in its user's login environment: `/bin/zsh` on nix-darwin, and `users.defaultUserShell` on NixOS. A NixOS system user's shell is `nologin` by default, so the module sets it.

Each home is made by the system with mode 0700. On nix-darwin it is `/Users/<name>`, where macOS's tools look for a home. On NixOS it is `/var/lib/<name>`, where NixOS keeps a system user's state, with `homeMode = "700"`. nix-darwin's `createHome` gives no mode, so the post-activation sets each home's mode, as root, before any step runs as that user.

On nix-darwin, each user and its group take a fixed id, since nix-darwin makes only a user that `users.knownUsers` names with a `uid`. The defaults are 470 and 471, each group's `gid` its user's id. They are under 500, so macOS keeps them off its login window. They are above the ids of macOS's own system users and of Nix's build users, the highest of which is 441. Each user is `isHidden`. A host whose ids collide sets `services.boomdrive.agentUsers.<user>.uid`. On NixOS the system picks the ids.

The two names differ from each other and from the set's user's, and an assertion holds them so.

- *Alternative: one user for each phase.* Not taken: the person chose two (`agents-run-as-two-users-of-their-own`).
- *Alternative: a shared group with the set's user, so an agent user reads the places.* Not taken: a place's access is Flume's part, and a shared group would let both agent users read every file of that group.

### Decision 4: One sudo rule lets the set's user alone run a program as either

With the setting on, the set's user may run any program as either agent user, with no password. On NixOS the rule is two entries of `security.sudo.extraRules`, one for each agent user, each with the command `ALL` and the option `NOPASSWD`. On nix-darwin it is one line of `security.sudo.extraConfig`, which nix-darwin writes to its own file in `/etc/sudoers.d` and which merges with a host's own lines:

```
alice ALL=(boomdrive-operation,boomdrive-construction) NOPASSWD: ALL
```

No rule of the set's names an agent user as one that runs a program, so an agent user becomes no other user. The person's user stands above the agents' users. So the grant lets the person's services start the agents, and gives an agent nothing of the person's.

sudo is the one way, on both platforms, for a user's service, the launchd agent or the systemd user unit of `flume host`, to start a program as another user with no daemon of root's. On NixOS the setting needs `security.sudo.enable`, and an assertion names it where it is off.

- *Alternative: a daemon of root's that starts the agents.* Not taken: it is a design of Flume's, and a root daemon holds more than the grant does.
- *Alternative: `systemd-run --uid` with a polkit rule.* Not taken: NixOS has it and macOS does not, and the set keeps one grant for both.

### Decision 5: SecretSpec joins the set from the flake's nixpkgs

The flake gives `secretspec`, the flake's nixpkgs' package for each system, unchanged, as it gives Ghostty. So the path is the one the family's cache holds (`the-set-reaches-a-host-from-the-familys-cache`). `nix/tool-requirements.nix` names its range, `>=0.21.1, <0.22.0`, and `lib.versions` takes its version from the package, as for Ghostty and Rex (`each-release-names-each-tools-version-range`). SecretSpec has a switch of its own, `services.boomdrive.secretspec.enable`, on by default with the set's switch, and a `package` that a host replaces or drops (`each-tool-of-the-set-has-a-switch-of-its-own`).

- *Alternative: SecretSpec through devenv's flake, which carries it.* Not taken: the set takes no tool from devenv, and nixpkgs gives the release.

### Decision 6: The host names the provider, and the set writes it only where a user has none

`services.boomdrive.secretspec.provider` is `null` by default. A default cannot name the drive's vault, since no default of the tree names a drive (`no-private-text-or-real-host-name-in-the-repository`). The cloud's setup writes the drive's vault, `onepassword+token://<vault>`, as the claim's default is.

Where SecretSpec is on with a package and a provider is named, the activation runs a new step, `activate.sh secretspec <source>`, as the set's user, and with the setting on, as each agent user under its home. `<source>` is the set's file:

```toml
[defaults]
provider = "onepassword+token://drive-keys"
```

The step writes the file as herdr's step writes herdr's (`the-set-starts-herdrs-pane-shells-in-login-mode`). It writes to the path SecretSpec reads, `$XDG_CONFIG_HOME/secretspec/config.toml`, else `~/.config/secretspec/config.toml`. It writes only where nothing stands at that path and nothing stands at SecretSpec's earlier path on macOS. It writes a temporary file beside the path, of mode 0644, and links it there. The link fails where anything came there meanwhile, so the step never writes over a file it did not make. It says one line where it wrote, nothing where something stood, and one line for a write that fails, and it exits 0. The modules run it with `|| true`, as each step of theirs.

A person's own file holds their own providers and aliases, so the step changes no file of the person's. A host that changes its provider removes the file, and the next activation writes it again.

On nix-darwin the steps run in the post-activation by `sudo --user=<user> -- /usr/bin/env HOME=<home>`: the set's user's after herdr's steps, and each agent user's after its home's mode is set. On NixOS the set's user's step joins the set's user activation script. An agent user is a system user with no user manager, so no user activation script runs for it. Its step runs in a system activation script, `boomdrive-agent-users`, that depends on `users`, by util-linux's `runuser -u <name> -- env HOME=<home>`.

- *Alternative: `SECRETSPEC_PROVIDER` in every login's environment.* Not taken: it overrides the person's own default in each of their projects, and the claim names the file.
- *Alternative: link the set's file and move a file there aside, as millpond's step does.* Not taken: a person's file holds their own providers, and a move breaks each of their projects.

### Decision 7: A provider that holds a credential fails evaluation

A provider is written into the store and into a file. So an empty provider, or an address whose part before its `@` holds a `:`, fails evaluation, naming `services.boomdrive.secretspec.provider` and never the value (`no-credential-in-the-repository`). An account before the `@`, as `onepassword://work@drive-keys`, holds no secret and is taken. The modules write no token: the README says that the service account's token is the host's, kept in each user's credential store as SecretSpec's 1Password provider reads it.

### Decision 8: The words and the checks

The README's **Installing with nix** shows the setting and the provider by its own copy of `nix/tests/examples/agent-users.nix`, which a case evaluates on each platform (`no-task-reads-markdown`). It says what each option does, that a person's own computer with no cloud runs its agents as the person, that the setting makes the users and the grant and gives Flume nothing, and where the token is kept. `CLAUDE.md`'s description of the set names the setting and SecretSpec.

Each scenario is a case of `nix/tests`, which `nix:test` or `nix:typecheck` runs, or a case of `nix/tests/activate.sh`, which `nix:test` runs. The boot answers `secretspec --version`, `secretspec 0.21.1`, as each tool of the set answers.

### The claims

This design proposes two claims to Boom, each for boomdrive. Each waits until the person accepts it:

- `the-set-makes-the-agents-two-users-and-lets-only-the-sets-user-run-as-them`: with the setting on, the set's modules make the two agent users, each in its own group alone with a home that only it reads, and one sudo rule lets the set's user alone run a program as either. Decisions 2 to 4.
- `the-set-writes-secretspecs-provider-only-where-a-user-has-none`: where the host names SecretSpec's provider, the set writes SecretSpec's user-global file with that provider alone, for the set's user and each agent user, only where nothing is at the file's path. Decisions 6 and 7.

## Risks / Trade-offs

- [The setting makes users that no agent runs as, until Flume's part lands] → The README says what the setting does: the users, their homes and the grant. It promises no agent's user. The setting is off by default, so no host changes until it turns it on.
- [A host that turns the setting off keeps the users] → nix-darwin removes only a user that `users.knownUsers` names, and NixOS keeps a user it no longer declares. The README says that the host removes them with the system's own commands.
- [An id that collides on nix-darwin] → Each id is an option. nix-darwin refuses to make a user whose id another user holds, and names it.
- [A provider changed after the file was written] → The step never writes over a file. The README says to remove the file so the next activation writes it.
- [The grant is broad: any program as either user] → It is the set's user's alone, the user that already holds every agent's files, places and sockets. No agent user gets any grant.
- [SecretSpec moves with nixpkgs] → The range in `nix/tool-requirements.nix` fails the flake's test, naming SecretSpec, when nixpkgs gives a version outside it.

## Migration Plan

Nothing moves on a host. The setting is off by default. A host with the set's switch gets `secretspec` in its system profile, and no SecretSpec file until it names a provider. Rolling back is the set's earlier release. Turning the setting off makes no user again, and leaves the users that an earlier activation made.
