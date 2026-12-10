# Proposal

## Why

A host takes a tool's release only once the cloud that it syncs with runs a commit of boomdrive-cloud's main that speaks each store version that the release offers (`a-host-takes-a-release-only-once-its-cloud-speaks-its-versions@7fc1f50ecc16`). A host syncs with a deployed cloud, which can run an older commit of main than the one a tool's gate reads, and that cloud refuses each event of a version it does not speak, so the host's stores stop syncing. Today the set holds a tool back only by hand: the commit that moves a pin reads the cloud's pins and says in its body and in `flake.nix`'s comments why boom stays at v0.39.0. Nothing in the gate refuses a move that the cloud cannot take, and no release says which release it holds back and why.

## What Changes

- **The clouds the set's hosts sync with.** `nix/clouds.nix` names each cloud by the origin that a host's `host.toml` gives it, `https://app.boomdrive.dev` alone at first. Each cloud names the full commit of boomdrive-cloud's main that it runs, and for each store, each version that commit's pin marks spoken, with the version's git tree.
- **What each release offers.** `nix/stores.nix` names each tool of the set that keeps a store: its schema folder in the tool's tree, the set's release of the tool, and each store version that release offers, with its tree. It also names, for a tool, the newest release that the set holds back, with each store version and tree that release offers.
- **The gate holds each move.** `nix:typecheck`, which the gate runs, fails where a tool of the set offers a store version that a cloud does not speak at the same tree, naming the tool, its release, the store version, the cloud and the commit it runs. It fails where a record of a release is not the set's release, where a recorded tree is not the tree of the tool's own folder at its tag, where a tool with a store has no record, and where a held release is one that every cloud now speaks.
- **The set says what it holds back.** `lib.versions.<system>.<tool>` gives `held`: null, or the release held back and why, in words that name each store version, cloud and commit. A release's notes print a section `Held back` after `Tools`, one line for each held release, or one line that says the set holds back no release.

## Capabilities

### New Capabilities

- `store-versions`: the clouds the set's hosts sync with and the store versions each speaks, the store versions each tool's release offers, the gate's hold of each tool to its clouds, and each release the set holds back with why.

### Modified Capabilities

- `family-packages`: `lib.versions.<system>` gives each tool's `held`, the release the set holds back and why, or null.
- `releases`: the notes name each release the set holds back after `Tools`, and `release.sh notes` refuses a versions file whose `held` it cannot read.

## Impact

- New: `nix/clouds.nix`, `nix/stores.nix`, the check of both in `nix/tests`, and a script that computes a folder's git tree for the type check.
- `flake.nix`: `lib.versions` gives `held`. `nix/check.sh`: the type check runs the tree check.
- `release.sh` and `cliff.toml`: the section `Held back`. `check-releases.sh`: its cases.
- `CLAUDE.md` and `README.md`: the set holds each tool to the clouds its hosts sync with, and a release names what it holds back.
- A change that moves a tool's tag restates that tool's record in `nix/stores.nix` in the same change. A deploy of the cloud that a host syncs with reaches the set by a change that sets the cloud's commit and spoken trees in `nix/clouds.nix`.
- The gate reaches no network and boomdrive-cloud's repository is private, so the set reads the cloud only from its own record.
- No host takes a step by hand. The runner's code, the modules and the cache's workflow do not change.
