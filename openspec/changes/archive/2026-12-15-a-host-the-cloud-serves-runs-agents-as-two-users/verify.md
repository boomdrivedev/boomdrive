# Verify

The verify stage's report on `change/a-host-the-cloud-serves-runs-agents-as-two-users` at `26541016`, cut from `bolt/a-host-runs-agents-as-two-users`. The checks pass, every task is done, the change is valid, and the work meets each requirement and scenario of its specs. The change is ready to archive.

## The checks

`sluice exec bolt/a-host-runs-agents-as-two-users`, run once with no command, passed: 31 tasks, 25 of them replayed, its six results recorded under their keys for `2654101`. It ran the gate's layer, `check-static`, for the projects that the change touches: `nix:format`, `nix:lint` and `nix:typecheck` ("every case holds"), `root:format`, `root:commits` ("no errors in 21 commits") and `root:licenses`, and the other projects' tasks that the gate replays.

The gate runs no test. The tasks' own checks that are not in the gate are `nix:test`, `nix:mac-sh` and `root:changes`. This stage ran none of them. Moon's record in this place holds each one's last run at exit 0, from the apply stage: `nix:test` at 07:54:49, `nix:mac-sh` at 07:11:13, after the last change to `nix/modules/activate.sh` at 07:11:10, and `root:changes` at 07:55:52. The commits after `nix:test`'s run change `README.md`, `CLAUDE.md` and `tasks.md`, none of which is an input of `nix:test`, and the example file, which the run read from the working tree.

## OpenSpec

- `openspec instructions apply --change a-host-the-cloud-serves-runs-agents-as-two-users --json`: state `all_done`, each of the 18 tasks done.
- `openspec validate a-host-the-cloud-serves-runs-agents-as-two-users --strict`: "Change 'a-host-the-cloud-serves-runs-agents-as-two-users' is valid".

## The specs against the work

### agent-users

- **Off by default.** `nix/modules/agent-users.nix` gives `enable`, `false` by default, and its `config` is all under `lib.mkIf cfg.enable`. The cases *Off with the set's switch* and *Off without the set's switch* hold the setting off, neither user declared and no sudo rule naming either, on each platform.
- **The two users.** With the setting on, the module declares both users, each with a group of its own name. *The two users*, *The setting on without the set's switch* and *Names of the host's own* hold it on each platform.
- **Two users apart from the set's.** Assertions fail for one name for both, naming both options, and for an agent user named as the set's user, naming the option and `system.primaryUser` or `services.boomdrive.user`. *One name for both agent users* and *An agent user named as the set's user* hold it.
- **Homes and shells.** nix-darwin: `/Users/<name>`, `createHome`, `/bin/zsh`, `isHidden`, and `/bin/chmod 0700` at order 400 of the post-activation, before the root steps at `mkBefore` (500), the set's user's steps (1000), the agent users' steps (1200) and the install into Claude Code's homes (`mkAfter`, 1500). NixOS: `/var/lib/<name>`, `createHome`, `homeMode = "700"`, `users.defaultUserShell`. *The homes on nix-darwin* and *The homes on NixOS* hold it.
- **No group but its own.** NixOS gives no `extraGroups` and nix-darwin's `gid` is the user's own group's, and no group lists either user. *Each user in its own group alone* holds it.
- **Ids on nix-darwin.** `uid` 470 and 471 by default, each group's `gid` its user's, both in `users.knownUsers` and `users.knownGroups`. *The default ids* and *An id of the host's own* hold it.
- **The grant.** NixOS: two entries of `security.sudo.extraRules` for the set's user, each `runAs` one agent user with `ALL` and `NOPASSWD`. nix-darwin: the line `alice ALL=(boomdrive-operation,boomdrive-construction) NOPASSWD: ALL` in `security.sudo.extraConfig`, which merges with a host's own lines. No rule names an agent user as one that runs a program. *The rule on NixOS*, *The rule on nix-darwin* and *A host's own sudo lines kept* hold it.
- **The set's user and sudo.** nix-darwin: `system.requiresPrimaryUser` names the setting. NixOS: `nixos.nix`'s assertion of `services.boomdrive.user` now runs with the setting on and names it, and an assertion names `security.sudo.enable`. *No set's user on NixOS*, *No set's user on nix-darwin* and *No sudo on NixOS* hold it.
- **No tool's settings.** *Each tool's settings with the setting on* holds Flume's, sluice's and timber's settings the same with the setting on and off, on each platform. The module sets no key of theirs.
- **The README's example.** `nix/tests/examples/agent-users.nix` and the README's copy are the same configuration. *The agents' users' example evaluates* holds the setting on, both users declared, the set's user's grant alone and the example's provider in SecretSpec's rendered file.

