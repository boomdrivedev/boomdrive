# Design

## Context

See proposal.md for why. The tree as this change finds it, at `main`
`826172ee`:

- `.config/timber.toml` declares the component `flake` with
  `outputs = []`, and the installation `flake.github`, whose target
  `github_release` names `assets = ["install.sh"]`. timber's GitHub
  release target uploads only the component's outputs, each a `file`
  artifact of the version under its output's name, and refuses a version
  that carries no artifact of a named output
  (`a-github-release-target-runs-gh-with-a-token-read-at-use@d6398d4cd95e`).
  So no release of the set can carry `install.sh` or `versions.json` yet.
- timber's publish asks moon to make each output: the policy names a moon
  task for each output under `[build.outputs.<output>]`, timber runs those
  tasks once in a checkout of the landed revision, and packs the one file
  that each task declares, by the projection that the policy names for the
  output (`the-policy-seam-answers-the-repositorys-declarations@d6dd356a8a64`).
  The `file` projection packs the file's own bytes, and refuses an output
  whose task leaves no file or more than one. boomdrive-cloud's policy
  declares its archive so: `outputs = ["control-plane"]`,
  `projections = { control-plane = "file" }` and
  `[build.outputs.control-plane] task = "control-plane:build"`.
- The flake gives `lib.versions.<system>` for its three systems, from
  `nix/versions.nix`: for each tool that `nix/least-versions.nix` names,
  its `version` and its `least`. At `826172ee` the three systems give the
  same ten tools the same versions. `nix:test` holds each least version
  to be no newer than the set's version (`nix/tests/versions.nix`).
- The workflow `publish` installs Nix and runs the flake's own timber. It
  installs no moon, so a publish that asks moon for an output cannot run.
- `cliff.toml` already ends the notes with `### Tools` and the line that
  names `versions.json` beside `install.sh`, and `root:releases` holds it.
  The notes do not change.

The claims this design rests on:
`each-release-names-each-tools-least-version@6bf7d878f195`, the brief's;
`the-flakes-github-release-follows-its-stable@aa79911b223d`;
`a-github-release-target-runs-gh-with-a-token-read-at-use@d6398d4cd95e`,
timber's;
`the-policy-seam-answers-the-repositorys-declarations@d6dd356a8a64`;
`no-file-of-a-tree-carries-a-version@05cb6ae7f0ac`;
`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree@07614aabced1`;
`the-one-install-is-a-script-that-adds-the-set-from-the-flake@dcf1dc4b6cf6`;
`mains-ci-job-runs-timber-follow-after-its-publish@5271b38ab406`;
`tools-at-their-pinned-versions@274efe1244ff`;
`a-tasks-key-names-only-files-the-commit-holds@3c7bea18acdf`; and
`one-task-per-check@1c550fb50c1d`. The decisions below are proposed to
Boom as one claim,
`each-release-carries-install-sh-and-versions-json-as-the-flakes-outputs`.
It changes the proposed decision
`the-flake-is-one-component-that-mains-publish-job-versions`, whose
component has no outputs.

## Goals / Non-Goals

**Goals:**

- Each version that timber's publish names packs `install.sh` and
  `versions.json`, so the GitHub release that follows `stable` attaches
  both.
- `versions.json` is made from `lib.versions`, never by hand, and only
  where every system gives each tool the same versions.

**Non-Goals:**

- The job that applies the installation `flake.github`. timber's setup
  writes it for GitHub Actions, and `stable` moves only by a promotion
  that `main` signs.
- A reader of `versions.json`. The install, Flume and the cloud read
  nothing of it in this change.
- The notes. They name `versions.json` already.

## Decisions

### 1. Two outputs, each a file that one moon task makes

The component `flake` declares the outputs `install.sh` and
`versions.json`, and packs each with the `file` projection:

```toml
[[component]]
name = "flake"
outputs = ["install.sh", "versions.json"]
paths = [ ... ]   # as they stand
prefix = "v"
projections = { "install.sh" = "file", "versions.json" = "file" }

[build.outputs."install.sh"]
task = "root:release-install"

[build.outputs."versions.json"]
task = "nix:release-versions"
```

An output's name is the asset's name on GitHub, so the names are the
file names that a reader asks for:
`releases/latest/download/versions.json` beside
`releases/latest/download/install.sh`. The installation's
`assets` becomes `["install.sh", "versions.json"]`.

- Not taken: one task that writes both files. The `file` projection
  refuses an output whose task declares two files.
- Not taken: a projection of timber's that reads the flake itself. timber
  runs no output's command itself, and the build is the repository's.

### 2. `install.sh` is a copy that `root:release-install` makes

`root:release-install` runs `mkdir -p dist && cp install.sh
dist/install.sh` from the workspace root. Its one input is `/install.sh`,
and its one output `/dist/install.sh`. So the bytes that a release
attaches are the bytes that `root:install` tested, and they name no
version (`the-one-install-is-a-script-that-adds-the-set-from-the-flake@dcf1dc4b6cf6`).

- Not taken: `install.sh` itself as the task's output. moon archives a
  task's outputs and writes them back when it replays the task, so a
  replay would write over a tracked file of the tree.

### 3. `versions.json` is the flake's `lib.versionsJson`

A new `nix/versions-json.nix` takes `{ lib, versions }`, where `versions`
is `lib.versions`, every system's. It answers `{ findings, text }`:

- `findings`, one line for each tool that has a null `version` or a null
  `least` on a system, naming the tool and the system, and one line for
  each tool to which two systems give different versions or least
  versions, naming the tool and what each system gives it;
- `text`, `builtins.toJSON` of one object: each tool, to
  `{ least, version }` as every system gives them.

