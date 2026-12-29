# Design

## Context

See proposal.md for why. What shapes the approach:

- `nix/packages/boomdrive.nix` sets `env.BOOMDRIVE_REVISION` to the flake's `self.rev or self.dirtyRev or "unknown"`. `crates/boomdrive/build.rs` passes that value to the binary, which prints it after `revision` in `boomdrive --version`. Where the variable is empty, a cargo build reads git's `HEAD` instead. `build.rs`, `build/revision.rs` and `src/version.rs` are timber's code, taken through boomdrivedev/flume's at `b3eee8ab`.
- The runner's cargo source is `Cargo.toml`, `Cargo.lock` and `crates/`, each copied on its own, so evaluation never lists the tree's root (commit `1d391cbe`: a cargo task beside the evaluation made and renamed an entry there).
- Nix exposes no tree id of a flake's source. On Nix 2.34.8, `sourceInfo` of this flake holds `lastModified`, `lastModifiedDate`, `narHash`, `rev`, `revCount`, `shortRev` and `submodules`. A Nix string cannot hold the NUL byte that each git object header holds, so evaluation cannot compute a git id either.
- The source of a `git+file` or `github:` flake is its tracked files. Nix names that store path by the files' contents, so two commits that hold one tree give one source path.
- `nix:typecheck` and `nix:test` evaluate against a dummy store, with a `self` whose `outPath` is the tree's own path as a plain string. `nix:set-lists` evaluates the real flake and builds nothing. No gate builds a Nix package.
- The family's other flakes, sluice's, Flume's, boom's, millpond's and Rollway's, each give their build `self.rev or self.dirtyRev or "unknown"` today. None computes a tree yet, so the runner's package is the first.

A prototype on deneb, in a scratch clone of this checkout with D1 and D2 applied, gave one runner path, `…-boomdrive`, at two commits with one tree. The built tree equalled `git rev-parse HEAD^{tree}` of the clone.

## Goals / Non-Goals

**Goals:**

- The runner's derivation reads nothing that differs between two commits that hold one tree.
- What the binary names is git's own tree id, so `git log --all --format='%H %T'` finds the commits that hold it.

**Non-Goals:**

- The cargo build's naming and the `--version` line. A cargo build in a checkout still names `HEAD`'s commit, and the line still says `revision`. See D3.
- The other tools' flakes. Each names its tree in a change of its own. When a second flake computes its tree, the two take one owner's code for it (`a-rule-two-tools-apply-has-one-owner`).
- How each version of the flake gets the list of its own landing, which the cache bolt decides. This change makes the runner of the tested commit the runner of the landed commit, and changes no gate requirement.

## Decisions

### D1. A derivation of the whole source computes the tree with git

`nix/packages/boomdrive.nix` takes `source`, the flake's whole tracked source, and `gitMinimal`. It makes the derivation `boomdrive-tree`:

```nix
tree = runCommandLocal "boomdrive-tree" {
  nativeBuildInputs = [ gitMinimal ];
  inherit source;
} ''
  export HOME="$TMPDIR" GIT_CONFIG_NOSYSTEM=1 GIT_DIR="$TMPDIR/git" GIT_WORK_TREE="$source"
  git init --quiet
  git add --all --force
  git write-tree > "$out"
'';
```

`flake.nix` gives it `source = inputs.self.outPath`, a string, and never the path `../..`, so evaluation copies nothing and lists no entry of the root.

- The source holds only tracked files, so `--force` adds each of them, also one that `.gitignore` names. `GIT_DIR` lies outside the source, so git writes nothing into the store path and asks no ownership question of it. `HOME` and `GIT_CONFIG_NOSYSTEM` keep the builder's git configuration out.
- The derivation is local and tiny, so the cache never needs to hold it. It is in the runner's build closure only. The binary holds the id, not the path.
- Not taken: `self.rev`, which differs between the tested and the landed commit. `self.narHash`, or the digest of the cargo source, which are not git's ids, so no reader can find a commit by them, and the brief forbids them. Import from derivation, which builds during evaluation, which `nix:set-lists` and the dummy store's checks cannot do. A tree from the command line or the environment, which breaks `a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`.

### D2. The runner's build reads the tree, and its cargo source stays narrow

The runner drops `env.BOOMDRIVE_REVISION` and the `revision` argument. Its `preBuild` runs `export BOOMDRIVE_REVISION="$(cat ${tree})"`, and `passthru.tree` gives the tree derivation, so a check can build it alone. The cargo source stays `Cargo.toml`, `Cargo.lock` and `crates/`.

- The runner's inputs are now its cargo source, its vendored crates and `boomdrive-tree`, whose one input from the tree is the source's store path. None of them names a commit, a dirty revision or a date.
- The variable keeps its name. `build.rs` reads `BOOMDRIVE_REVISION`, and renaming it would change timber's code.
- Not taken: the whole source as the cargo source. It still needs the id computed, and it changes the scenario *The runner from this tree*.

### D3. The line and the cargo build stay timber's

`boomdrive --version` of the flake's runner prints `boomdrive revision <tree>, built by <rustc> for <target>`. git takes a tree id wherever it takes a revision, as in `git show <tree>`. A cargo build in a checkout still names `HEAD`'s commit.

