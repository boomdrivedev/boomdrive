# Verify

The change `boomdrive-is-versioned-by-timbers-publish`, verified on
`change/boomdrive-is-versioned-by-timbers-publish` at `ea0e101b`,
which merges `bolt/the-set-is-released-by-timbers-publish` at
`c5b9c1ab`.

Outcome: the checks pass and OpenSpec passes, but the work falls short
of design decision 8, and so of task 7.1: `CLAUDE.md` still names the
workflow `release`, which the change removes. The change is not
archived, and goes back to its apply stage.

## The checks

`sluice exec bolt/the-set-is-released-by-timbers-publish`, run once
with no command after it: **passed**, 22 tasks (18 replayed), their
results recorded under their keys for `ea0e101`. The tasks ran are the
affected projects' `check-static` tasks, with `site:install` and
`site-address:install` as dependencies.

## OpenSpec

- `openspec instructions apply --change boomdrive-is-versioned-by-timbers-publish --json`:
  state `all_done`, all 19 tasks done (1.1 to 8.1, with 5.3).
- `openspec validate boomdrive-is-versioned-by-timbers-publish --strict`:
  `Change 'boomdrive-is-versioned-by-timbers-publish' is valid`.

## The tasks' own checks

Each check below was run as its task names it, where it is a read of
the tree and not a suite:

| Task | Check | Outcome |
|---|---|---|
| 1.2 | `git grep -n CARGO_PKG_VERSION -- crates` | finds nothing |
| 6.1 | `git diff bolt/…...HEAD -- Cargo.lock` | no change; no `version` in `Cargo.toml` or any crate's |
| 6.2 | `git ls-files -- .github/workflows/release.yml release.sh set-version.sh` | prints nothing; no `root:workflow` in `moon.yml`, `crates` or `.config` |
| 6.3 | `devenv shell -- release-preview` | exit 0, notes headed `## Unreleased`, `git status` clean after |
| 6.4 | `sh check-versions.sh` | exit 0 |
| 7.1 | the task's `git grep -n -F …` | finds nothing |
| 7.1 | design decision 8 on `CLAUDE.md` | **fails**: see below |
| 8.1 | `boom show boomdrive-names-no-version-in-its-tree-and-takes-no-release-commit` | newest version `89febd81a159`, proposed, names each part that groups 1 to 7 built |

## What falls short

**`CLAUDE.md` names the workflow `release`.** Design decision 8 says
that `README.md` and `CLAUDE.md` lose "the release commit, `0.0.0`,
`set-version.sh`, `release.sh` and the workflow `release`", and task
7.1 holds `CLAUDE.md` to say what decision 8 says. `CLAUDE.md` lines
143 to 146 still read:

> The workflow `.github/workflows/cache.yml` builds every package of
> every system the flake gives and pushes it to the family's cache,
> `boomdrive` on Cachix, once for each release, at its tag `v*`, which
> `release` runs it at, and at no push of a branch

"which `release` runs it at" names the workflow `release`, whose
`gh workflow run cache.yml --ref "$TAG"` ran the cache at each tag.
The change deletes that workflow, and `cache.yml` now runs at a push of
a tag `v*`, which timber's publish pushes, as `cache.yml`'s own opening
comment says. Task 7.1's `git grep` misses it, since it searches for
`release.yml` and not the workflow's name.

**`site/check-site.sh` cites the workflow `release`.** Its comment at
lines 66 and 67 says that the workflow `pages` is read line by line "as
check-releases.sh reads the workflow release". `check-releases.sh` no
longer reads a workflow `release`: it plants one in a scratch copy for
`check-versions.sh` to refuse. The comment points at a reading that the
change removed (`a-code-comment-says-its-point-or-names-a-claim`).

## The specs against the work

**install.** The merge of the bolt at `c5b9c1ab` keeps both changes in
`install.sh`: its last line names the set by `$tag` and crew's flake at
crew's stable, and its opening comment says both (task 5.3).
`check-install.sh`'s case of no attach command holds the line to name
`flume host attach`, `github:boomdrivedev/crew` and crew's stable. The
change's install delta modifies four requirements and adds one. None of
them is the requirement the bolt changed, `The install attaches the
host by the attach command alone`, so the archive keeps the bolt's
words of crew's stable. `install.sh` has no `version=` and no variable
`version`, takes `--version <tag>` held to `v<major>.<minor>.<patch>`,
asks GitHub's `releases/latest` once without it, and asks nothing for
the uninstall.

**running.** `crates/boomdrive/build.rs` and `build/revision.rs` give
`BOOMDRIVE_REVISION` and `BOOMDRIVE_BUILD`. `src/version.rs` gives
`REVISION`, `BUILD` and `LINE`. `--version`, `hello::runner_version`,
`run.rs`'s first line and `flume_host.rs`'s hello take the same words,
and no source of the crate reads `CARGO_PKG_VERSION`.

**family-packages.** `nix/packages/boomdrive.nix` is `name =
"boomdrive"` with `env.BOOMDRIVE_REVISION` from `self.rev or
self.dirtyRev or "unknown"`. `launcher.nix` and `herdr-plugins.nix`
name no version. `lib.pinnedTag` and `nix/versions.nix` give each
tool's version from its pin's tag, held by `nix/tests/pinned-tag.nix`
and `nix/tests/versions.nix`.

**service-modules.** `services.boomdrive.version` is a release tag or
`null`. `set-versions.nix` gives `services.flume.settings.set` only
where Flume is on and the option holds a tag, held on nix-darwin and
NixOS by `nix/tests/set-versions.nix`. The README names
`services.flume.settings.set`, `[set]`, `services.boomdrive.version`
and `lib.pinnedTag`.

**releases.** `cliff.toml` names no output and holds no `[bump]`, and
ends with `### Tools` and its line naming `versions.json` beside
`install.sh`. `release-preview` runs `git-cliff --unreleased`.
`check-versions.sh` passes over the tree, and `check-releases.sh` holds
the notes', `release-preview`'s, `check-commits.sh`'s and
`check-versions.sh`'s scenarios. The workflows `release`, `release.sh`
and `set-version.sh` are gone. `openspec/specs/releases/spec.md`'s
Purpose is design decision 8's.

**merge-gate.** `root:workflow` is gone from `moon.yml` and from
`the_static_checks_are_each_projects_format_lint_and_type_check`.

## Notes

- `.github/workflows/cache.yml` line 8, written by this change, runs
  to 119 characters, where the comment around it wraps at about 72.
- `crates/boomdrive-control` and `crates/boomdrive-crew` keep `"boomdrive
  0.0.0"` as a sample `runner_version` in their tests and in
  `shared.rs`. It is a value on the wire, not the runner's version, and
  no requirement of the change names those crates.
- The design builds to the proposed versions
  `the-set-gives-flume-its-versions-in-host-set@2411e4e21d19` and
  `each-release-names-each-tools-least-version@6bf7d878f195`. Boom still
  has `@65cc692ca30b` and `@f082b967efe4` accepted, and the change's own
  claim `boomdrive-names-no-version-in-its-tree-and-takes-no-release-commit`
  is proposed. Each waits on the person's acceptance in Boom.
