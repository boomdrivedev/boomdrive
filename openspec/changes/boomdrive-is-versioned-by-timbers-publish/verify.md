# Verify

The change `boomdrive-is-versioned-by-timbers-publish`, verified on
`change/boomdrive-is-versioned-by-timbers-publish` at `d26fc2c8`,
cut from `bolt/the-set-is-released-by-timbers-publish` at `8ef37407`.

Outcome: the checks pass, OpenSpec passes, and the work meets every
requirement and scenario of the change's six delta specs.

## The checks

`sluice exec bolt/the-set-is-released-by-timbers-publish`, run once
with no command after it: **passed**, 22 tasks, their results recorded
under their keys for `d26fc2c`. The tasks ran are the affected
projects' `check-static` tasks:

- `boomdrive`, `boomdrive-control`, `boomdrive-crew`,
  `boomdrive-hosted`: `format`, `lint`, `typecheck`
- `nix`: `format`, `lint`, `typecheck`
- `root:format`
- `site:check`, `site:workflow`
- `site-address`: `format`, `lint`, `typecheck`
- `models:typecheck`

`site:install` and `site-address:install` also ran as dependencies.
`root:workflow` is not among them, since the change removes it.

## OpenSpec

- `openspec instructions apply --change boomdrive-is-versioned-by-timbers-publish --json`:
  state `all_done`, all 18 tasks done (1.1 to 8.1).
- `openspec validate boomdrive-is-versioned-by-timbers-publish --strict`:
  `Change 'boomdrive-is-versioned-by-timbers-publish' is valid`.

## The tasks' own checks

Each check below was run as its task names it, where it is a read of
the tree and not a suite:

| Task | Check | Outcome |
|---|---|---|
| 1.2 | `git grep -n CARGO_PKG_VERSION -- crates` | finds nothing |
| 6.1 | `git diff bolt/…...HEAD -- Cargo.lock` | no change; `[workspace.package]` gives `edition` alone; no crate gives `version` |
| 6.2 | `git ls-files -- .github/workflows/release.yml release.sh set-version.sh` | prints nothing; no `root:workflow` in `moon.yml`, `rules.rs` or `.config/` |
| 6.3 | `devenv shell -- release-preview` | prints notes headed `## Unreleased`, writes nothing (`git status` clean after) |
| 6.4 | `sh check-versions.sh` | exit 0: "no manifest, install.sh or cliff.toml names a version, and no workflow makes a commit, a tag or a release" |
| 7.1 | the task's `git grep -n -F …` over the tree but `openspec` and `check-releases.sh` | finds nothing |
| 8.1 | `boom show boomdrive-names-no-version-in-its-tree-and-takes-no-release-commit` | newest version `89febd81a159` names each part that groups 1 to 7 built |

## The specs against the work

