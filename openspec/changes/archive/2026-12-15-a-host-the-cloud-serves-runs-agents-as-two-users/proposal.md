# Proposal

## Why

On a host that Boomdrive Cloud serves, agents run as two system users of their own: one for the operation phase, and one for the inception and construction phases. Neither user holds the person's sign-ins (agents-run-as-two-users-of-their-own). On a person's own computer with no cloud, agents run as the person, as Claude Code does. The two users are a setting, and the cloud's setup turns it on for a host that nobody sits at (a-persons-own-mac-with-no-cloud-runs-agents-as-the-person). SecretSpec reads each key that a host holds for a reader or an MCP server, by name, from where the host names (secretspec-reads-each-key-a-host-holds-for-a-reader-or-an-mcp-server). The set's modules make no user, give no grant and install no SecretSpec today. The spike's split of the work gives boomdrive "the two system users on a host the cloud serves, and the setting that turns them on" (boomdrive-cloud `design/research/2026-12-14-code-mode-gateway-spike/README.md`). This change carries that part, and the set's part of SecretSpec.

## What Changes

- **The agents' two users are a setting.** `services.boomdrive.agentUsers.enable` is off by default, with the set's switch or without. So a person's own computer keeps running agents as the person. The cloud's setup turns it on for a host that nobody sits at.
- **With the setting on, the modules make the two users.** `services.boomdrive.agentUsers.operation.name` is the operation phase's user, `boomdrive-operation` by default. `services.boomdrive.agentUsers.construction.name` is the user of the inception and construction phases, `boomdrive-construction` by default. Each is a system user with a group of its own, a login shell and a home that only it reads. Neither is an administrator, and neither is in the set's user's groups. On nix-darwin, each takes a fixed `uid` that the host can change, and nix-darwin knows it and its group.
- **The set's user alone starts a program as either.** With the setting on, a sudo rule lets the set's user run any program as either agent user, with no password. No rule of the set's lets an agent user run a program as any other user.
- **SecretSpec joins the set.** The flake gives `secretspec`, the flake's nixpkgs' SecretSpec. `services.boomdrive.secretspec.enable` is on by default where the set's switch is, and `services.boomdrive.secretspec.package` installs the set's SecretSpec by default. A host's own package replaces it, and `null` installs none.
- **The host names where SecretSpec reads.** `services.boomdrive.secretspec.provider` is null by default. Where the host names a provider and SecretSpec is installed, the activation writes SecretSpec's user-global file, `~/.config/secretspec/config.toml`, holding that provider alone. It writes the file for the set's user, and, with the setting on, for each agent user under its own home. It writes only where that user has no file of their own. A provider whose address holds a password or a token fails evaluation, naming the option and never the value. The modules write no token.
- **Flume is given nothing of the users.** The modules give no setting of Flume's for the agents' users. Flume's part is planned on its own: it starts each agent as its phase's user, and gives that user its place and the host's sockets. The set fills the key that Flume names in a later change.
- **SecretSpec's version and the boot.** `lib.versions` and `versions.json` name SecretSpec with its range. The cache's workflow builds and pushes it. The booted system answers `secretspec --version`.
- **The words.** The README's **Installing with nix** names the setting, the users, the grant and SecretSpec's provider. `CLAUDE.md` names them in its description of the set.

## Capabilities

### New Capabilities

- `agent-users`: the setting of the agents' two users, the two system users that the modules make with it on, and the grant that lets the set's user alone start a program as either.
- `host-keys`: SecretSpec in the set by its own switch, and SecretSpec's user-global file that the modules write from the provider that the host names, for the set's user and each agent user.

### Modified Capabilities

- `family-packages`: the flake gives `secretspec` from its nixpkgs, and `lib.versions` names SecretSpec.
- `service-modules`: the modules' own options install SecretSpec, which the README names, and a host that turns on every tool gets the set's SecretSpec.
- `binary-cache`: the cache's workflow builds and pushes `secretspec` with the set's other packages.
- `booted-system`: SecretSpec answers in the booted system.

## Impact

- `flake.nix`: the package `secretspec`, and the description.
- `nix/tool-requirements.nix`: SecretSpec's range.
- `nix/modules`: a new `agent-users.nix` and a new `secretspec.nix`, imported by `darwin.nix` and `nixos.nix`; the activation's steps on each platform; `activate.sh`'s new step `secretspec`.
- `nix/boot.nix`: SecretSpec's answer.
- `nix/tests`: new `agent-users.nix` and `secretspec.nix` with `default.nix`; `outputs.nix`, `typecheck.nix`, `versions.nix`, `workflow.nix`, `apps.nix`, `boot.nix` and `activate.sh`.
- `README.md` and `CLAUDE.md`.
- Flume: no change here. Its own change starts each agent as its phase's user. This change names no key of Flume's.
- The runner's code does not change.
