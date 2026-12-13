# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its specs. Each command runs from the place's root as the
task writes it. Each comment says its point or names the claims it rests
on (`a-code-comment-says-its-point-or-names-a-claim`). No commit of the
change carries a `Host-move` footer: no host takes a step by hand.

## 1. The crate that reads the ranges

- [x] 1.1 `crates/boomdrive-versions`, a member of the workspace and the
  moon project `boomdrive-versions` that `.moon/workspace.yml` lists,
  with `format`, `lint` and `typecheck` tagged `check-fast` and
  `check-static`, `test` tagged `check-fast`, and `test-files` in no
  layer, as each crate's. Its library reads the text of a
  `versions.json` with the `semver` crate and gives each finding of the
  requirement `The semver crate reads each tool's version and range`; its binary
  reads the text on standard input, prints each finding on a line and
  exits 1 where any stands. Its tests hold each scenario of that
  requirement. True when
  `sluice exec main -- moon run boomdrive-versions:test` passes.

## 2. The key is requires

- [x] 2.1 `nix/minimum-versions.nix` moves to `nix/tool-requirements.nix`,
  each tool's range `>=<its minimum version>, <<the next breaking
  release after the set's version>>`, as design Decision 2 gives it.
  `nix/versions.nix` gives each tool `requires` from it, and
  `nix/versions-json.nix` reads `requires` and names a missing or
  differing range in its findings. `nix/tests/versions.nix` holds each
  scenario of the family-packages requirements `The flake gives each
  tool's version and range`, `The flake gives the text of
  versions.json`, `The versions of every system agree` and `Each tool
  of the set has a range`, with the keys `requires` and `version` alone
  in each tool's object of `lib.versionsJson`. `nix/check.sh test` runs
  `boomdrive-versions` over the tree's `lib.versionsJson`, as `The
  flake's test reads the tree's ranges with the semver crate` asks. True
  when
  `sluice exec main -- moon run nix:test` passes.

## 3. The words and the citations

- [x] 3.1 `cliff.toml`'s `Tools` line says each tool's range is in
  `versions.json`. The README's example of `versions.json` gives
  `requires`, and the README, `CLAUDE.md` and the comments of
  `Cargo.toml`, `flake.nix`, `.config/timber.toml`, `nix/moon.yml`,
  `nix/tests/channels.nix` and `crates/boomdrive/src/flume.rs` cite
  `each-release-names-each-tools-version-range` and say "range". True
  when `sluice exec main -- moon run root:format` passes.

## 4. The specs

- [x] 4.1 The delta specs of `family-packages` and `releases` archive
  cleanly. True when `sluice exec main -- moon run root:changes` passes.
