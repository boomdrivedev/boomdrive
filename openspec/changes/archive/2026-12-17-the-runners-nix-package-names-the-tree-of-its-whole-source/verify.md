# Verify

The change `the-runners-nix-package-names-the-tree-of-its-whole-source`, verified on
`change/the-runners-nix-package-names-the-tree-of-its-whole-source` at `5f26031c`,
against `bolt/the-runners-package-names-its-whole-sources-tree`.

Verdict: the checks pass and the work holds. The change is ready to archive.

## Checks

`sluice exec bolt/the-runners-package-names-its-whole-sources-tree` ran once, at
`5f26031c` with no uncommitted change: `passed: 35 tasks (28 replayed)`, and it
recorded 7 results under their keys for `5f26031`. Among them, `nix:typecheck`
gave `nix: typecheck: every case holds`, `nix:set-lists` evaluated each
system's list, and `boomdrive:count`, `boomdrive:format` and `boomdrive:lint`
replayed their passes.

The bolt's gate does not run the check-fast tasks that the tasks name as
their own checks. moon's records in this place give their last runs:

| task | exit | ran | at |
|---|---|---|---|
| `nix:test` | 0 | 1797528685 | the work of `3e98b525` before it was committed |
| `nix:tree` | 0 | 1797528885 | `3e98b525`, committed, as `nix/tree.sh` refuses a checkout with changes |

`nix/moon.yml` was last written after `nix:test`'s run, when the `tree` task
was added. `nix:test`'s one reader of that file, `taskOf` in
`nix/tests/set-lists.nix`, ends a task's lines at the next line indented two
spaces or less. The `tree` task's comment begins that way, so the new task
changes nothing that `nix:test` reads. `5f26031c` changes `README.md` alone,
which no check of the nix project reads.

## OpenSpec

- `openspec instructions apply --change the-runners-nix-package-names-the-tree-of-its-whole-source --json`:
  `state: all_done`, each of the 8 tasks done.
- `openspec validate the-runners-nix-package-names-the-tree-of-its-whole-source --strict`:
  `Change 'the-runners-nix-package-names-the-tree-of-its-whole-source' is valid`.

## Requirements and scenarios

### family-packages

**The runner's package names no version and gives its build the revision.**
`nix/packages/boomdrive.nix` takes `source` and `gitMinimal` in place of
`revision`. It drops `env.BOOMDRIVE_REVISION`. It makes `boomdrive-tree`, which
runs `git add --all --force` and `git write-tree` over the source with git's
directory, home and configuration in `$TMPDIR`. The runner's `preBuild`
exports `BOOMDRIVE_REVISION` from that file, and `passthru.tree` gives the
derivation. `flake.nix` passes `source = inputs.self.outPath`. The cargo source
stays `Cargo.toml`, `Cargo.lock` and `crates/`.

- *Every system's runner*: the case `The runner names no version and is given
  its tree` in `nix/tests/packages.nix` checks the name, that there is no
  `version` and no `drvAttrs.BOOMDRIVE_REVISION`, that the tree is named
  `boomdrive-tree` with `source == self.outPath`, and that `preBuild` reads
  `${tree}`. Met.
- *The tree is git's*: `nix/tree.sh` builds `boomdrive.tree` at the clone's
  commit and at the third commit, which changes `README.md`. It checks each
  against `git rev-parse <commit>^{tree}` and checks that the two differ. Met.

**Two commits with one tree give one runner.**

- *Two commits over one source*: the case `Two commits over one source give
  one runner` varies `rev`, `shortRev`, `dirtyRev`, `lastModified` and
  `lastModifiedDate` over one `outPath`. It checks for one `boomdrive` path
  per system. Met.
- *Another source*: the case `Another source gives another runner` varies the
  `outPath` alone. It checks that each system's runner and tree get other
  paths. Met.
- *Built at two commits with one tree*: `nix/tree.sh` builds the runner at the
  clone's commit and at a second commit of the same tree from
  `git commit-tree`. It evaluates the runner at the commit that changes
  `README.md`. It checks for one path at the two commits, another at the
  third, and that the first line of `bin/boomdrive --version` holds the tree.
  The moon task `nix:tree` runs it, tagged `check-fast` alone. Met.

### binary-cache

**The flake lists each system's store paths.**

- *Each system's list*: `nix/tests/set-lists.nix` drops the assertion that the
  runner is built at the commit, and the one that the list does not name the
  runner of a `self` with no commit. It now checks that the list names
  `other.packages.<system>.boomdrive`, from a `self` that names another commit
  over the same source. Met.
- *A package of several default outputs*, and *A package that names one
  output, and one that names none*: unchanged by this change, and held by
  `nix:test`. Met.

**A tree with no commit has no list.** `lib.setLists` still throws where
`inputs.self ? rev` is false. It now throws the words of design D4, and its
comment cites `a-gate-check-fails-what-it-cannot-read`.

- *No commit*: the case `No commit` is unchanged and still holds both halves.
  Met.

### Documents and claims

The comments of `flake.nix`, `nix/packages/boomdrive.nix`, `nix/moon.yml` and
`nix/tests/set-lists.nix` say that the runner names the tree. No file outside
the change names `the-flakes-list-check-keys-on-its-commit`, the withdrawn
claim. `set-lists`' script, `env`, inputs and outputs are unchanged. The
`README.md` sentence names the flake's runner's tree and `nix:tree`, which is
run by hand. Each cites
`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`.

## Findings

None.
