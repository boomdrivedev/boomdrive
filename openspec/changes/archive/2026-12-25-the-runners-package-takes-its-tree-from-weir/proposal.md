# Proposal

## Why

The runner's Nix package works out its root tree with git steps of its own, in `nix/packages/boomdrive.nix`. weir now owns the one way to do that, for a build in a checkout and for a build inside Nix, in its crate `weir-git-tree`, first held by weir v0.13.0. Two copies of one rule drift once one of them changes (`a-rule-two-tools-apply-has-one-owner@9141538ac2c2`).

The runner built by cargo in a checkout is also still named by its commit, which `a-build-names-its-revision-and-takes-nothing-from-outside-its-tree@96349d88f992` refuses. So one set of files gives two names today: the tree from the flake, and a commit from cargo.

## What Changes

- The runner's Nix package gives its build the tree id that weir's `source-tree.sh` prints for the flake's whole source, and holds no git steps of its own. The id is the same as before for the same files.
- A build of the runner by cargo names the tree id of its checkout's tracked files as they are on disk, by weir's crate, and never a commit. A build with neither an id given nor a checkout is named `unknown`. A build given text that is no tree id fails.
- `boomdrive --version` prints `boomdrive tree <id>, built by <compiler> for <target>`, where it printed `boomdrive revision <id>, …`. The runner's hello to its control plane, its hello to flume host and the line that `boomdrive run` starts with name the tree in the same way.
- The program becomes a package of its own, `crates/boomdrive-program`, which alone holds the id and hands it to the library, `crates/boomdrive`. So a commit compiles the program's last part, and no library and no library's test.
- `weir-git-tree` is taken alone at weir v0.13.0. Each other crate of weir stays at its revision.
- `nix:tree`, which builds the runner twice with Nix, leaves `check-fast`. Every branch's gate requires that layer, and no gate builds a package of the flake.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `running`: the runner names its root tree and its build wherever it names itself, and only the program's own package holds the id.
- `family-packages`: the runner's package takes the tree id from weir's script, and two commits with one tree give one runner, proved by a task that no gate runs.

## Impact

- Code: `crates/boomdrive` (its build script goes, its command line moves into the library), the new `crates/boomdrive-program`, `Cargo.toml`, `Cargo.lock`, `.moon/workspace.yml`.
- The flake: `nix/packages/boomdrive.nix`, `nix/packages/git-crates.nix`, `nix/tests/packages.nix`, `nix/tree.sh`, `nix/moon.yml`, and the comment over `revisions` in `nix/boot.nix`.
- Documents: `README.md` and `CLAUDE.md`.
- `cargo run -p boomdrive` becomes `cargo run -p boomdrive-program`. The program's name, its commands and the flake's package `boomdrive` stay as they are.
- crew's flake takes the runner by the flake's package `boomdrive`, whose name and shape stay.
