# Proposal

## Why

boomdrive's repository is the family's distribution (`boomdrive-is-the-familys-distribution@5620bc5d4d8f`), and nothing in it shows a person who builds their own agent tooling how boom, Rollway, Flume and sluice work together. One script that they run by hand, on a throwaway repository, shows each tool's part in one pass: a claim accepted, a unit planned on it, the unit launched, and its commit merged on `main`.

## What Changes

- A new folder `examples/` holds one POSIX script, `examples/claim-to-main.sh`, and its page beside it, `examples/README.md`.
- The script makes a throwaway folder: its own stores and settings for boom, Rollway, Flume and sluice, its own git configuration, a repository made with `git init`, and a bare origin on disk. Flume's settings in the repository declare one kind, and sluice's settings hold a gate of one quick check.
- It runs each step with the released commands of boomdrive's set:
  - boom proposes a claim as an agent, and the person's key accepts it.
  - Rollway proposes a bolt with one unit that names the claim, and the person's key approves it.
  - Flume launches the unit. The script takes this step by hand, and says that Rollway takes it itself once Rollway asks Flume to run each unit.
  - sluice lands the unit's commit on `main` through the gate.
- By default, the unit's one stage is a command that makes the change and commits it, so the run spends no tokens. `--agent` runs Claude Code in that stage.
- The script signs with the security key that the person names, `--key <path to its public key>`, by default `~/.ssh/id_ed25519_sk.pub`. Each act that boom or Rollway signs asks for a touch: three touches in one run. The script makes no key, writes nothing to the key, and reads no other key, store, settings, forge or network of the person's.
- It removes the folder at the end, unless `--keep` is given, and stops each process that it started.
- `examples` is a moon project. Its `format`, `lint` and `typecheck` tasks are in the gate. No task of it signs, since a gate cannot touch a key, and a software key that sets the presence flag is the false mark that `timbers-key-store-decides-which-key-signs-and-an-ssh-key-is-the-fallback@c47c0f04b190` forbids. Its `test`, in `check-fast` alone, runs the script with stubs of boom, Rollway, Flume and sluice on a `PATH` that holds no `ssh-keygen`, and reads the command line's answers from one table of cases.
- boomdrive's `README.md` links to the page.

## Capabilities

### New Capabilities

- `family-example`: the script that runs a claim from Boom to `main` through Rollway, Flume and sluice on a throwaway repository, its command line, the key it signs with and the touches it asks for, what it reads and writes, its page, and its moon project.

### Modified Capabilities

- `merge-gate`: the tasks tagged `check-static` include `examples:format`, `examples:lint` and `examples:typecheck`.

## Impact

- New files: `examples/claim-to-main.sh`, `examples/README.md`, `examples/moon.yml`, the script's test `examples/check-claim-to-main.sh`, `examples/mac-sh.sh`, which has macOS's `/bin/sh` read the script and its test, and the test's cases under `examples/cases/usage/`, which `treefmt.nix` excludes by name since the test compares their bytes.
- `.moon/workspace.yml` lists the project `examples`. `.config/timber.toml` holds `examples/**` in the flake's paths, since the script runs the commands that the flake's set pins.
- `devenv.nix` pins shellcheck and shfmt on the shell's `PATH`, the packages that `treefmt.nix` runs (`tools-at-their-pinned-versions`).
- `crates/boomdrive/tests/rules.rs` holds the gate's static tasks and the project's tasks.
- `README.md` and `CLAUDE.md` name the example and its project.
- No crate, module or package changes, and no release of boom, Rollway, Flume or sluice is needed.
- Outside this change: the link from boomdrive.dev's docs is content work (`a-change-to-what-the-site-shows-is-content-work@82eb16f14824`). The link from each other tool's README is a change in that tool's own repository.
