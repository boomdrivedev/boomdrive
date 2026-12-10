# Design

## Context

See proposal.md for why. The claims this design relies on:

- `a-host-takes-a-release-only-once-its-cloud-speaks-its-versions@7fc1f50ecc16`: the rule this change carries out.
- `a-host-takes-a-release-only-through-each-pin-that-gated-it@672712b6dffe`: a release reaches a host only through each pin that its own gate passed, and a release that the next pin cannot take leaves the host on the release it has. The set's pin of a tool is one such pin, so the set's gate is where the hold goes.
- `the-gate-proves-the-flakes-set-with-its-own-binaries@b0f595f12934`: a tool's tag moves only with the lock, in a change that the gate passes.
- `a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it@f511e3231b9e`: boomdrive-cloud pins each store in `workers/control-plane/stores/<store>/pin.json`, each version with its git tree and its `spoken` mark.
- `a-released-schema-version-never-changes@063543dc9215`: a version that only beta releases carry can change under its number, so a version is the same version only at the same tree.
- `each-tool-offers-only-schema-versions-the-cloud-speaks@91d76824b72e` and `flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds@6ea86f2f96a5`: each tool writes only the versions of its own list, `SPOKEN`, which can be fewer than the folders its schema holds.
- `each-release-names-each-tools-least-version`: the notes already name each tool's version and least version, from `lib.versions`.

What the tree has today:

- The gate runs `check-static` alone. Of the nix project, `nix:typecheck` is the task the gate runs; `nix:test` is run by hand. Neither reaches the network, and both evaluate against no store, reading the flake's inputs as plain files.
- boomdrive-cloud's repository is private, and its deployed Worker answers no public call that names its commit or its spoken versions. A host names its cloud by `cloud_origin` in `host.toml`, as `https://app.boomdrive.dev`.
- A move of a tool today reads the cloud's pins by hand. The commit that took boom v0.39.0 names production's cloud at boomdrive-cloud main `8454a0b7` and holds each tag's schema folder to the pin's trees.
- At the set's pins, each offered version's folder has the tree that `8454a0b7`'s pin marks spoken: boom v0.39.0's version 1 (`831bc9d9`), flume v0.51.0's versions 1, 2 and 4 under `crates/flume-events/schema`, millpond v0.2.0's version 1, sluice v0.122.0's versions 1 to 5, and timber v0.12.0's version 1. headwater keeps no store.

## Goals / Non-Goals

**Goals:**

- The gate refuses a move of a tool whose release offers a store version that a cloud of the set's hosts does not speak at the same tree.
- The set names each release it holds back, and why, in `lib.versions` and in each release's notes.

**Non-Goals:**

- No change to a host's modules: a host takes one set, and the set holds a tool back for every host.
- No read of the cloud at run time, and no change to boomdrive-cloud or to any tool.
- No move of any tool's pin. boom v0.42.0 offers only version 1, at the spoken tree, and moving to it is a bump of its own.

## Decisions

### 1. The set reads the clouds from its own record

`nix/clouds.nix` names each cloud by the origin that `host.toml` gives it. Each cloud gives `commit`, the full id of the commit of boomdrive-cloud's main that it runs, and `stores`, each store's spoken versions with their trees, as that commit's pins give them. The record starts with `https://app.boomdrive.dev` at `8454a0b7bc765995a1e5ed706574d72dc3595869`. A deploy of a cloud reaches the set by a change that sets its commit and its stores in the same change.

```nix
{
  "https://app.boomdrive.dev" = {
    commit = "8454a0b7bc765995a1e5ed706574d72dc3595869";
    stores = {
      boom."1" = "831bc9d9bcfa…";
      flume = { "1" = "96fc5bc5be93…"; "2" = "b4b4320f71bb…"; "4" = "27c82ff6182d…"; };
      # millpond's 1 and 2, sluice's 1 to 5, timber's 1
    };
  };
}
```

Options:

1. A record in the set's tree, which the type check reads (chosen).
2. boomdrive-cloud as a flake input at the commit the cloud runs. Not taken: the repository is private, so no host could lock the set.
3. A public call of the cloud that names its commit and its spoken versions, read by the move. Not taken: the gate reaches no network, so the gate could not hold the move, and the call is a change of the cloud's.
4. A hold in each host's modules, from its own `host.toml`. Not taken: a host takes one set, so a hold for one host would need the set to carry two releases of a tool.

The set holds a tool back for every host, whatever cloud each one syncs with. A host that syncs with no cloud is held back too, which the rule allows.

