# Design

## Context

See `proposal.md` for why. A release today:

- **The workflow `release`** asks `release.sh next` for the tag. Then it writes `release.sh notes <tag>`, makes the release commit and pushes the tag. It publishes the GitHub release with the notes, and runs `cache` at the tag. Its tools are git-cliff from the flake's nixpkgs, through `nix shell --inputs-from .`, and `gh`. It builds nothing.
- **`release.sh notes <tag>`** is `git-cliff --unreleased --tag <tag> --strip all`. The notes are `cliff.toml`'s template: the heading, then one group for each type that the template keeps, each commit one line of its scope, the first line of its message and its link.
- **`release-preview`**, a script of `devenv.nix`, is `git-cliff --unreleased --bump --strip all`. `root:releases` holds its notes to `release.sh notes`'s, but for the date.
- **The set's tools** are the attribute set `tools` of `packagesOf` in `flake.nix`. Each package of a tool gives its version as `version`. On 2026-12-03, `nix eval` of `packages.<system>` gives boom `0.30.0`, crew `0.68.1`, flume `0.38.3`, ghostty `1.4.0`, herdr `0.9.5`, millpond `0.1.0`, pendingyou `0.41.0`, plannotator `0.28.61`, plannotator-tui `0.9.9`, portless `0.17.0`, rex `0.1.0-preview.14`, sluice `0.115.3`, timber `0.9.0` and worktrunk `0.82.0`. Each is the same on `aarch64-darwin`, `aarch64-linux` and `x86_64-linux`.
- **No file names a least version.** A commit that moves a tool's tag names the new version in its subject, as `fix(nix): the set takes sluice v0.115.3`. A step that a host takes by hand is written, where it is written at all, in a `BREAKING CHANGE:` footer, which the notes do not print.

git-cliff 2.14.2, the version that `devenv.nix` pins, prints its context as JSON with `--context`, and renders notes from a context with `--from-context <path>`, `-` for standard input. Each release of the context has a field `extra`, which the template reads. Each commit of the context gives its conventional footers, each with its `token` and `value`. A commit parser can match a footer with `footer = "<regex>"`. A probe in a scratch repository on 2026-12-03 rendered the notes of this design from a context that jq changed, and kept a `chore` with a footer in the release.

No other tool of the family names the versions of other tools in its notes. Each tool's `cliff.toml` is the same as this one in its parsers. boomdrive is the family's distribution, so it alone owns the set's versions.

This design relies on these claims:

- `each-release-names-each-tools-least-version`, which this change carries out. Its new version, proposed with this change, names where the least versions are kept and how a host's step reaches the notes.
- `a-release-that-changes-a-kept-field-names-the-hosts-move-in-its-notes`: the footer `Host-move` is how a release's notes name that move.
- `boomdrives-version-is-git-cliffs-from-its-conventional-commits`: the notes stay git-cliff's under `cliff.toml`, and are not written by hand. The workflow `release` still builds and publishes no binary.
- `the-flakes-set-is-each-tool-at-a-release-tag` and `the-gate-proves-the-flakes-set-with-its-own-binaries`: each package reports its tag's version, so the package's `version` is the version that the notes name. The least versions judge a host's override of a tool, which the gate does not prove.
- `boomdrive-is-the-familys-distribution`: the set's versions are boomdrive's to name.
- `tools-at-their-pinned-versions`: jq, which a task runs, is the version that the tree pins.
- `a-release-tags-a-release-commit-off-main` and `main-names-version-0-0-0`: the runner's own version is the release's, so the runner is not a row of the table.

## Goals / Non-Goals

**Goals:**

- Each release's notes name each tool of the set, its version and its least version, from the tree that the release is cut from.
- Each step that a host takes by hand reaches the notes from the commit that asks for it, and no step is lost because of its commit's type.
- Each value that the notes print comes from a file that a test holds: the least versions to the set, and the set's versions to every system.

**Non-Goals:**

- **A host's override checked against the least version.** The modules let a host give its own package of a tool. A check of that package's version against the least version is a change of its own.
- **The plugins' versions.** A tool's plugins come from the tool's source at its tag, at the tool's version (`plugins-come-from-the-tools-flake`). The companions' herdr plugins are named by the commit that the lock locks, and are no tool of the set.
- **The notes of earlier releases.** A release that is published keeps its notes.
- **The site.** A change to what the site shows is content work (`a-change-to-what-the-site-shows-is-content-work`).

## Decisions

### Decision 1: The least versions are a file of the flake's, `nix/least-versions.nix`

`nix/least-versions.nix` is an attribute set: each tool's name, and the least version of that tool that the set runs with, as a string without a `v`. Its header says what a least version is, and that a change that moves a tool's tag sets that tool's least version in the same change. The change raises it where the set relies on what the new release adds, and keeps it otherwise.

