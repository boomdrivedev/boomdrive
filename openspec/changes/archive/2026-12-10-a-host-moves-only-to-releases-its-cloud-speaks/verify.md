# Verify: a-host-moves-only-to-releases-its-cloud-speaks

Branch `change/a-host-moves-only-to-releases-its-cloud-speaks` at `7806b1b5`, cut from `bolt/a-host-takes-only-releases-its-cloud-speaks`.

**Verdict: archived.** The whole checks pass in one run. OpenSpec's checks pass, and the work meets every requirement and scenario of the change's specs.

## The whole checks

The run was `devenv shell -- sluice exec main -- moon run :#check-fast`. Every task tagged `check-static` is also tagged `check-fast`, so this layer holds the gate's. It was run once, and it exits 0: 41 tasks completed, 21 of them from moon's cache. moon caches a task only when it passes, keyed by the task's inputs. A cached task therefore passed at this tree.

- **`nix`**: `format`, `lint` and `mac-sh` pass. `nix:typecheck` runs and reports "every case holds". This includes the case "Each tool offers only what its clouds speak" and the tree check of `nix/store-trees.sh` on all 11 offered versions. `nix:test` reports "every case holds".
- **`root`**: these tasks pass: `format`, `toolchain`, `specs` (32 passed, 0 failed), `changes`, `commits`, `releases`, `versions`, `install` and `workflow`. `changes` reports 1 open change, valid under `--strict` and archiving to valid specs. `releases` passes the cases "the notes' Held back follows Tools, holding boom's held release and why, and no line of flume", "… says the set holds back no release, where no tool's held is an object", and both refusals of a `held` it cannot read.
- **The crates**: `format`, `lint`, `typecheck` and `test` pass for each crate.
  - `boomdrive:test`: 940 of 940 pass.
  - `boomdrive-crew:test`: 197 of 197 pass.
  - `boomdrive-hosted:test`: 234 of 234 pass.
  - `boomdrive-control:test`: 48 of 48 pass.
- **`site`**: `check`, `build`, `test` and `workflow` pass.
- **`site-address`**: `format`, `lint`, `typecheck` and `test` pass.
- **`models`**: `typecheck` passes.

The change does not touch the runner's code, the modules, `flake.lock`, any tool's pin, the workflows or the site: `git diff main...HEAD -- crates nix/modules flake.lock .github site` is empty. In `flake.nix`, only `lib.versions` changes, which gains `held`.

## OpenSpec

- `openspec instructions apply --change a-host-moves-only-to-releases-its-cloud-speaks --json` gives the state `all_done`, with 9 of 9 tasks complete.
- `openspec validate a-host-moves-only-to-releases-its-cloud-speaks --strict` reports that the change is valid.
- `openspec archive a-host-moves-only-to-releases-its-cloud-speaks --yes` archives the change. It is run after this report is committed.

The decision `the-set-holds-each-tool-to-its-record-of-the-clouds-its-hosts-sync-with` is proposed in Boom (version `d191bb47c517`), as the tasks name it. It waits for the person to accept it.

## Requirements and scenarios against the work

Each scenario below has a case, and each case was read and matches its scenario. The evaluated cases are in `nix/tests`, the tree check's cases are in `nix/tests/store-trees.sh`, and the notes' cases are in `check-releases.sh`. Each case holds in the run above.

### store-versions

