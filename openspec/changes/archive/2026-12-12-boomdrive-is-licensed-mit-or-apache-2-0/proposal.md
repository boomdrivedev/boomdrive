# Proposal

## Why

Each tool of the family is licensed MIT OR Apache-2.0, and each user chooses one of the two licenses (`each-tool-is-licensed-mit-or-apache-2-0@8a2fd4e35b19`). boomdrive's repository is public and holds no license file, so it gives nobody the right to use, copy or change its code. Its copyright line names MadSwan LLC (`each-tools-copyright-line-names-madswan-llc@f5f6a713e4c7`), and a contribution comes in with a Developer Certificate of Origin sign-off (`a-contribution-comes-in-with-a-dco-sign-off@5e27eb48c1c2`), and no file of boomdrive's says either. No gate reads the licenses of the crates that the runner's build takes, so a crate under GPL-3.0, or a crate with no license, could bind boomdrive's license unseen (`a-tools-dependencies-leave-its-license-free@76620f367e51`).

boom made the same change first, and this change follows it: the same two license files, the same `deny.toml` list and the same cargo-deny release. It differs in one place. boom's crates' `lint` runs clippy and then cargo-deny in one script. boomdrive's rules test holds each crate's `lint` to one command, clippy, since one task that bundles several checks breaks `one-task-per-check@1c550fb50c1d`. So the license check is a task of its own, `root:licenses`, over the whole workspace, which `Cargo.lock` and `deny.toml` are the root's files of.

## What Changes

- `LICENSE-MIT` holds the MIT license with the line `Copyright (c) 2026 MadSwan LLC`, 2026 the year of the tree's first commit, and `LICENSE-APACHE` holds the Apache License, Version 2.0, as the Apache Software Foundation gives it. Both are boom's files byte for byte. `treefmt.nix` excludes both by name.
- Each manifest states `MIT OR Apache-2.0`: the Cargo workspace's `license`, which each of the four crates takes; the `meta.license` of the flake's packages that this tree makes, `boomdrive`, `boomdrive-launcher` and `herdr-plugins`, with `mit` and `asl20`, as `boomdrive-claude-plugins` already has; and the `license` of `site/package.json` and `site-address/package.json`.
- The README's license section names the two licenses and MadSwan LLC, and `CONTRIBUTING.md` states the Developer Certificate of Origin 1.1 and `git commit -s`.
- cargo-deny, which the gates may use (`the-gates-use-cargo-deny-ast-grep-and-gitleaks@d190027a7162`), reads the license of each crate that the workspace's build resolves, for every target and every feature, dev-dependencies among them, against the list that `deny.toml` holds. `root:licenses` runs it with no network and is tagged `check-static`, so the gate fails a crate whose license is not on the list, or which has none. devenv.nix pins cargo-deny 0.20.2, and `root:toolchain` holds it to its pin (`tools-at-their-pinned-versions@274efe1244ff`).

## Capabilities

### New Capabilities

- `dependency-licenses`: the gate fails a crate of the runner's build whose license would bind boomdrive's.

### Modified Capabilities

- `merge-gate`: `root:licenses` is among the tasks tagged `check-static`.

## Impact

- `LICENSE-MIT`, `LICENSE-APACHE`, `README.md`, `CONTRIBUTING.md`, `CLAUDE.md`.
- `Cargo.toml` and each crate's `Cargo.toml`; `nix/packages/boomdrive.nix`, `nix/packages/launcher.nix` and `nix/packages/herdr-plugins.nix`; `site/package.json` and `site-address/package.json`.
- `deny.toml`, `moon.yml`, `.moon/workspace.yml`, `devenv.nix`, `check-toolchain.sh`, `treefmt.nix`, and the rules test `crates/boomdrive/tests/rules.rs`, which names the static tasks.
- No change to the runner's behavior, its protocol or the set's modules.
- The check reads the crates alone. The site's and the site's address's packages build pages and declare records and are not part of the runner. The flake's other packages are each tool's own, from its own flake or nixpkgs, and each tool's gate reads its own dependencies; `flume-herdr-plugin`, `sluice-herdr-plugin` and `headwater-boomdrive-plugin` keep the meta their tool gives.
- `.claude/skills/openspec-*`, OpenSpec's own skills as the pinned openspec writes them, keep the `license: MIT` OpenSpec gives them.