Each least version starts as the tool's version in the set when the file is written. The set was checked against that version alone, so no older version is known to work.

Not taken:

- **The least versions in `flake.nix`, beside each input.** `flake.nix` is the flake's inputs and outputs, and the inputs are a literal set that the flake reads before it evaluates. A file of its own keeps one subject in one file, and a test reads it with no `flake.nix` evaluated.
- **The least versions found from the history of `flake.lock`.** The history says which versions the set held, not which ones it runs with.
- **A JSON or TOML file at the root.** The flake reads the file, and every file of the flake but `flake.nix` and `flake.lock` is under `nix/`.

### Decision 2: The flake gives the versions as `lib.versions.<system>`

`flake.nix` gives `lib.versions`, one attribute set for each system of `systems`. For each tool that `nix/least-versions.nix` names, it gives `{ version; least; }`: `version` is `packages.<system>.<tool>.version`, and `least` is the file's. A tool that the system's set does not hold gives `version = null`, so the test names it, and the evaluation does not stop.

`nix eval --json .#lib.versions.<system>` prints the JSON object that `release.sh notes` reads. Each value is the version that the set's package reports, so the notes name what a host runs, whatever names the tool's pin: a tag, an npm version, Rex's URL or the commit of numtide/llm-agents.nix.

`lib` is the flake's output for values that are not derivations. The cache's workflow lists `packages.<system>` alone, so it does not read `lib`.

Not taken:

- **The versions read from `flake.lock` by `release.sh`.** The lock gives a ref, not a version. It names Plannotator and plannotator-tui by a commit of numtide/llm-agents.nix, and Ghostty by nixpkgs's commit.
- **One `lib.versions` for every system.** The notes take one system's versions. A test holds each system's versions to be the same (Decision 5), and the output keeps each system's, so a difference names its system.

### Decision 3: A host's step by hand is the commit's footer `Host-move`

A commit whose change asks a host to do a step by hand names the step in a footer, `Host-move: <the step>`, one footer for each step. The step is an instruction to the person who runs the host, in Plain. A change that moves a tool's tag names in this footer each step that the tool's release asks of a host.

`cliff.toml` gains a commit parser, `{ footer = "(?i)^host-move", group = "<!-- 9 -->Host moves" }`, after the parsers of the types that the notes keep and before the `chore` parser that skips. So a commit of a kept type stays in its group, and a commit of a skipped type with the footer stays in the release, in a group that the template does not print. Such a commit bumps the patch version, since a host's step is a reason to release.

The template matches the footer's name whatever its case, as git matches a trailer's key.

Not taken:

- **The step in a `BREAKING CHANGE:` footer.** A breaking change is not always a step by hand, and a step is not always a breaking change. The footer `BREAKING CHANGE` also bumps the major version after `1.0.0`.
- **A file of steps in the tree, one entry for each release.** A file written by hand breaks `boomdrives-version-is-git-cliffs-from-its-conventional-commits`, and a step then lives apart from the commit that asks for it.
- **`root:commits` refusing a skipped type with the footer.** The parser keeps the step with no refusal, and the author writes no other type to keep it.

### Decision 4: `release.sh notes` renders git-cliff's context with the tools added

`release.sh notes <tag> <versions>`:

1. reads `<versions>` with jq. It refuses a missing file, one that is not a JSON object, one that names no tool, and one with a tool whose `version` or `least` is not a string. It exits 1, names the file, and prints no notes.
2. asks `git-cliff --unreleased --tag <tag> --context` for the context.
3. sets the release's `extra.tools` to an array of `{ name, version, least }`, one for each key of `<versions>`, sorted by name, with jq.
4. renders the notes with `git-cliff --from-context - --strip all`.

`cliff.toml`'s template prints git-cliff's groups as before, but not the group `Host moves`. After them it prints `### Moving a host`: a line `- <step> ([<short id>](<link>))` for each `Host-move` footer of each commit, in the commits' order, or one line that says a host takes no step by hand. Then it prints `### Tools`: a table of the columns Tool, Version and Least version, one row for each tool of `extra.tools`.

A tool whose `version` is `null` in `lib.versions` makes `release.sh notes` refuse the file, so no notes are published with a hole. The flake's test (Decision 5) keeps such a tool out of the tree.

`release.sh next` does not change. The parser of Decision 3 gives it the commit with a step.

Not taken:

- **The table appended to git-cliff's output by the shell.** The notes then are not git-cliff's under `cliff.toml`, and a reader of `cliff.toml` does not find the sections.
- **The versions given to the template through an environment variable and `get_env`.** Tera reads such a variable as a string alone, and the template cannot loop on a table.

