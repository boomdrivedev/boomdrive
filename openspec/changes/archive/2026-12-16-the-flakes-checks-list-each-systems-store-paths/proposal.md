# Proposal

## Why

The family's Nix cache is to become installations of the flake that timber applies. Each apply makes its system's paths and refuses a version whose paths differ from that system's list, which a merge check writes and which builds nothing (`the-familys-nix-cache-is-installations-of-the-flake-that-timber-applies`, `the-flakes-merge-gate-builds-each-system-and-boots@2ea247b85e0f`). No check writes those lists yet. This change is that gate check alone, under boomdrive-design's scope of 2026-12-16: it adds the check and has every branch's gate require it, so each landing is held to a flake that evaluates on each system. It writes each list as the flake evaluates at the checked commit, and decides nothing about the runner's revision. It declares no output of timber's, adds no release command and pushes nothing: the cache bolt declares the lists as the flake's outputs with chore (a)'s `timber.yml`, and their push comes with the cloud's registry.

## What Changes

- The flake gives `lib.setLists`, one text for each of its systems, `x86_64-linux`, `aarch64-linux` and `aarch64-darwin`. Each text holds the store path of every package that the flake gives for that system: each path once, sorted, one to a line (`a-nix-closure-is-one-artifact-naming-its-roots`). Its evaluation fails where the flake's `self` names no commit, since the runner's path names its commit.
- The nix project gets one task, `nix:set-lists`. It evaluates the flake at the checkout by Nix's own flake evaluation, writes each system's text to `dist/set-<system>`, and builds nothing. Its key names the checkout's revision, so no run replays another commit's lists. It carries no layer's tag.
- `.config/sluice.toml` requires `#check-static` and `nix:set-lists` of `main` and of `bolt/*`, and nothing else, so main's gate and each bolt's gate require the same task (`a-bolts-merge-builds-the-same-files-as-a-merge-into-main`, `a-check-runs-at-the-gates-that-require-it`). The policy names no pool and no `[place]`, so the task runs on a host, deneb.
- CLAUDE.md, `README.md`, the policy's comments and `openspec/config.yaml`'s context name the new required task.
- `.config/timber.toml` stays as it is. The component `flake` keeps the outputs `install.sh` and `versions.json` alone, and no push of a cache entry is added.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `merge-gate`: every branch's gate requires `nix:set-lists` beside `#check-static`, and the task's own requirement is added.
- `binary-cache`: the flake gives each system's list of its packages' store paths, which the cache's apply will be held to.

## Impact

- `flake.nix` (`lib.setLists`), `nix/moon.yml` (`set-lists`), `nix/tests/` (a new case file), `.config/sluice.toml`, `crates/boomdrive/tests/rules.rs`, `CLAUDE.md`, `README.md` and `openspec/config.yaml`.
- Each landing that changes the flake's files or the runner's source waits for one evaluation of the flake on deneb, about 25 seconds for the three systems in sluice's sandbox. It reaches the inputs that the devenv shell already fetched.
- No release, workflow, timber policy or cache changes.