- Why: `build.rs`, `build/revision.rs` and `src/version.rs` are timber's code at a named revision (`a-rule-two-tools-apply-has-one-owner`). Each tool's cargo build moves when timber's does. The builds that reach a host and the cache are the flake's, so the mismatch that the proposal names is fixed here.
- Not taken: a `git rev-parse HEAD^{tree}` in this repository's `build.rs` alone, and the word `tree` in the line. That would fork the owner's code. The word `tree` would also mislabel the commit that a cargo build still names.

### D4. A tree with no commit still has no list, for a new reason

`lib.setLists` still throws where `inputs.self ? rev` is false. Its words become `lib.setLists: the tree holds changes that no commit holds, and a list is kept under its commit`. `nix:set-lists` keeps its key, moon's `$vcsRevision` and its inputs. The runner's path names the tree, which files outside the task's inputs also change, and the commit fixes the tree.

- Not taken: lists of a tree with changes, without the throw. A run in a place with an uncommitted change outside the task's inputs would keep that tree's lists under the commit's key. A later run at the commit would then replay them.
- Not taken: a key of every tracked file and no commit, with inputs that negate each `.gitignore` entry, as `root:format`'s do. The candidate would then replay the agent's lists, which saves one evaluation, about 25 seconds. But it adds a second copy of that negation list to keep in step, and a mistake in it replays the lists of another tree.

### D5. `nix:tree` builds the runner at two commits with one tree

`nix/tree.sh`, run by the new task `tree` in `nix/moon.yml`, works in a scratch folder that it removes:

1. It fails, building nothing, where the checkout's tracked files hold uncommitted changes, since it checks the commit that the checkout is at.
2. It clones that commit, `git clone --quiet --depth 1 "file://<checkout>"`, and makes a second commit with the same tree and the first as its parent, `git commit-tree`. It then makes a third commit that adds a line to `README.md`. It gives git and Nix a home, caches and configuration in the scratch folder (`a-test-reads-no-file-of-its-hosts-home`).
3. For the host's system, it checks out each commit detached and evaluates `git+file://<clone>#packages.<system>.boomdrive.outPath`. It builds the runner at the first commit and at the second. It also builds `boomdrive.tree` at the first commit and at the third.
4. It holds that the two builds give one path and that the third commit's path differs. It holds that each built tree is `git rev-parse <commit>^{tree}` and that the two trees differ. It holds that the first line of the built runner's `boomdrive --version` holds the first commit's tree.

Each failure is one line, `nix: tree: <what>`, as `nix/check.sh` writes its own. The task is tagged `check-fast` alone, so no gate runs it, since no nix build runs in a gate. Its key is the same as `set-lists`': the flake's files and the runner's source, with moon's `$vcsRevision` in its `env`, since it checks the commit that the checkout is at. It runs from the workspace root with moon's `system` toolchain.

- The second build finds the first one's path in the store and builds nothing. Checking that is the point.
- Not taken: the check inside `nix:test`. That suite evaluates against a dummy store with no daemon, and builds nothing.
- Not taken: comparing evaluated paths alone. Only a build shows that the binary names the tree.

### D6. The nix project's test proves the rule offline

`nix/tests/packages.nix`'s case on the runner's revision holds the scenario *Every system's runner*. Two new cases hold *Two commits over one source* and *Another source*. Each calls `t.flake.outputs` with a `self` of its own fixed point, as `nix/tests/set-lists.nix` does. The first case varies `rev`, `shortRev`, `dirtyRev`, `lastModified` and `lastModifiedDate` over one `outPath`. The second varies the `outPath` alone. `nix/tests/set-lists.nix` drops its assertions that the runner is built at the commit and that a `self` with no commit gives another runner. It holds instead that the runner's line is the one that a `self` naming another commit over the same source gives.

## Risks / Trade-offs

- [The runner's path now changes with every tracked file, `README.md` or the site among them, so the cache builds it again for each version.] → This is what `a-build-names-its-revision-and-takes-nothing-from-outside-its-tree` asks. A version needs a change in the component's paths anyway, and a landing of the site alone makes no version (`a-components-paths-hold-every-file-its-release-is-built-from`).
- [A file that `git add` treats in another way than the commit did, such as a `.gitattributes` filter, a submodule or a symlink, gives a tree that no commit holds.] → The tree holds none of these today: no `.gitattributes`, no `.gitmodules` and no symlink. Even so, the build stays one store path for two commits with one tree. `nix:tree` compares the built tree with git's own each time it runs.
- [A `path:` evaluation of the flake also takes untracked files.] → Hosts and the cache take the flake by `github:` or `git+file:`, whose sources are the tracked files. A `path:` evaluation names the tree of the files that it holds.
- [`nix:tree` makes a full Rust build of the runner the first time that it sees a tree.] → It runs only by hand, in `check-fast`. A second run at the same tree finds the path in the store.
- [A cargo build still names a commit, which `a-build-names-its-revision-and-takes-nothing-from-outside-its-tree` does not allow.] → D3. The flake's build, which reaches hosts, complies. The cargo build moves with timber's code.

## Migration Plan

Nothing moves on a host. The runner's store path changes once, and crew's flake takes the next set as it takes every set. To roll back, revert the change. No state or configuration depends on it.
