# Proposal

## Why

The person accepted `each-release-names-each-tools-least-version@6bf7d878f195`:
each release of the set has a file `versions.json` beside `install.sh`,
which lists each tool of the set, its version in the set and its least
version, and which the set's build makes from `lib.versions` and
`nix/least-versions.nix`. The notes already end with the line that names
`versions.json`, but no release carries the file. The flake's component
in `.config/timber.toml` declares no outputs, so timber's publish packs
nothing, and the GitHub release target, whose `assets` must name the
component's outputs, cannot attach `install.sh` either. The change that
moved the set to timber's publish left the outputs, their builds and the
file to this change.

## What Changes

- **The flake gives the text of `versions.json`.** A new `lib.versionsJson`
  gives one JSON object: each tool of `lib.versions`, its `version` and its
  `least`. Its evaluation fails, naming the tool, where a tool has no
  version or no least version, or where two systems give it different
  versions, so the file is the same for every system the set was checked
  on.
- **The flake's component has two outputs.** `.config/timber.toml` gives
  the component `flake` the outputs `install.sh` and `versions.json`, each
  packed by timber's `file` projection, and names the moon task that makes
  each: `root:release-install`, which copies the tree's `install.sh`, and
  `nix:release-versions`, which writes `lib.versionsJson`. Both write under
  `dist/`, which git ignores.
- **The GitHub release attaches both.** The installation `flake.github`
  names the assets `install.sh` and `versions.json`.
- **The publish job runs moon at the tree's pin.** timber's publish runs
  each output's task through moon, so the job `publish` installs proto and
  then moon at the version `.prototools` pins, before timber runs.
- `nix/tests/publish.nix`, `nix/tests/channels.nix` and
  `nix/tests/versions.nix` hold the policy, the workflow and the file. The
  README, `CLAUDE.md` and the comments of `.config/timber.toml`,
  `publish.yml`, `flake.nix` and `nix/versions.nix` say what each release
  carries.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `releases`: the component `flake` declares the outputs `install.sh` and
  `versions.json`, each a `file` with its moon task; each release carries
  both; the job `publish` runs moon at the tree's pin.
- `flake-channels`: the flake's GitHub release attaches `install.sh` and
  `versions.json`.
- `family-packages`: the flake gives `lib.versionsJson`, the text of each
  release's `versions.json`.

## Impact

- Files: `.config/timber.toml`, `.github/workflows/publish.yml`,
  `flake.nix`, a new `nix/versions-json.nix`, `nix/versions.nix`,
  `nix/moon.yml`, `moon.yml`, `.gitignore`, `nix/tests/publish.nix`,
  `nix/tests/channels.nix`, `nix/tests/versions.nix`, `README.md` and
  `CLAUDE.md`.
- Systems: each run of the workflow `publish` on GitHub installs proto
  and moon, and timber's publish runs the two output tasks there and packs
  their files into timber's store for the drive. The GitHub release that
  follows `stable` attaches `versions.json` beside `install.sh` once
  `stable` holds a version published after this change.
- No host takes a step by hand: no field of a kept file changes.