This is the decision `the-set-holds-each-tool-to-its-record-of-the-clouds-its-hosts-sync-with`, proposed to Boom with this change, its cause the rule it carries out.

### 2. A version is spoken only at its tree

The check compares each offered version by its number and its git tree. By number alone, boom v0.40.0 would pass: it offers version 1, which the cloud speaks, but its version 1 differs from the tree that the cloud's pin holds (`a-released-schema-version-never-changes`).

### 3. The set records what each release offers

`nix/stores.nix` names each tool with a store: `schema`, its folder in the tool's tree; `version`, the set's release; and `offers`, each version that release writes, with its tree. The offered versions are the tool's `SPOKEN` list, not its folders: boom v0.42.0 holds `schema/v2` and writes version 1 alone. Each tool keeps `SPOKEN` in a Rust file of its own, in a form of its own, so the set does not read it.

```nix
{
  flume = {
    schema = "crates/flume-events/schema";
    version = "0.51.0";
    offers = { "1" = "96fc5bc5be93…"; "2" = "b4b4320f71bb…"; "4" = "27c82ff6182d…"; };
  };
  boom = {
    schema = "schema";
    version = "0.39.0";
    offers."1" = "831bc9d9bcfa…";
    # held = { version = "0.42.0"; offers."2" = "…"; };
  };
}
```

The check holds the record to the tree three ways. `version` is the set's version of the tool, so a change that moves a tag restates the record. Each offered version's folder exists, and its git tree is the record's. Each tool of `lib.versions` whose source holds `schema` at its root has a record; flume's folder is elsewhere, and flume has a record.

### 4. A script computes each folder's git tree

Nix cannot compute a git tree: a tree object holds raw object ids, and a Nix string holds no NUL byte. So `nix/store-trees.sh` takes one line for each offered version, `<tool> <version> <folder name> <folder path> <tree>`, adds the folder to the index of a scratch repository, and compares `git write-tree` of it with the record. git reads no configuration of the host's and reaches no remote. It prints one line for each failure and exits 0, as the evaluated cases do. `nix/check.sh typecheck` evaluates the lines from `nix/tests` and runs the script, so the gate runs it. Its own cases, on scratch folders, run in `nix/check.sh test` from `nix/tests/store-trees.sh`.

### 5. The checks are functions over the records

`nix/store-versions.nix` gives the evaluated checks and the hold's words as functions of the records, the set's versions and the tools' sources, as `leastHeld` in `nix/tests/versions.nix` is. `flake.nix` calls it for `lib.versions`'s `held`. `nix/tests/typecheck.nix` calls it on the tree's own records, and `nix/tests/store-versions.nix` calls it on fixtures for each scenario. Each failure is one line, as each case's are.

The words of a failure name what a reader needs to act: the tool, its release, the store version, the cloud, the first seven characters of its commit, both trees where they differ, and that the set holds the tool back.

### 6. A hold is recorded and checked

Once the gate refuses a move, the set stays on the release it has. The change that holds the tool back names the release under the tool's `held` in `nix/stores.nix`, with each version it offers and its tree. The check fails where the held release is no newer than the set's, and where every cloud speaks each version it offers at its tree, since the set can then move. A change that sets a cloud's newer commit therefore drops each hold that the commit releases.

`lib.versions.<system>.<tool>.held` is null, or `{ version, why }`, with `why` computed from the records. `release.sh notes` sets git-cliff's `extra.held` from the versions file, and `cliff.toml` prints `Held back` after `Tools`. Words in the record were not taken: computed words cannot go stale against the records.

## Risks / Trade-offs

- [The record of a cloud is written by a change, and goes stale when the cloud deploys again] → A cloud keeps each spoken version, so a stale record holds a tool back longer and never lets a move through. A cloud deployed again at an older commit is the one case it misses, and the change that deploys it sets the record.
- [The record of what a release offers is written by hand at each move] → The check holds `version` to the set's and each tree to the tool's folder, so only the list of versions is the writer's, read from the tool's `SPOKEN`.
- [The type check now runs git] → The script reads only the inputs' folders as plain files, in a scratch repository, and the devenv shell pins git.
- [One set for every host holds a tool back for a host whose cloud already speaks it] → The rule allows a host to be behind, and a host can override a tool of the set.

## Migration Plan

The change lands with the record of production's cloud at `8454a0b7` and no hold, since every tool of the set offers only what that commit speaks. Nothing changes on a host. Rollback is a revert of the change.
