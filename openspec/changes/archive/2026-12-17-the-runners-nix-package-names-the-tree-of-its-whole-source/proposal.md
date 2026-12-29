# Proposal

## Why

The runner's Nix package gives its build the flake's commit, `self.rev`. sluice tests a candidate at one commit and lands another commit that holds the same files. So the runner of the tested commit and the runner of the landed commit are two store paths, and the list of store paths that `nix:set-lists` writes at the tested commit does not match the cache's build of the landing.

The accepted claim `a-build-names-its-revision-and-takes-nothing-from-outside-its-tree@7b8cb18565a8` now says that a binary names the root tree of the checkout that built it, never a commit. Where the build has no git, as in a Nix build, it computes that tree from the tracked files, as git does. This change makes the runner's package do that, so the two commits give one store path.

## What Changes

- The runner's package names the root tree of the flake's whole tracked source: git's id of the tree of every file of the source. A small derivation of the flake's source, `boomdrive-tree`, computes the id with git. The runner's build reads it from that derivation and gives it to the binary as `BOOMDRIVE_REVISION`.
- The runner's build takes no commit, no dirty revision, no date and no digest of a filtered source. So two commits that hold one tree give one store path of the runner, and a change to any tracked file gives another.
- The runner's Rust source stays `Cargo.toml`, `Cargo.lock` and `crates/`. Only the tree is computed from the whole source.
- `lib.setLists` names the runner of the checked commit's tree. It still refuses a `self` that names no commit, now because a list belongs to a commit that can become a version, and `nix:set-lists` keys its lists on that commit.
- A new check-fast task, `nix:tree`, builds the runner at a scratch clone's commit and at a second commit with the same tree, and compares the store paths. It also checks that a third commit, with one more changed file, gives another path, that the built tree is git's tree of each commit, and that the built runner's `--version` names the tree.
- The nix project's test proves the same rule offline: the flake called with two `self`s that name two commits over one source gives one runner path.
- The comments of `flake.nix`, `nix/packages/boomdrive.nix`, `nix/moon.yml` and `nix/tests/set-lists.nix`, and README's sentence on what a build of the runner names, say that the package names the tree.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `family-packages`: the runner's package gives its build the root tree of the flake's whole source in place of the flake's commit, and two commits with one tree give one runner path.
- `binary-cache`: each system's list names the runner of the checked commit's tree, and the reason that a tree with no commit has no list changes.

## Impact

- `flake.nix`, `nix/packages/boomdrive.nix`, `nix/moon.yml` (a new task, `tree`), a new script `nix/tree.sh`, `nix/tests/packages.nix`, `nix/tests/set-lists.nix` and `README.md`.
- The runner's store path changes with every tracked file, not only with `Cargo.toml`, `Cargo.lock` and `crates/`. So the cache builds the runner again for each version of the flake. A landing that changes only the site makes no version (`a-components-paths-hold-every-file-its-release-is-built-from@e133ca6d0956`), so no release takes its runner.
- `boomdrive --version` of the flake's runner prints the tree id after `revision`, in place of a commit. A build by cargo in a checkout still prints the commit, since that is timber's build script (see design).
- No module, host, workflow, gate requirement or release output changes. The set runs no runner, and crew's flake takes the runner's package as it is.