- **The set names the clouds its hosts sync with.** `nix/clouds.nix` names `https://app.boomdrive.dev` alone, at `8454a0b7bc765995a1e5ed706574d72dc3595869`, with these spoken versions: boom's 1, flume's 1, 2 and 4, millpond's 1 and 2, sluice's 1 to 5, and timber's 1. Each tree is the one that the tasks' **The values** gives. "The tree's clouds" is the typecheck case "Each tool offers only what its clouds speak", which runs `check` on this record.
- **A record of a cloud is in its form.** `cloudsHeld` in `nix/store-versions.nix` checks four things: the origin against `https://` and a host, the commit and each tree against 40 lowercase hex characters, and each version against a whole number above 0. Each failure names the cloud. The cases are "A short commit" and "An origin with a path".
- **Each tool with a store names what its release offers.** `nix/stores.nix` names boom 0.39.0 (1), flume 0.51.0 (1, 2 and 4, under `crates/flume-events/schema`), millpond 0.2.0 (1), sluice 0.122.0 (1 to 5) and timber 0.12.0 (1), with the trees of **The values**, and no `held`. `recordsHeld` fails a record whose `version` is not the set's, naming the tool and both versions. The cases are "A move that does not restate the record", and "The tree's records" in the typecheck.
- **Every tool with a store has a record.** `recordsHeld` fails a tool of `lib.versions` whose source holds `schema` at its root and has no record. It also fails a record of a tool that the set does not hold. The cases are "A tool with a store and no record" (on the set's own timber source) and "A record of a tool the set does not hold".
- **Each recorded tree is the tool's own.** `nix/store-trees.sh` adds each `<schema>/v<N>` folder to a scratch bare repository's index and compares `git write-tree` with the record. That git reads no configuration of the host's or the home's and has no remote. `nix/check.sh typecheck` evaluates `trees`, one line for each of the 11 offered versions, and adds the script's lines to the failures. The cases are "A tree other than the folder's", "A missing folder" and "The folder's own tree", on a scratch source that holds a file, an executable file and a nested folder.
- **The gate holds each tool to each cloud.** `offersHeld` fails each version that a cloud does not speak, or speaks at another tree. The failure names the tool, its release, the version, the cloud, the commit's first seven characters, both trees where they differ, and "the set holds … back". `nix:typecheck` runs it on the tree. The cases are "A version the cloud does not speak", "A version the cloud speaks at another tree", "Two clouds" (one failure, naming only the cloud that does not speak) and "A host that syncs with no cloud".
- **The set names the release it holds back.** `holdsHeld` fails a held version that is no newer than the set's. It also fails a hold whose every offered version every cloud speaks at its tree. The cases are "A hold that a cloud cannot take", "A hold that every cloud now speaks" and "A hold no newer than the set's".

### family-packages

- **The flake gives each tool's version and least version.** `lib.versions.<system>.<tool>` gives `held`, from `heldOf` over `nix/clouds.nix` and `nix/stores.nix`. A tool with no record gives null. "Every system's versions" holds as before. It checks the ten names, `version` and `least`, and no other key. "The tree's holds" expects each tool's `held` to be null on every system. "The runner and the plugins are not tools of the versions" holds as before.
- **The set says why it holds a release back.** `heldOf` gives `{ version, why }`. `why` is one clause for each cloud and version, joined by `; `. The cases "A version that no cloud speaks" and "A version at another tree" compare the exact words of the scenarios.

### releases

- **The notes name each release the set holds back.** `release.sh notes` sets `extra.held` to `{ name, version, why }` for each tool whose `held` is an object, sorted by name. After `Tools`, `cliff.toml` prints `### Held back`: one line `- <tool> <version>: <why>` for each held release, or "The set holds back no release." The cases are "A held release" and "No held release". The heading cases of `Moving a host` and the chore now expect `### Held back` after `### Tools`.
- **release.sh notes refuses a versions file it cannot read.** The jq guard accepts `held` only when it is absent, null, or an object whose `version` and `why` are strings. The refusal names the file and prints no notes. The refusal loop covers "What is not a versions file" and both files of "A hold it cannot read". "No versions file" holds as before.

### The words

`CLAUDE.md` and `README.md` say four things: the set holds each tool to the clouds that `nix/clouds.nix` names, a change that moves a tool's tag restates its record in `nix/stores.nix`, a change of a cloud's deploy sets its record in `nix/clouds.nix`, and each release names under `Held back` each release that the set holds back. `root:format` passes.
