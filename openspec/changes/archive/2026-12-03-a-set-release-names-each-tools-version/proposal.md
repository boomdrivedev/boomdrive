# Proposal

## Why

The brief: "Each release of the set lists, in its release notes, the version of crew, flume, sluice and each other tool it holds, the least version each one runs with, and any step a host takes to move to it."

The claim `each-release-names-each-tools-least-version` says that each release of the set names the least version of each tool that it runs with, and the versions that it was checked against. No release does this today. A release's notes are git-cliff's groups of the commits since the newest tag, and nothing more. A person who reads `v0.50.0`'s notes cannot tell which Flume, sluice or crew the set holds, which older release of each the set still runs with, or what a host does by hand before it moves. The claim `a-release-that-changes-a-kept-field-names-the-hosts-move-in-its-notes` asks for that move in the notes, but the notes print only the first line of each commit, so a move written in a commit's body never reaches them.

## What Changes

- **The least version of each tool is kept in the tree.** A new file, `nix/least-versions.nix`, names the least version of each tool of the set that the set runs with: boom, crew, flume, ghostty, herdr, millpond, pendingyou, plannotator, plannotator-tui, portless, rex, sluice, timber and worktrunk. The runner is not in it, since the release is the runner's own version. A change that moves a tool's tag sets that tool's least version in the same change.
- **The flake gives each tool's version and least version.** A new output, `lib.versions.<system>`, gives each tool of that file its version, as the set's package for the system reports it, and its least version.
- **The flake's test holds the file to the set.** The file names each of those tools and no other. Each least version is a version no newer than the set's. Each tool's version is the same on every system the flake gives.
- **A host's move by hand is a commit footer.** A commit whose change asks a host to do a step by hand names that step in a footer `Host-move: <the step>`. git-cliff keeps each such commit in the release, whatever its type, so no move is lost.
- **The notes name the tools and the moves.** `release.sh notes <tag> <versions>` takes the file of `lib.versions` as a second argument. git-cliff renders the notes from its own context, with the tools added. After git-cliff's groups the notes hold a section **Moving a host**, one line for each `Host-move` footer with its commit's link, or a line that says no step is needed. Then a section **Tools**, a table of each tool, its version and its least version, by name.
- **The workflow `release` and `release-preview` give the versions.** The workflow evaluates `lib.versions.x86_64-linux`, the system it runs on, and passes the file to `release.sh notes`. `release-preview` passes the versions that the devenv shell evaluates for its own system. Both still build nothing.
- **jq is pinned.** `release.sh notes` adds the tools to git-cliff's context with jq, from the flake's nixpkgs, as git-cliff is. The devenv shell pins its version, and `root:toolchain` asserts it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `releases`: the notes name a host's moves and each tool's version and least version; `release.sh notes` takes the set's versions; the workflow `release` evaluates them; a commit with a `Host-move` footer is released whatever its type.
- `family-packages`: the flake gives each tool's version and least version as `lib.versions.<system>`, and its test holds the least versions to the set.

## Impact

- New file: `nix/least-versions.nix`.
- `flake.nix`: the output `lib.versions`.
- `nix/tests/`: a new file of cases for the least versions and `lib.versions`, imported by `nix/tests/default.nix`.
- `cliff.toml`: a commit parser for the `Host-move` footer, and the template's two new sections.
- `release.sh`: `notes` takes the versions file, and renders from git-cliff's context.
- `.github/workflows/release.yml`: a step that evaluates the versions; `release.sh notes` given the file, with jq.
- `devenv.nix`: jq pinned, the shell's versions file, and `release-preview` through `release.sh notes`.
- `check-toolchain.sh`: jq's version asserted.
- `check-releases.sh`: the new and changed scenarios, a fixture of versions, and the workflow's new lines.
- `moon.yml`: `root:releases`'s inputs.
- `CLAUDE.md`, `README.md` and the header comments of `cliff.toml`, `release.sh` and the workflow: what a release's notes hold, and the `Host-move` footer.
- `openspec/specs/releases` and `openspec/specs/family-packages`, through this change's deltas.
- No crate's code, module, package or protocol changes. The cache's workflow does not change.
