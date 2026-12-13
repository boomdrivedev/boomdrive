# Design

## Context

See proposal.md for why. The tree as this change finds it, on the bolt
`the-set-is-released-by-timbers-publish`:

- `boomdrive-is-versioned-by-timbers-publish` took every version out of
  the tree and removed the workflow `release`. `cliff.toml` is the notes'
  template, names no output and holds no `[bump]`. Its `exclude_paths`
  leaves out `site/**`, `site-address/**` and
  `.github/workflows/pages.yml`. Nothing runs timber's publish, so no
  landing makes a version.
- `the-persons-machines-take-beta-and-other-peoples-take-stable` wrote
  `.config/timber.toml` with the installation `flake.github` alone. It
  left the component `flake`, its outputs and timber's publish to the
  bolt's later changes. timber reads an installation
  `[installations.<component>.<name>]` only where the file declares that
  component, so it cannot read the file today.
- `root:commits` (`check-commits.sh`, convco under `.versionrc`) checks
  the commits since the newest release tag `v<x.y.z>` by version. It is
  tagged `check-fast` alone, so no gate runs it.
- The workflow `cache` runs at a push of a tag `v*` and by hand. A push
  that a workflow makes with its own `GITHUB_TOKEN` starts no workflow run,
  so a tag that timber's publish pushes from a job would not start it.
- Every tag from `v0.7.4` to `v0.55.9`, the newest, names a release commit
  off `main`'s history. `main` reaches `v0.7.3` at most. timber's publish
  reads only the tags that the landed revision reaches, and takes the
  highest release tag among them as the last (timber `History::tags` and
  `version::derive`, read at timber `main` `75d7c033`).
- Until `6aa269f8`, `cliff.toml`'s `[bump]` gave
  `features_always_bump_minor = true`, `breaking_always_bump_major = false`
  and `initial_tag = "v0.1.0"`, and every version from `v0.1.0` to
  `v0.55.9` was bumped so.
- crew, in its bolt `crew-is-released-by-timbers-publish`, made the same
  move: one component with no outputs, its bump in timber's `[version]`,
  the signer `main` and its acceptance, and a workflow whose job `publish`
  runs `timber publish` and then `timber follow` (crew's
  `.config/timber.toml` and `.github/workflows/release.yml` at
  `a16ae388`). This design takes crew's shape, so the family's
  repositories publish one way.

The claims this design rests on:
`boomdrives-version-is-git-cliffs-from-its-conventional-commits@9ca7954f63fd`,
the brief's;
`a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it@d130dd4a3ec3`;
`a-versions-tag-names-the-commit-that-main-landed@ade12a012b73`;
`no-file-of-a-tree-carries-a-version@05cb6ae7f0ac`;
`a-versions-notes-are-rendered-by-the-version-rules-tool@69f971311f1b`;
`a-release-commit-is-an-option-that-writes-only-git-cliffs-outputs@f9ee780abce3`;
`mains-ci-job-runs-timber-follow-after-its-publish@5271b38ab406`;
`timber-signs-in-a-ci-job-by-its-workflow-identity@e93c0bf8dc9e`;
`a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity@d49745a67d91`;
`the-set-reaches-a-host-from-the-familys-cache@d46c67443ada`;
`the-flakes-github-release-follows-its-stable@aa79911b223d`;
`the-persons-machines-take-beta-and-other-peoples-take-stable`; and
`one-task-per-check`. The decisions below are proposed to Boom as one
claim, `the-flake-is-one-component-that-mains-publish-job-versions`.

## Goals / Non-Goals

**Goals:**

- Each landing of `main` that changes the flake is a version that timber's
  publish names with git-cliff and tags on the landed commit.
- A landing that changes only the site makes no version.
- Every branch's gate holds the commits since the newest release tag to the
  convention.
- Each release reaches the family's cache.

**Non-Goals:**

- The flake's outputs, `install.sh` and `versions.json`, and their builds
  and verdicts: a later change of the bolt
  (`each-release-names-each-tools-least-version`).
- A person's passkey that may move the flake's stable.
- A release commit or a changelog file: `cliff.toml` names no output.