`flake.nix` gives `lib.versionsJson`: the `text` where `findings` is
empty, else a `throw` of the findings, one to a line. `builtins.toJSON`
sorts the keys and writes one line, so one revision gives one set of
bytes:

```json
{"boom":{"least":"0.38.0","version":"0.39.0"},"flume":{"least":"0.48.0","version":"0.52.0"},...}
```

The object holds no version of the set and no runner, since the release's
own version is the runner's (`no-file-of-a-tree-carries-a-version@05cb6ae7f0ac`;
`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree@07614aabced1`).
The plugins and the companions' herdr plugins are no tools of
`lib.versions`, so they are not in it.

`nix:release-versions` runs `mkdir -p dist && nix eval --raw
.#lib.versionsJson > dist/versions.json` from the workspace root, with
`XDG_CACHE_HOME` a scratch folder that it removes after, so nix keeps its
caches there and never in the home, which sluice's sandbox does not let a
task write, as `nix/check.sh` keeps its own. Its inputs are
`/flake.nix`, `/flake.lock` and `/nix/**/*`, and its one output
`/dist/versions.json`, workspace-relative.

- Not taken: `nix eval --json .#lib.versions` shaped by jq in the task.
  The file's shape and its check would live in a shell line that no case
  of `nix:test` reads.
- Not taken: a package `versions-json` of each system. The workflow
  `cache` builds every package of every system, and a release holds one
  file, not one for each system.
- Not taken: one system's versions alone. A system that gave another
  version would go unchecked, and the claim says the set gives each tool
  the same version on every system.

### 4. The output tasks write under an ignored `dist/`

`.gitignore` gains `/dist`, and `root:format`'s inputs gain
`!/dist/**/*`, as for each entry of `.gitignore`, since moon 2.6.1 walks
the file system for the root project's globs. So no commit holds a file
that an output task made, and no check's key names one
(`a-tasks-key-names-only-files-the-commit-holds@3c7bea18acdf`).

### 5. The output tasks are builds, in no layer

Neither output task carries a layer's tag. Each makes an output and
checks nothing, so it is no check of a layer
(`one-task-per-check@1c550fb50c1d`), and no gate runs a nix evaluation
that reaches the network. Each runs from the workspace root and declares
moon's `system` toolchain alone, so moon sets up no Rust for it where the
root's `Cargo.toml` would ask for one. The apply stage reads the
toolchain from `moon task <target> --json`. moon caches each by its
inputs, so a second publish of one revision replays it.

### 6. The publish job installs moon at the tree's pin

Before the step that runs `timber publish`, the job `publish` runs moon's
own action, `moonrepo/setup-toolchain`, pinned by its commit as the job's
other actions are. The action installs proto and puts proto's shims on
`PATH`, and installs no tool of `.prototools` by itself. A step then runs
`proto install moon`, which installs the moon that `.prototools` pins and
no other tool. The workflow names no version of moon, so `.prototools`
stays the one pin of moon. timber's publish runs the output
tasks with that moon, and `nix:release-versions` with the job's Nix
(`tools-at-their-pinned-versions@274efe1244ff`). So the job's task hash
is the one that the same moon gives on a host.

- Not taken: nixpkgs' moon. Its version is not the tree's pin.
- Not taken: the devenv shell in the job. It installs every tool of the
  repository, Rust among them, to run two tasks.

The job keeps its permissions, its concurrency and its steps. Its
comment says that timber's publish makes the two outputs through moon.

### 7. The checks

- `nix/tests/publish.nix` holds the component's outputs, projections and
  tasks, the two output tasks as `moon.yml` and `nix/moon.yml` lay them
  out, `.gitignore`'s `/dist` and `root:format`'s negation, and the
  workflow's moon step before the publish step, with a case for each
  scenario of the releases delta.
- `nix/tests/channels.nix` holds the assets `install.sh` and
  `versions.json`.
- `nix/tests/versions.nix` reads `lib.versionsJson` of the tree as JSON
  against each system's `lib.versions`, and runs
  `nix/versions-json.nix` on planted versions for each scenario of the
  family-packages delta.
- `nix:test` takes `/moon.yml` and `/.gitignore` among its inputs.

### 8. The words

The README's paragraph on a release's notes says what `versions.json`
holds, how the flake makes it, and that each release attaches it beside
`install.sh`. `CLAUDE.md` says that the component `flake` has the two
outputs. The comments of `.config/timber.toml`, `publish.yml`,
`flake.nix`, `nix/versions.nix`, `moon.yml` and `nix/moon.yml` say their
point and name the claims above.

## Risks / Trade-offs

- [An output task fails in the publish job] → timber's publish names the
  output it could not make and claims no version, so no tag is made; the
  landing's changes go out with the next landing that publishes. No gate
  runs the two tasks, so the change's own tasks run each once and read
  the file it leaves.
- [A change of a pin gives one system another version of ghostty or rex]
  → `lib.versionsJson` fails to evaluate, naming the tool. `nix:test`
  reads `lib.versionsJson`, so the change that moves the pin fails its
  own `nix:test`.
- [`stable` holds a version published before this change] → that version
  carries no artifact of either output, so the GitHub release target
  refuses it, naming the output. The release follows `stable` once
  `stable` holds a version published after this change.
- [moon detects a Rust project at the root in the job] → each output task
  declares the `system` toolchain alone, and the apply stage reads the
  toolchain from `moon task --json`.

## Migration Plan

No host takes a step by hand, and no field of a kept file changes, so
the change's commits carry no `Host-move` footer. The first landing after
the change publishes a version that carries both outputs. To roll back,
revert the change; versions published by then keep their artifacts.
