# Proposal

## Why

The person accepted
`boomdrives-version-is-git-cliffs-from-its-conventional-commits@9ca7954f63fd`:
a version of the Boomdrive flake is the one that git-cliff makes under
`cliff.toml` from the Conventional Commits since the flake's newest tag,
run by timber's publish on the landed commit. The gate holds every commit
since the newest tag to the convention, and a commit that changes only the
site makes no version.

The tree does not do this yet. Nothing runs timber's publish, so no
landing makes a version. `.config/timber.toml` declares no component, so
timber cannot read the installation `flake.github` that it holds. The
convention check, `root:commits`, runs in no gate. The workflow `cache`
waits for a tag push, and a tag that a workflow's own token pushes starts
no workflow, so the cache would never take a version that timber's publish
tags.

## What Changes

- **The flake is one component of timber's policy.** `.config/timber.toml`
  declares the component `flake`, with the tag prefix `v`, no outputs, and
  as its paths every path of the tree but the site's: `site/`,
  `site-address/` and `.github/workflows/pages.yml`. The paths that the
  component leaves out are the paths that `cliff.toml`'s `exclude_paths`
  leaves out. A new task, `root:component`, fails where a tracked file is
  in neither or in both.
- **timber's policy holds the flake's bump.** Its `[version]` gives what
  `cliff.toml`'s `[bump]` gave before the change that removed it: a
  feature bumps the minor version, and a breaking change bumps the minor
  version while the major version is 0.
- **A version counts on main's provenance.** The policy names the signer
  `main`, the identity of the new workflow `publish` on `main`, which may
  sign provenance and promotions, and accepts a version only with a
  provenance that `main` signed.
- **Main's publish job publishes and follows each landing.** The new
  workflow `.github/workflows/publish.yml` runs on each push to `main`. Where
  sluice landed the head, it runs the flake's own `timber publish` on it,
  and then `timber follow` with the version that the publish named.
- **The publish caches each release.** Where the publish names a release,
  the workflow `publish` calls the workflow `cache` with the release's tag.
  The workflow `cache` runs when called, and by hand, and no longer on a
  tag push.
- **Every branch's gate runs `root:commits`.** The task takes the tag
  `check-static` beside `check-fast`.
- `check-versions.sh`, `cliff.toml`, `check-commits.sh`, `moon.yml`, the
  README and `CLAUDE.md` say that timber's publish, which the workflow
  `publish` runs, names and tags each version.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `releases`: the flake is one component of timber's policy over every path
  but the site's, its bump is in timber's policy, a version counts on main's
  provenance, and the workflow `publish` publishes and follows each landing
  and calls `cache` for each release. `root:commits` runs in every branch's
  gate. A workflow runs timber's publish, and no workflow line makes a
  commit, a tag or a release by itself.
- `merge-gate`: `root:commits` joins the static tasks.
- `binary-cache`: the workflow `cache` runs when the workflow `publish`
  calls it with a release's tag, and by hand, and on no push.

## Impact

- Files: `.config/timber.toml`, a new `.github/workflows/publish.yml`,
  `.github/workflows/cache.yml`, a new `check-component.sh`, `moon.yml`,
  `nix/moon.yml`, `nix/tests/workflow.nix`, a new `nix/tests/publish.nix`,
  `nix/tests/default.nix`, `check-versions.sh`, `check-commits.sh`,
  `check-releases.sh`, `cliff.toml`, `crates/boomdrive/tests/rules.rs`,
  `README.md` and `CLAUDE.md`.
- Systems: GitHub runs the workflow `publish` on each push to `main`, with
  the forge's identity token, and timber's store for the drive records each
  publish.
- Before the first publish (design, Migration Plan): ops registers
  `boomdrivedev/boomdrive` with the drive and sets the repository's
  variables `TIMBER_DRIVE` and `TIMBER_REGISTRY`. After the bolt lands,
  `main` takes the newest release tag's commit as a second parent, so that
  timber's publish reads that tag.
- Out of scope: the flake's outputs, `install.sh` and `versions.json`,
  which a later change declares to timber's publish
  (`each-release-names-each-tools-least-version`). Until then, the
  installation `flake.github` names an asset that no version holds, and the
  flake's stable does not move, since its policy names no person's passkey.