**running.** `crates/boomdrive/build.rs` and `build/revision.rs` give
`BOOMDRIVE_REVISION` (given, else the checkout's HEAD, else `unknown`)
and `BOOMDRIVE_BUILD` (`rustc -V` and the target), watching HEAD's file
and the branch's. `src/version.rs` gives `REVISION`, `BUILD` and
`LINE`, and holds the two tests of the revision: given, checkout,
`unknown`, and a commit or checkout rebuilding the line. `main.rs` gives
clap `version = LINE`, so `--version` and `-V` print `boomdrive
revision <r>, built by <b>`. `hello::runner_version`, `run.rs`'s
`started` line and `flume_host.rs`'s hello (`boomdrive/<REVISION>`)
take the same words. `tests/running.rs`'s `the_version` holds the
line's form and that it names no version; `no_command` holds exit 2.

**family-packages.** `nix/packages/boomdrive.nix` is `name =
"boomdrive"` with `env.BOOMDRIVE_REVISION = revision`, which
`flake.nix` gives as `self.rev or self.dirtyRev or "unknown"`, and
reads nothing of `Cargo.toml`. `launcher.nix` and `herdr-plugins.nix`
name no version. `nix/pinned-tag.nix` is `lib.pinnedTag`: a
`v<major>.<minor>.<patch>` `original.ref`, else `null`, `null` for a
follower, and a throw naming a name that is no input.
`nix/tests/pinned-tag.nix` holds its three scenarios on lock files
under `nix/tests/files/pinned-tag/`. `nix/versions.nix` gives each
tool's version from its pin's tag, else its package's.
`nix/tests/versions.nix` holds "Every system's versions" and "A tool's
package names no version but its pin's" with its three scenarios;
`nix/tests/packages.nix` holds the runner's name, no version and
revision, and `herdr-plugins` with no version.

**service-modules.** `nix/modules/options.nix` declares
`services.boomdrive.version`, `nullOr (strMatching
"v[0-9]+\\.[0-9]+\\.[0-9]+")`, `null` by default.
`set-versions.nix` gives `services.flume.settings.set` only where
Flume is on and the option holds a tag, `version` without the `v`,
`tools` from `versions.nix` with null versions dropped, at normal
priority. `nix/tests/set-versions.nix` holds every scenario on
nix-darwin and NixOS: the default, a value that is no tag, a pinning
flake's lock, with and without the set's switch, the set's version,
no tag and no set, each tool's version, Flume's forms, no set without
Flume, and a host's own and forced version. The README's install with
nix names `services.flume.settings.set`, `[set]`,
`services.boomdrive.version` and `lib.pinnedTag`, and says that a
flake with no tag, and a Mac set up by the install alone, give none.

**install.** `install.sh` has no `version=` and no variable `version`.
It takes `--version <tag>`, held to `v<major>.<minor>.<patch>` by
`is_tag` (exit 2 otherwise, and with `--uninstall`). With no
`--version` it asks once, `curl -fsS -o /dev/null -w
'%{redirect_url}'` of `releases/latest`, takes the tag after the last
`/tag/`, and exits 1 naming that address and `--version` where the ask
fails or names no tag. The uninstall runs before the ask and asks
nothing. The usage line names `--version <tag>` in every case of
`install-cases/usage/`, with the two new cases. `check-install.sh`'s
stub curl redirects to `v0.56.0` and the cases hold: the latest
release asked once and said, `--version v0.55.12` asking nothing, a
failed ask, an address with no tag, and the uninstall asking nothing.

**releases.** `check-versions.sh` fails, naming the file and what it
found, on a workspace version, a crate's `version` or
`version.workspace`, an `install.sh` `version=` at any indent, a
workflow line that runs `git commit`, `git tag`, `git push` or `gh
release` (comments aside), and a `cliff.toml` `output` under
`[changelog]` or `[bump]`; it reads no `Cargo.lock`. `cliff.toml`
names no output, holds no `[bump]`, keeps the groups, `Moving a host`
and `exclude_paths`, and ends with `### Tools` and its one line naming
`versions.json` beside `install.sh`. `release-preview` runs
`git-cliff --unreleased`. `check-releases.sh` holds every scenario of
the notes in scratch repositories (headed by the tag, groups in order,
no chore or trailer, Tools after Moving a host, two steps, no step, a
chore that names a step, the site alone, the site's address alone, the
site and the runner, after a release commit, after a tag on main),
`release-preview`'s, `check-commits.sh`'s six, and `check-versions.sh`
on the tree's copy and on each planted break. `root:versions`' and
`root:releases`' inputs are the files each reads.
`openspec/specs/releases/spec.md`'s Purpose is design decision 8's.

**merge-gate.** `root:workflow` is gone from `moon.yml` and from
`the_static_checks_are_each_projects_format_lint_and_type_check`, and
the static tasks the check ran are exactly the requirement's.

## Notes

- The design builds to the proposed versions
  `the-set-gives-flume-its-versions-in-host-set@2411e4e21d19` and
  `each-release-names-each-tools-least-version@6bf7d878f195`, the
  design agent's rulings, as design.md says. Boom still has
  `@65cc692ca30b` and `@f082b967efe4` accepted, and the change's own
  claim `boomdrive-names-no-version-in-its-tree-and-takes-no-release-commit`
  is proposed. Each waits on the person's acceptance in Boom.
- The bolt does not land on `main` until its later change, the set
  released by timber's publish, lands with it, and crew's flake fills
  `services.boomdrive.version` in crew's own change, as the proposal
  says.
