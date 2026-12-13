# Proposal

## Why

Each release's `versions.json` gives each tool's oldest supported
version under the key `minimum`, a plain version. The person asked for a
SemVer range in its place, the user on batch 214, 2026-12-13: "Let's
find a Semvar library and use a Semvar pattern/filter pattern." The
design took the key `requires`, a range in Cargo's version-requirement
syntax, read with the `semver` crate, and the file
`nix/tool-requirements.nix`, in
`each-release-names-each-tools-version-range@d6e9b494e965`, which
supersedes `each-release-names-each-tools-least-version@6bf7d878f195`.
No release has carried `versions.json` yet, so no reader of the key
`minimum` exists.

## What Changes

- **`versions.json` names `requires`.** Each tool's object holds the keys
  `requires` and `version` alone, as
  `{"boom":{"requires":">=0.38.0, <0.40.0","version":"0.39.0"},...}`.
- **`lib.versions` names `requires`.** Each tool of
  `lib.versions.<system>` gives `requires` in place of `minimum`.
- **The file is `nix/tool-requirements.nix`.** It replaces
  `nix/minimum-versions.nix`. Each range keeps the tool's minimum version
  as its lower bound, and its upper bound is the tool's next breaking
  release after the set's version.
- **The `semver` crate reads each range.** A new crate,
  `boomdrive-versions`, a library and a binary, reads a `versions.json`
  with the `semver` crate and names each tool whose version or range it
  does not read, or whose range does not hold its version. `nix:test`
  runs it over the tree's `lib.versionsJson`. No code of the tree parses
  a range by hand.
- The notes' `Tools` line, the README, `CLAUDE.md` and the comments of
  the flake's files say "range", and cite
  `each-release-names-each-tools-version-range`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `family-packages`: `lib.versions` and `lib.versionsJson` give each
  tool's `requires`, from `nix/tool-requirements.nix`, and the flake's
  test holds each range to be one the `semver` crate reads and that
  holds the set's version.
- `releases`: the notes' `Tools` line and the release's `versions.json`
  name each tool's range.

## Impact

- Files: `nix/minimum-versions.nix`, which becomes
  `nix/tool-requirements.nix`, `nix/versions.nix`, `nix/versions-json.nix`,
  `flake.nix`, `nix/tests/versions.nix`, `nix/tests/default.nix`,
  `nix/check.sh`, `cliff.toml`, `README.md`, `CLAUDE.md`, and the
  comments of `.config/timber.toml`, `nix/moon.yml`,
  `nix/tests/channels.nix` and `crates/boomdrive/src/flume.rs`.
- A new crate, `crates/boomdrive-versions`, a member of the workspace and
  the moon project `boomdrive-versions`, with its format, lint, type
  check and test. The runner's package builds `-p boomdrive` alone, so it
  holds none of it.
- No host takes a step by hand: no host reads `lib.versions`'s
  `minimum`, and no release carried `versions.json` before this change.
