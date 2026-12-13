# Design

## Context

`each-release-names-each-tools-minimum-version@6d66095726f4` supersedes
`each-release-names-each-tools-least-version@6bf7d878f195`. It names the
key of each tool's oldest supported version `minimum`, a plain SemVer
version, beside `version`, and the file that holds those versions
`nix/minimum-versions.nix`. A key of `versions.json` other than
`version` and `minimum`, such as `least`, breaks it.

## Decisions

### 1. One word from the file to the flake

The key is `minimum` in `nix/minimum-versions.nix`'s name, in
`lib.versions.<system>.<tool>`, in `versions.json`, and in the findings
of `nix/versions-json.nix`. `lib.versionsJson` serializes
`lib.versions`, so the two give one key. `builtins.toJSON` sorts the
keys: each tool's object reads `{"minimum":...,"version":...}`.

Options: `min`, which the claim does not name; a SemVer range such as
`">=0.38.0"`, which a reader parses before it compares, and which the
test of `nix/tests/versions.nix` cannot hold to be no newer than the
set's version with `builtins.compareVersions`. The claim takes
`minimum`, a plain version.

### 2. The runner's least Flume is out of scope

`crates/boomdrive/src/flume.rs`'s `LEAST` is a constant of the runner's
code, no key of a file. Its comment cites the claim, so the citation
moves to `each-release-names-each-tools-minimum-version`, and the
constant keeps its name.

### 3. No host step

No release has attached `versions.json`, and no module reads
`lib.versions`'s second key: `nix/modules/set-versions.nix` reads
`version` alone. So no commit carries a `Host-move` footer.
