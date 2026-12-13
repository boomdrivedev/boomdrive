# Proposal

## Why

Each release's `versions.json` gave each tool's oldest supported version
under the key `least`, which is no word that software uses for it. The
person refused it, the user on batch 214, 2026-12-13: "Since when would
there ever be a fucking config in software development with the key
`least`? We use words like `min` or `minimum`, or `max` and `maximum`,
or we use semantic release syntax." The design took `minimum`, a plain
SemVer version, and the file `nix/minimum-versions.nix`, in
`each-release-names-each-tools-minimum-version@6d66095726f4`, which
supersedes `each-release-names-each-tools-least-version@6bf7d878f195`.
No release has carried `versions.json` yet, so no reader of the key
`least` exists.

## What Changes

- **`versions.json` names `minimum`.** Each tool's object holds the keys
  `minimum` and `version` alone, as
  `{"boom":{"minimum":"0.38.0","version":"0.39.0"},...}`.
- **`lib.versions` names `minimum`.** Each tool of
  `lib.versions.<system>` gives `minimum` in place of `least`.
- **The file is `nix/minimum-versions.nix`.** `nix/least-versions.nix`
  moves to it, unchanged in its versions.
- The notes' `Tools` line, the README, `CLAUDE.md` and the comments of
  the flake's files say "minimum version", and cite
  `each-release-names-each-tools-minimum-version`.
- `nix/tests/versions.nix` holds the key `minimum` and the file's new
  name.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `family-packages`: `lib.versions` and `lib.versionsJson` give each
  tool's `minimum`, from `nix/minimum-versions.nix`.
- `releases`: the notes' `Tools` line and the release's `versions.json`
  name each tool's minimum version.

## Impact

- Files: `nix/least-versions.nix`, which becomes
  `nix/minimum-versions.nix`, `nix/versions.nix`, `nix/versions-json.nix`,
  `flake.nix`, `nix/tests/versions.nix`, `cliff.toml`, `README.md`,
  `CLAUDE.md`, and the comments of `.config/timber.toml`, `nix/moon.yml`,
  `nix/tests/channels.nix` and `crates/boomdrive/src/flume.rs`.
- No host takes a step by hand: no host reads `lib.versions`'s
  `least`, and no release carried `versions.json` before this change.