## Decisions

### 1. The flake is one component, over every path but the site's

`.config/timber.toml` declares:

```toml
[[component]]
name = "flake"
outputs = []
paths = [
  ".claude/**", ".config/**",
  ".github/workflows/cache.yml", ".github/workflows/publish.yml",
  ".gitignore", ".moon/**", ".prototools", ".versionrc",
  "AGENTS.md", "CLAUDE.md", "CONTRIBUTING.md", "Cargo.lock", "Cargo.toml",
  "LICENSE-APACHE", "LICENSE-MIT", "README.md",
  "check-*.sh", "cliff.toml", "crates/**", "deny.toml", "design/**",
  "devenv.lock", "devenv.nix", "devenv.yaml", "flake.lock", "flake.nix",
  "install-cases/**", "install.sh", "models/**", "moon.yml", "nix/**",
  "openspec/**", "rust-toolchain.toml", "treefmt.nix",
]
prefix = "v"
```

Its name is the one that the installation `flake.github` and
`the-flakes-github-release-follows-its-stable` give. Its prefix carries on
the tags from `v0.1.0`. It declares no outputs: the later change declares
`install.sh` and `versions.json`.

The claim says that a commit that changes only the site touches no path of
the component. So the paths are every top-level entry that the tree tracks
but `site/`, `site-address/` and `.github/workflows/pages.yml`: the same
three that `cliff.toml`'s `exclude_paths` and the releases requirement
`A commit that changes only the site is in no notes` leave out. Then
git-cliff's own runs, `release-preview` and `root:releases`, read the same
commits as timber's publish.

timber's paths are glob patterns that timber matches with the `glob`
crate's defaults, where `*` matches `/` too, and git-cliff's own path
filter does the same. So no pattern opens with a wildcard: `*.md` would
hold `site/index.md`. Each opens with a top-level name, and a folder is
written `<name>/**`, never with a trailing `/`.

`check-component.sh [<root>]` holds the list to the tree. It reads the
`paths` of the `[[component]]` named `flake` in `<root>/.config/timber.toml`
and the `exclude_paths` of `[git]` in `<root>/cliff.toml`, with awk as
`check-versions.sh` reads TOML. For each file that
`git -C <root> ls-files` lists, it tests each pattern with the shell's
`case`, whose `*` also matches `/`. It prints one line for each file that
no pattern of either holds, and for each file that a pattern of both
holds, and exits 1 where it printed any. Otherwise it prints one line that
says the component and the notes leave out the same paths, and exits 0.
`root:component` runs it, tagged `check-fast`, with
`cache: false`, since it reads the tracked tree, as `root:commits` reads
the history.

- Not taken: `paths = ["**"]`. A landing that changes only the site would
  make a version, which the claim forbids.
- Not taken: crew's "what a host takes", the flake, the crates and the
  install. A landing of the README, a spec or a check would make no
  version, and its `docs` commits would leave the notes, which the
  releases requirement `The notes are git-cliff's, for the same commits`
  keeps.
- Not taken: character classes that leave out names opening with `s` or
  `.`. Nobody could read the list.
- Not taken: `root:component` in `check-static`. The claim asks the gate
  for the convention alone; a tracked file that the component misses only
  makes the landings that change it alone no version.

### 2. timber's policy keeps the flake's bump

```toml
[version]
features_always_bump_minor = true
breaking_always_bump_major = false
```

These are the bump that `cliff.toml`'s `[bump]` gave every version of the
set. timber's publish bumps with git-cliff's own `bump_version`, under the
rule's settings, so the version is the one git-cliff makes, and `cliff.toml`
keeps the notes' template and holds no `[bump]`. `initial` stays timber's
given, `0.1.0`, which `initial_tag` gave. `prefix` and `prerelease` stay
the givens, `v` and `pre`.

- Not taken: timber's givens alone. Its `breaking_always_bump_major` is
  true, so the next breaking change would make `v1.0.0`, which no version
  of the set has been, and a jump to 1.0.0 is the person's to choose.
- Not taken: the same `[bump]` in `cliff.toml` too. Two files would hold
  one setting, and `root:versions` refuses a `[bump]` there.