### host-keys

- **SecretSpec's switch.** `nix/modules/secretspec.nix` gives `enable`, `services.boomdrive.enable` by default, and `package`, the set's `secretspec` by default, `nullOr package`. The cases *SecretSpec with the set's switch*, *A host's own SecretSpec*, *No SecretSpec of the set's*, *SecretSpec without the set's switch* and *SecretSpec's switch off with the set's* hold it on each platform.
- **The provider's file for the set's user.** The module renders `[defaults]` with `provider` alone through `toml.nix`. `darwin.nix` runs `activate.sh secretspec <file> || true` as the primary user after herdr's steps, and `nixos.nix` adds it to the set's user's steps before the install into Claude Code's homes. *The set's user's file on nix-darwin*, *The set's user's file on NixOS* and *The provider without the set's switch* hold it.
- **The agent users' files.** nix-darwin runs the step as each agent user by `sudo --user=<name> -- /usr/bin/env HOME=/Users/<name>` after its home's mode is set. NixOS runs it in the system activation script `boomdrive-agent-users`, which depends on `users`, by util-linux's `runuser`. *The agent users' files on nix-darwin*, *The agent users' files on NixOS* and *No agent user's file without the setting* hold it.
- **Only where the user has none.** `activate.sh`'s `secretspec` writes through `once`, which returns where anything stands at the path or at `~/Library/Application Support/secretspec/config.toml`, and writes by `fresh`, a temporary file hard-linked into place. `nix/tests/activate.sh`'s cases *A home with no file*, *A home's own file* (a file, a link, a link to nothing, a folder), *A home's own file at SecretSpec's earlier path*, *XDG_CONFIG_HOME set*, *A write that fails* and *secretspec's usage* hold it.
- **A provider that holds a credential.** Assertions fail for an empty provider and for a `:` in the part before the last `@`, past the scheme, naming the option and never the value. *A token in the address*, *An address with an account and no secret* and *An empty provider* hold it.
- **No file without a provider or SecretSpec.** The file is null unless SecretSpec is on with a package and a provider. *No provider*, with the agents' users on, and *A provider with SecretSpec off* hold it.
- **The set's user is needed.** nix-darwin's `system.requiresPrimaryUser` names `services.boomdrive.secretspec.provider`, and NixOS's `needing` names it. *No set's user for SecretSpec's file on NixOS* and *The primary user on nix-darwin* hold it.

### family-packages

`flake.nix` gives `secretspec` as `inherit (pkgs) secretspec`, the flake's nixpkgs' package, unchanged, and its description names SecretSpec. `nix/tests/outputs.nix` lists twenty packages and `default`. *SecretSpec from the flake's nixpkgs* holds its `outPath` and main program. `nix/tool-requirements.nix` names `secretspec = ">=0.21.1, <0.22.0"`, and `nix/tests/versions.nix` takes its version from the package, as for Ghostty and Rex.

### service-modules

The README's list of options that install a tool names `services.boomdrive.secretspec.package`, and `nix/tests/apps.nix`'s *Every tool turned on without the runner* turns on SecretSpec's switch and expects the set's `secretspec`.

### binary-cache

`nix/tests/workflow.nix`'s `pushed` holds `secretspec`, so *The runner is pushed with its tools* names it.

### booted-system

`nix/boot.nix`'s `tools` holds `secretspec` after `ghostty`, answering `secretspec --version`, and `nix/tests/boot.nix`'s answers hold it.

## What the tasks keep unchanged

The change touches no crate, no file of the site, `nix/modules/sessions.nix`, `nix/modules/caches.nix` or `nix/shell.nix`, and gives no tool a key for the agents' users. `README.md` and `CLAUDE.md` name the setting, the two users, the grant and SecretSpec.

## The claims

- `agents-run-as-two-users-of-their-own` and `a-persons-own-mac-with-no-cloud-runs-agents-as-the-person` are accepted, and the work cites both. The second says the setting is "on by default for a host that nobody sits at". The module's default is off, and the cloud's setup writes it on for a host that nobody sits at. Design Decision 2 names this reading of the claim: only the cloud's setup knows which host has nobody at it.
- `the-set-makes-the-agents-two-users-and-lets-only-the-sets-user-run-as-them` and `the-set-writes-secretspecs-provider-only-where-a-user-has-none` are proposed, with no version accepted. They wait for the person, as the design says. The work matches the words of each.
