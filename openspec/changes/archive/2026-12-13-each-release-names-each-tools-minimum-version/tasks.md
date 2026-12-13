# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its specs. Each command runs from the place's root as the
task writes it. Each comment says its point or names the claims it rests
on (`a-code-comment-says-its-point-or-names-a-claim`). No commit of the
change carries a `Host-move` footer: no host takes a step by hand.

## 1. The key is minimum

- [x] 1.1 `nix/least-versions.nix` moves to `nix/minimum-versions.nix`,
  its versions unchanged and its comment saying each is a tool's
  minimum version, a plain SemVer version. `nix/versions.nix` gives each
  tool `minimum` from it, and `nix/versions-json.nix` reads `minimum`
  and names a missing or differing minimum version in its findings.
  `nix/tests/versions.nix` holds each scenario of the family-packages
  requirements `The flake gives each tool's version and minimum version`,
  `Each tool's minimum version is a version no newer than the set's`,
  `The flake gives the text of versions.json` and `The versions of every
  system agree`, with the keys `minimum` and `version` alone in each
  tool's object of `lib.versionsJson`. True when
  `sluice exec main -- moon run nix:test` passes.

## 2. The words and the citations

- [x] 2.1 `cliff.toml`'s `Tools` line says each tool's minimum version is
  in `versions.json`. The README's example of `versions.json` gives
  `minimum`, and the README, `CLAUDE.md` and the comments of
  `flake.nix`, `.config/timber.toml`, `nix/moon.yml`,
  `nix/tests/channels.nix` and `crates/boomdrive/src/flume.rs` cite
  `each-release-names-each-tools-minimum-version` and say "minimum
  version". True when `sluice exec main -- moon run root:format` passes.

## 3. The specs

- [x] 3.1 The delta specs of `family-packages` and `releases` archive
  cleanly. True when `sluice exec main -- moon run root:changes` passes.