### 3. A version counts on main's provenance

```toml
[signers.main]
workflow = "https://github.com/boomdrivedev/boomdrive/.github/workflows/publish.yml@refs/heads/main"
kinds = ["provenance", "promotion"]

[acceptance]
require = [{ kind = "provenance", signers = ["main"] }]
```

The job `publish` signs each version's provenance and each move of the
policy's with its workflow identity
(`timber-signs-in-a-ci-job-by-its-workflow-identity`). `main` is named by
`workflow`, so the flake-channels requirement `No host key moves the
flake's stable` holds. stable stays bound to beta and moves only by a
promotion that a person signs.

### 4. The workflow `publish`

A new `.github/workflows/publish.yml`, on `push` to `main` alone, with
`permissions: contents: read` at its top and two jobs. Its actions are
pinned by commit, as `cache.yml`'s are.

The job `publish`, on `ubuntu-24.04`:

- `permissions: contents: write, id-token: write`, the only job granted
  the identity token
  (`mains-ci-job-runs-timber-follow-after-its-publish`);
- `concurrency: { group: timber-publish, cancel-in-progress: false }`, so
  each version is derived from the one before it;
- `outputs: tag: ${{ steps.publish.outputs.tag }}`;
- `actions/checkout` with `fetch-depth: 0` and `fetch-tags: true`, its
  credentials kept, since timber pushes the version's tag through them;
- `cachix/install-nix-action` with `extra_nix_config` naming the family's
  cache and its key, as the flake's `nixConfig` names them;
- a step `landed` that reads the head's `Sluice-Tested` trailer with
  `git log -1 --format='%(trailers:key=Sluice-Tested,valueonly)'`, and
  says that nothing is published where it is empty;
- a step `publish`, where `landed` found the trailer, that writes timber's
  configuration as crew's job does (`[store] registry`, `[landing] branch =
  { remote = "origin" }`, `[signing] signer = "main"` and `workflow =
  "github-actions"`), runs `timber publish "$GITHUB_SHA" --json` through
  `nix run .#timber --`, the timber the flake's lock pins, and reads the
  version with crew's `jq` line. Where the publish named none, it says so
  and ends. Otherwise it runs `timber follow "$version"`, then gives `tag`:

  ```sh
  case $version in
  *-*) echo "v$version is a prerelease, which the cache waits for the release of" ;;
  *) echo "tag=v$version" >>"$GITHUB_OUTPUT" ;;
  esac
  ```

  Its environment is `TIMBER_DRIVE` and `TIMBER_REGISTRY` from the
  repository's variables
  (`a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity`) and
  `GH_TOKEN` from `github.token`.

The job `cache`: `needs: publish`, `if: needs.publish.outputs.tag != ''`,
`permissions: contents: read`, `uses: ./.github/workflows/cache.yml`, and
`with: tag: ${{ needs.publish.outputs.tag }}`.

No line runs `git commit`, `git tag`, `git push` or `gh release`, so
`root:versions` passes it. The workflow builds and tests nothing of the
tree: sluice's gate ran its checks before the landing.

The nix project owns it, beside `cache.yml`: `nix:lint`'s actionlint reads
both, and a new case file, `nix/tests/publish.nix`, holds it line by line,
as `nix/tests/workflow.nix` holds `cache.yml`.

- Not taken: crew's job `conventional` too. The claim puts the convention
  in the gate (decision 6), before the landing.
- Not taken: the publish in sluice's landing on the host. timber signs with
  a workflow's identity, which only a CI job holds.

### 5. The cache takes each release from the workflow `publish`

`cache.yml`'s triggers become `workflow_call`, with one required string
input `tag`, and `workflow_dispatch`, and no `push`. Each job's checkout
takes `ref: ${{ inputs.tag || github.ref }}`, and the concurrency group
becomes `cache-${{ inputs.tag || github.ref }}`. A called job runs under
the caller's ref, `main`, which the environment `cachix` admits, and reads
that environment's secret as it does now. Its opening comment says that
the workflow `publish` calls it with each release's tag, since a tag that a
job's own token pushes starts no workflow. `nix/tests/workflow.nix` holds
the new triggers, the input and each checkout's `ref`.

