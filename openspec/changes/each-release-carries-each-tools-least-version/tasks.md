# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its specs. Each command runs from the place's root as the
task writes it. Each comment says its point or names the claims it rests
on, by the names design.md gives
(`a-code-comment-says-its-point-or-names-a-claim`). No commit of the
change carries a `Host-move` footer: no host takes a step by hand.

## 1. The flake gives the text of versions.json

- [x] 1.1 A new `nix/versions-json.nix` takes `{ lib, versions }` and
  answers `{ findings, text }` as design decision 3 says: a finding for
  each tool with a null `version` or `least` on a system, naming the tool
  and the system, and for each tool to which two systems give different
  versions or least versions, naming the tool and each system's; and the
  text, `builtins.toJSON` of each tool to `{ least, version }`. Its
  opening comment says its point and names
  `each-release-names-each-tools-least-version`. `flake.nix` gives
  `lib.versionsJson`: the text where the findings are empty, else a
  `throw` of the findings, one to a line, with a comment naming the
  claim. The comments of `nix/versions.nix` and of `lib.versions` in
  `flake.nix` say that `lib.versionsJson` makes each release's
  `versions.json` from them. `nix/tests/versions.nix` holds each
  scenario of the family-packages requirements `The flake gives the text
  of versions.json` and `The versions of every system agree`: it reads
  `outputs.lib.versionsJson` with `builtins.fromJSON` against
  `outputs.lib.versions.<system>` of each system, and runs
  `nix/versions-json.nix` on planted versions that give ghostty `1.4.0`
  and `1.3.1` on two systems, that give rex a null version on
  `aarch64-linux`, and that agree. True when
  `sluice exec main -- moon run nix:test` passes.

## 2. The output tasks

- [x] 2.1 `.gitignore` gains `/dist`, with a comment that says the output
  tasks write there, and `root:format`'s inputs in `moon.yml` gain
  `!/dist/**/*` (design decision 4). True when
  `sluice exec main -- moon run root:format` passes.
- [x] 2.2 `moon.yml` gives the task `release-install` of design decision
  2: `mkdir -p dist && cp install.sh dist/install.sh`, its one input
  `/install.sh`, its one output `/dist/install.sh`, no layer's tag,
  `runFromWorkspaceRoot: true` and moon's `system` toolchain alone
  (design decision 5), with a comment that says it makes the release's
  `install.sh` for timber's publish and names
  `each-release-carries-install-sh-and-versions-json-as-the-flakes-outputs`.
  True when `sluice exec main -- moon run root:release-install` passes,
  `cmp install.sh dist/install.sh` reports no difference, and
  `git status --short` lists nothing under `dist/`.
- [x] 2.3 `nix/moon.yml` gives the task `release-versions` of design
  decision 3: `mkdir -p dist && nix eval --raw .#lib.versionsJson >
  dist/versions.json`, with `XDG_CACHE_HOME` a scratch folder that it
  removes after, its inputs `/flake.nix`, `/flake.lock` and
  `/nix/**/*`, its one output `/dist/versions.json`, no layer's tag,
  `runFromWorkspaceRoot: true` and moon's `system` toolchain alone, with
  a comment that says it makes the release's `versions.json` for
  timber's publish and names the same claim. True when
  `sluice exec main -- moon run nix:release-versions` passes and
  `jq -e 'keys == ["boom","flume","ghostty","headwater","herdr","millpond","rex","sluice","timber","worktrunk"]' dist/versions.json`
  prints `true`.

## 3. The policy declares the outputs and the release attaches them

- [x] 3.1 `.config/timber.toml` gives the component `flake` the outputs
  `install.sh` and `versions.json`, the `projections` of design decision
  1, and the tables `[build.outputs."install.sh"]` and
  `[build.outputs."versions.json"]` with their tasks, and gives the
  installation `flake.github`'s target `github_release` the assets
  `["install.sh", "versions.json"]`. The comments of the component, the
  tables and the installation say their point, naming
  `each-release-names-each-tools-least-version` and
  `the-flakes-github-release-follows-its-stable`, and drop the words that
  the component packs no output. `nix/tests/publish.nix`'s `findings`
  holds the releases requirements `The flake is one component of
  timber's policy` and `Each output of the flake is a file that its moon
  task makes`, with a case for each of their scenarios. It also reads
  `moon.yml`, `nix/moon.yml` and `.gitignore` line by line, as it reads
  the workflow, and holds the requirements `The release's install.sh is
  the tree's`, `The release's versions.json is the flake's` and `git
  ignores what the output tasks write`. `nix/tests/channels.nix` holds
  the assets of the flake-channels requirement `The flake's GitHub
  release follows the flake's stable`, with a case for its scenario `A
  GitHub release with no versions.json`. `nix:test` in `nix/moon.yml`
  takes `/moon.yml` and `/.gitignore` among its inputs. True when
  `sluice exec main -- moon run nix:test` passes.

## 4. The publish job runs moon at the tree's pin

- [x] 4.1 The job `publish` of `.github/workflows/publish.yml`, before
  the step that runs `timber publish`, runs `moonrepo/setup-toolchain`
  pinned by its commit with its version in a comment, as the job's other
  actions are, installing no tool of `.prototools` by itself, and then a
  step that runs `proto install moon` (design decision 6). The workflow's
  header comment says that timber's publish makes the two outputs
  through the moon that `.prototools` pins, in place of the words that
  the workflow builds nothing of the tree. `nix/tests/publish.nix` holds
  the releases requirement `The publish job runs moon at the tree's pin`,
  with a case for each of its scenarios. True when
  `sluice exec main -- moon run nix:lint` and
  `sluice exec main -- moon run nix:test` pass.

## 5. The words

- [ ] 5.1 The README's paragraph on a release's notes says that each
  release attaches `versions.json` beside `install.sh`, that it lists
  each tool of the set with its `version` and its `least`, with the
  example of design decision 3, and that the flake's `lib.versionsJson`
  makes it from `lib.versions` only where every system agrees.
  `CLAUDE.md`'s paragraph on timber's policy says that the component
  `flake` has the two outputs `install.sh` and `versions.json`, each a
  file that its moon task makes. True when
  `sluice exec main -- moon run root:format` passes.
