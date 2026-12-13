# Design

## Context

`each-release-names-each-tools-version-range@d6e9b494e965` supersedes
`each-release-names-each-tools-least-version@6bf7d878f195`. Each tool of
`versions.json` holds two keys: `version`, its version in the set, and
`requires`, the SemVer range of its versions that the set runs with, in
Cargo's version-requirement syntax. The `semver` crate, the library that
Cargo uses, reads each range, and no code of the family parses a range
by hand. `nix/tool-requirements.nix` names each tool's range, and each
range holds the set's version of the tool. A range that the `semver`
crate does not read, or that does not hold the set's version, breaks it.

## Decisions

### 1. One key from the file to the flake

The key is `requires` in `lib.versions.<system>.<tool>`, in
`versions.json` and in the findings of `nix/versions-json.nix`, and
`nix/tool-requirements.nix` names each range by the tool.
`lib.versionsJson` serializes `lib.versions`, so the two give one key.
`builtins.toJSON` sorts the keys: each tool's object reads
`{"requires":...,"version":...}`.

### 2. Each range runs from the minimum version to the next breaking release

Each range is `>=<low>, <<high>>`. `<low>` is the tool's minimum version
of before, unchanged. `<high>` is the next breaking release after the
set's version as Cargo counts it: the next minor version while the major
is 0, as `0.40.0` after boom `0.39.0`, and the next major version after
it, as `2.0.0` after Ghostty `1.4.0`. So a range names the releases the
set runs with, and leaves out a breaking release that no check of the set
has seen. A change that moves a tool's tag past `<high>` fails the test
until it sets the tool's range, as the claim asks.

Rex's version, `0.1.0-preview.14`, is a prerelease. Its range is
`>=0.1.0-preview.14, <0.2.0`: the `semver` crate matches a prerelease
only against a comparator of the same major, minor and patch that names
a prerelease, which the lower bound is.

Options: `>=<low>` alone, which says nothing of a breaking release; a
caret range of the set's version, as `^0.39.0`, which leaves out the
older releases the set runs with.

### 3. A crate of its own reads the ranges

The `semver` crate is Rust, so a crate reads the ranges:
`crates/boomdrive-versions`, the moon project `boomdrive-versions`. Its
library reads the text of a `versions.json` and gives each finding: a
text that is no object of tools, a tool with a key other than `version`
and `requires` or without one of them, a version that the `semver` crate
does not read as a version, a range that it does not read as a
requirement, and a range that does not hold the tool's version. Its
binary, `boomdrive-versions`, reads the text on standard input, prints
each finding on a line, and exits 1 where any stands.

`nix:test` runs the binary over the text of the tree's
`lib.versionsJson`, by `nix/check.sh`, and names each finding as a
failure of the case `The semver crate reads each tool's range`. The nix cases
keep what Nix can hold without reading a range: each tool of the set
has a range that is a string, and no other tool has one.

Options: a module of the runner's crate, whose package is the one binary
`boomdrive` and names no version
(`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`);
the check in `nix:release-versions`, whose job installs no Rust and
which runs only once `main` has landed the range; a range read in Nix,
which is a range parsed by hand.

### 4. The runner's least Flume is out of scope

`crates/boomdrive/src/flume.rs`'s `LEAST` is a constant of the runner's
code, a version it compares, and no range of a file. Its comment cites
the claim, so the citation moves to
`each-release-names-each-tools-version-range`, and the constant keeps
its name.

### 5. No host step

No release has attached `versions.json`, and no module reads
`lib.versions`'s second key: `nix/modules/set-versions.nix` reads
`version` alone. So no commit carries a `Host-move` footer.