- Not taken: `workflow_run` on `publish`. It runs for every landing, a
  prerelease's among them, and must find the tag again.
- Not taken: a token of a person's or an app's for the tag's push, which
  would start `push`. The job would hold a credential that no claim gives
  it.

### 6. Every branch's gate holds the commits to the convention

`root:commits` takes the tags `check-fast` and `check-static`, so sluice
runs it for every candidate of `main` and of each bolt. It keeps
`cache: false` and no `inputs`, so moon reads it as affected by every file
of the root project, the whole tree, and runs it for every candidate.
`check-commits.sh` does not change. It reads the newest release tag by
version, wherever its commit is, so before the bridge (Migration Plan) its
range is the commits `main` took since `v0.55.9`'s parent, and after it,
since the tag itself. Prerelease tags, `v<x.y.z>-pre.<n>`, are not release
tags, as timber's `last` passes over them. The merge-gate requirement and
`the_static_checks_are_each_projects_format_lint_and_type_check` in
`crates/boomdrive/tests/rules.rs` name `root:commits`.

convco reads only the commit messages, so the task runs in well under a
second. It is a lint, no test and no build, so the user's ruling of
2026-12-03, which keeps tests and builds out of every gate, leaves it to
the gate.

### 7. The words

`check-versions.sh` keeps its checks. Its opening comment and its last line
say that no workflow line makes a commit, a tag or a release, and that
timber's publish, which the workflow `publish` runs, tags each version.
`cliff.toml`'s comment names the component's paths, `root:component` and
the bump in timber's `[version]`. `check-commits.sh`'s and `moon.yml`'s
comments say that every branch's gate runs `root:commits`.
`.config/timber.toml`'s comments say what each table is for and name the
claims. `README.md`'s paragraph on releases, and `CLAUDE.md`'s paragraphs
on versions and on `cache.yml`, its list of the projects and its table of
the layers say what decisions 1 to 6 say.

## Risks / Trade-offs

- [The first publish reads no tag above `v0.7.3`] → It would name a version
  that an older tag off `main` holds, and timber refuses a name that
  another revision holds, so it publishes nothing. The bridge (Migration
  Plan) makes `main` reach the newest tag first.
- [The bolt's own landing runs `publish` before the bridge] → That run is
  refused, as above, and changes nothing. The bridge's landing publishes.
- [`main` takes landings with the old workflow `release` until the bolt
  lands] → Each makes a tag off `main`, so the bridge waits for the bolt's
  landing and takes the newest tag then.
- [A host whose clone holds no `v*` tag runs the gate] → `check-commits.sh`
  would check every commit, and old ones fail it. The runner's clones fetch
  every tag, and the gate runs on the host that holds them.
- [The job `publish` keeps its checkout's credentials] → Only timber's
  steps run after the checkout, and no step runs code of the tree.
- [The installation `flake.github` names `install.sh`, which no version
  holds yet] → No apply runs until stable moves, and nothing moves stable
  until the policy names a person's passkey. The later change declares the
  output.
- [A new top-level file that the component misses] → Landings that change
  it alone make no version, until `root:component`, which an agent runs
  with the fast layer, names it.

## Migration Plan

Before the first publish, these must stand. The planner orders them:

1. ops registers `boomdrivedev/boomdrive` with the drive whose store holds
   the flake's versions, and sets the repository's variables
   `TIMBER_DRIVE` and `TIMBER_REGISTRY`
   (`a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity`).
   Until then, each run of the job `publish` fails at the store and
   publishes nothing.
2. After the bolt lands, so that no run of the old workflow `release` tags
   again, `main` takes the commit that the newest release tag names as a
   second parent, by a merge that keeps `main`'s tree
   (`git merge -s ours <tag>`), landed on `main` through sluice on the
   person's word. `main` then reaches that tag, and the bridge's landing is
   the first that timber's publish versions, from that tag.

The rest:

- No state moves. The tags made before this change stay.
- The rollback is a revert of the change. No landing makes a version
  again until a later change runs timber's publish.