### Decision 5: The flake's test holds the least versions and the systems

A new file of cases, `nix/tests/versions.nix`, imported by `nix/tests/default.nix`, holds two checks. Each check is a function of plain values, so a case runs it on the tree and on made-up values, as `nix/tests/boom.nix` does:

- **The least versions.** Given the set's tool names, each tool's version in the set and the least versions, it fails for a tool of the set with no least version, a least version of a name that the set does not hold, a least version that is not a version, and a least version newer than the set's by `builtins.compareVersions`. A version is digits and dots, with a suffix of `-` and letters, digits and dots, as `0.1.0-preview.14` is.
- **The systems.** Given `lib.versions` of each system, it fails for a tool whose version differs between two systems, naming the tool, both systems and both versions.

The tool names of the set are a list in the case, the fourteen tools that the requirement names. A tool that joins the set joins the list, the least versions and the package list of `nix/tests/typecheck.nix` in one change.

### Decision 6: The workflow and `release-preview` give the versions

The workflow's step **Release it** writes `nix eval --json .#lib.versions.x86_64-linux` to `$RUNNER_TEMP/versions.json`, the system that the job runs on, before its notes. The notes line becomes `nix shell --inputs-from . nixpkgs#git-cliff nixpkgs#jq -c sh release.sh notes "$TAG" "$RUNNER_TEMP/versions.json" >"$RUNNER_TEMP/notes.md"`. `nix eval` fetches the inputs' sources and builds nothing.

`devenv.nix` writes the shell's versions, `lib.versions` of the shell's system from the outputs it already evaluates for `set`, to a file in the store, and exports its path as `BOOMDRIVE_SET_VERSIONS`. `release-preview` runs `sh release.sh notes "$(git-cliff --unreleased --bumped-version)" "$BOOMDRIVE_SET_VERSIONS"` from the repository's root.

### Decision 7: jq from the flake's nixpkgs, pinned

`devenv.nix` takes jq from the flake's nixpkgs, as it takes git-cliff, asserts its version, `jqVersion`, and `check-toolchain.sh` asserts that `jq --version` gives it. The workflow takes the same build by `nixpkgs#jq`. So `root:releases`, `release-preview` and the release run one jq (`tools-at-their-pinned-versions`). The flake's nixpkgs gives jq `1.8.2` on 2026-12-03.

### Decision 8: The tests of the notes

`check-releases.sh` writes one versions file for its scratch repositories, flume before crew, so the table's order is the names' and not the file's, and gives it to each `release.sh notes` it runs. It adds:

- the scenarios of *The notes name each step a host takes by hand*, *A commit that names a host's step is released whatever its type*, *The notes name each tool of the set, its version and its least version* and *release.sh notes refuses a versions file it cannot read*, each in a scratch repository;
- *The preview of a release*, `release-preview` against `release.sh notes` with `$BOOMDRIVE_SET_VERSIONS`;
- the workflow's new lines: the versions' `nix eval --json` once, before the notes line, and the notes line with jq and the versions file.

`moon.yml`'s `root:releases` gains no input: `cliff.toml`, `release.sh`, `check-releases.sh`, the workflow and `devenv.nix` are inputs already. `nix:test` reads `nix/**/*` and `flake.nix` already.

### Decision 9: The words

The headers of `cliff.toml`, `release.sh` and the workflow say what the notes hold and where each part comes from. `CLAUDE.md`'s paragraph on versions says that a release's notes name a host's steps from the footer `Host-move`, and each tool's version and least version from `lib.versions`. The README's section on releases says the same, and how to write the footer. The header of `nix/least-versions.nix` says when a change sets a least version.

## Risks / Trade-offs

- [A step written in a commit's body and not in a footer never reaches the notes] → The claim's new version names the footer, and `CLAUDE.md` says to write it. No check reads a commit's body for a step.
- [`nix eval` in the workflow fetches every input's source] → The fetch is a download, which the workflow's `nix shell --inputs-from .` does for nixpkgs already. The evaluation does no import from a derivation, since `nix:typecheck` evaluates the same packages against no store.
- [A least version that no one raises] → The test holds only that a least version is no newer than the set's. A change that relies on a new release of a tool raises its least version by the claim's rule, and a reviewer reads `nix/least-versions.nix` in the change's diff.
- [Each system's versions are the same today, and a later nixpkgs gives Ghostty two versions] → The test fails, naming Ghostty and both systems. The change that moves nixpkgs then pins one version, or the notes name each system's.

## Claims proposed

- `each-release-names-each-tools-least-version@f082b967efe4`, a new version of the claim, which names each tool's version, its least version from `nix/least-versions.nix`, and each step that a host takes by hand from the footer `Host-move`.
