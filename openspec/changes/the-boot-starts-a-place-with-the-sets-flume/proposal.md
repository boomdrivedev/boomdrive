# Proposal

## Why

Each release's boot proves that each tool of the set installs on a NixOS box and answers with its version, and that the runner's service runs, but it starts no place. So three faults of Flume on NixOS reached a box after a release, one at a time: Flume read the account's program, a Nix wrapper, as another program; its start check refused the agent; and the pane's shell let NixOS's `/etc/zshenv` replace the account's `PATH`. The accepted decision `the-boot-starts-a-place-before-a-set-reaches-a-box` has the boot start one place with the set's Flume, and pass only once the place's agent starts under the program its account names and its stage ends delivered. A box takes only a commit whose boot passed, so no set reaches a box before its Flume starts an agent on NixOS.

## What Changes

- The boot's box keeps one repository of its own, made by the boot's script in the home of the host user, `alice`, with no forge and no cloud: a bare repository on the box is its `origin`. The runner still takes no work: no account, no drive, no control plane.
- The box's Flume has one pool of one account, the host's pool, whose program is `claude`, as a host's account names Claude Code. The account's `PATH` leads with a Nix wrapper of Flume's stand-in for Claude Code, `bin/claude` running `bin/.claude-wrapped` as nixpkgs' wrapper of Claude Code does on Linux, and its `CLAUDE_CONFIG_DIR` is a folder of alice's home. The stand-in is built from the set's Flume, at its tag, by Flume's own feature `tools`. It reaches no model, no account and no network, and the boot holds no credential.
- alice's own `PATH` finds another `claude` before the account's, as the account shim does on a host: a program in alice's own profile that is no wrapper of the stand-in.
- alice's login shell is zsh, and the box keeps NixOS's own shell startup files, `/etc/zshenv` among them.
- After every tool has answered, the boot's script launches one place, of a kind with one stage that does not land, on the box's repository. It waits for that stage's end, and passes only where the stage ends `delivered` at its first start. A boot that fails names the stage as `flume status` gives it.
- The boot's script waits for Flume's resident, `flume-host.service`, active in alice's manager before the launch, and finds the runner's unit still up, with no restart, after the place, as it does now after the answers.
- The workflow `cache` and its job `boot (aarch64-linux)` are unchanged: the job builds the same check, now with the place in it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `booted-system`: the box keeps one repository of its own, its Flume has one account whose program is the stand-in's wrapper, alice's login shell is zsh under NixOS's own startup files, and the boot passes only once a place's one stage ends delivered at its first start.

## Impact

- `nix/boot.nix`: the box's zsh, alice's other `claude`, Flume's pool and account, the stand-in's wrapper, the kind and its prompt, the repository's making, and the place's launch and wait in the script.
- A new file under `nix/`, the stand-in's wrapper, built from the set's Flume. It is no package of the flake: the cache pushes no store path of it, and no host installs it.
- `nix/tests/boot.nix`: the cases of the new and changed scenarios, evaluated without building.
- `openspec/specs/booted-system/spec.md`, by this change's delta once archived.
- The boot runs longer under emulation on GitHub's arm runner, inside its 90 minutes.
- Claims relied on: `the-boot-starts-a-place-before-a-set-reaches-a-box` (the decision this change carries out), `a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word` and `an-agent-gets-only-its-prompts-settings-identity-and-place-in-its-login-environment` (Flume's, which the place proves on NixOS), `a-bolts-gate-runs-the-unit-and-seam-tiers-and-mains-gate-adds-the-binary-tier` (no gate runs the boot: the workflow `cache` does, at each release), `no-credential-in-the-repository`, `no-private-text-or-real-host-name-in-the-repository` and `the-flakes-set-is-each-tool-at-a-release-tag` (the stand-in is no tool of the set).
