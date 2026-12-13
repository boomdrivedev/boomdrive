# Verify

The change `boomdrive-is-versioned-by-timbers-publish`, verified on
`change/boomdrive-is-versioned-by-timbers-publish` at `9925c1ca`,
which holds `bolt/the-set-is-released-by-timbers-publish` at
`c5b9c1ab`, the bolt's head here and on `origin`.

Outcome: the checks pass, OpenSpec passes, and the work meets every
requirement and scenario of the change's specs. The change is archived.

## The checks

`sluice exec bolt/the-set-is-released-by-timbers-publish`, run once
with no command after it: **passed**, 22 tasks (20 replayed), their
results recorded under their keys for `9925c1c`. The tasks ran are the
affected projects' `check-static` tasks: the format, lint and type
check of `boomdrive`, `boomdrive-control`, `boomdrive-crew` and
`boomdrive-hosted`; `nix:format`, `nix:lint` and `nix:typecheck`;
`root:format`; `site:check` and `site:workflow`; `site-address:format`,
`site-address:lint` and `site-address:typecheck`; and
`models:typecheck`, with `site:install` and `site-address:install` as
dependencies.

## OpenSpec

- `openspec instructions apply --change boomdrive-is-versioned-by-timbers-publish --json`:
  state `all_done`, all 20 tasks done (1.1 to 8.1, with 5.3 and 7.3).
- `openspec validate boomdrive-is-versioned-by-timbers-publish --strict`:
  `Change 'boomdrive-is-versioned-by-timbers-publish' is valid`.

## The tasks' own checks

Each check below was run as its task names it, where it is a read of
the tree and not a suite:

| Task | Check | Outcome |
|---|---|---|
| 1.2 | `git grep -n CARGO_PKG_VERSION -- crates` | finds nothing |
| 6.1 | `git diff bolt/…...HEAD -- Cargo.lock` | no change; no `version` in `Cargo.toml` or any crate's |
| 6.2 | `git ls-files -- .github/workflows/release.yml release.sh set-version.sh` | prints nothing |
| 6.3 | `devenv shell -- release-preview` | exit 0, notes headed `## Unreleased`, `git status` clean after |
| 6.4 | `sh check-versions.sh` | exit 0 |
| 7.1 | the task's `git grep -n -F …` | finds nothing |
| 7.3 | `git grep -n -E -e 'workflow release' -e 'which .release.' -- ':!openspec'` | finds nothing |
| 7.3 | `awk '/^name:/ { exit } length > 80' .github/workflows/cache.yml` | prints nothing |
| 8.1 | `boom show boomdrive-names-no-version-in-its-tree-and-takes-no-release-commit` | newest version `89febd81a159`, proposed, names each part that groups 1 to 7 built |

## The specs against the work

**install.** `install.sh` has no `version=` and no variable `version`,
takes `--version <tag>` held to `v<major>.<minor>.<patch>`, asks
GitHub's `releases/latest` once without it, and asks nothing for the
uninstall. Its last line names the set by `$tag` and crew's flake at
crew's stable, and its opening comment says both (task 5.3).
`check-install.sh`'s case of no attach command holds the line to name
`flume host attach`, `github:boomdrivedev/crew` and crew's stable. The
change's install delta modifies four requirements and adds one. None of
them is the requirement the bolt changed, `The install attaches the
host by the attach command alone`, so the archive keeps the bolt's
words of crew's stable.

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
`check-versions.sh`'s scenarios. The workflow `release`, `release.sh`
and `set-version.sh` are gone, and no file of the tree but `openspec/`
names the workflow `release`: `CLAUDE.md` says that a push of a tag
`v*`, which timber's publish pushes, runs `cache.yml`, as the
workflow's opening comment says, and `site/check-site.sh`'s comment no
longer cites a reading of it. `openspec/specs/releases/spec.md`'s
Purpose is design decision 8's.

**merge-gate.** `root:workflow` is gone from `moon.yml` and from
`the_static_checks_are_each_projects_format_lint_and_type_check`.

## Notes

- `release-preview` warns that git-cliff skipped one commit it could
  not parse: the merge of the bolt, whose subject git wrote.
  `cliff.toml` and `check-commits.sh` leave such merges out by design.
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
