# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its specs. Each command runs from the place's root as the
task writes it. A script that runs git does so in a scratch folder under
`${SLUICE_TMP:-${TMPDIR:-/tmp}}`, with no configuration of the host's
git. Each comment says its point or names the claims it rests on, by the
names design.md gives. A file copied from flume names flume's file and
commit.

## 1. The runner names its revision and its build

- [x] 1.1 `crates/boomdrive/build.rs` and `crates/boomdrive/build/revision.rs`
  are boomdrivedev/flume's `crates/flume/build.rs` and
  `crates/flume/build/revision.rs` at `b3eee8ab`, named for boomdrive:
  `BOOMDRIVE_REVISION` given to the build, else the checkout's HEAD, else
  `unknown`, and `BOOMDRIVE_BUILD`, `rustc -V` and the target. A new
  `crates/boomdrive/src/version.rs`, declared in `src/lib.rs`, gives
  `REVISION`, `BUILD` and `LINE`, `revision <revision>, built by <build>`,
  and holds flume's two tests of the revision, named for boomdrive
  (design decision 2). True when
  `devenv shell -- cargo test -p boomdrive --lib version` passes both
  tests.
- [x] 1.2 `boomdrive --version` and `-V` print `boomdrive ` and
  `version::LINE` through clap's `version`. `hello::runner_version` gives
  the same words, the line `boomdrive run` starts with (`run.rs`) opens
  with them, and the hello to flume host (`flume_host.rs`) is
  `boomdrive/<revision>`. No source of the crate reads `CARGO_PKG_VERSION`.
  The tests that compared `CARGO_PKG_VERSION` compare the library's
  `version` constants: `the_version` in `tests/running.rs` checks the
  line's form and that it holds no version, and `started` in
  `tests/running.rs`, `left_for_the_user` in `tests/dropped.rs`,
  `each_tools_first_line_and_one_not_there` in `tests/hello.rs` and the
  hellos of `a_status_ask` and `a_subscription` in `tests/flume_host.rs`
  take the new words. True when `sluice exec main -- moon run boomdrive:test`
  passes and `git grep -n CARGO_PKG_VERSION -- crates` finds nothing.

## 2. The flake's packages name no version

- [x] 2.1 `nix/packages/boomdrive.nix` takes `name = "boomdrive"`, reads
  nothing of `Cargo.toml`'s version, and gives `env.BOOMDRIVE_REVISION` from
  an argument `revision`, which `flake.nix` gives as `self.rev or
  self.dirtyRev or "unknown"`. `nix/packages/launcher.nix` names the
  launcher and its menu with no version, and `nix/packages/herdr-plugins.nix`
  sets no `version`. Each file's opening comment says that it names no
  version, citing `no-file-of-a-tree-carries-a-version` and, for the
  runner, `a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`
  (design decision 3). In `nix/tests/packages.nix`, the case "The runner
  at its tree's version" becomes "The runner names no version and is
  given its revision", which holds each system's `boomdrive` to the name
  `boomdrive`, no `version` and `env.BOOMDRIVE_REVISION` the tested flake's
  `rev`, else `dirtyRev`, else `unknown`. The case of `herdr-plugins` holds
  it to give no `version`. True when
  `sluice exec main -- moon run nix:test` passes.

## 3. One function reads a pin's tag

- [x] 3.1 `nix/pinned-tag.nix` gives `pinnedTag lock input` as design
  decision 4 says, and `flake.nix` gives it as `lib.pinnedTag`. A new
  `nix/tests/pinned-tag.nix`, listed in `nix/tests/default.nix`, holds the
  three scenarios of the requirement `The flake gives the tag that a lock
  pins an input at`, on locks that are files under
  `nix/tests/files/pinned-tag/`, since nix/check.sh's store is read-only
  and a lock written with `builtins.toFile` is never there to read, the
  failure read with `builtins.tryEval`. True when
  `sluice exec main -- moon run nix:test` passes.
- [x] 3.2 `nix/versions.nix` gives each tool that is an input of the set's
  `flake.lock` the version of the tag that `pinnedTag` reads, without the
  `v`, and the package's version where it reads none or the tool is no
  input. Its opening comment and `flake.nix`'s on `lib.versions` say so,
  and `flake.nix`'s comments on the packages of Flume, timber and sluice
  say that the set takes each tool's version from its pin's tag, citing
  `the-set-gives-flume-its-versions-in-host-set` in place of
  `a-build-takes-its-version-from-its-tree` (design decision 4). In `nix/tests/versions.nix`, "Every system's
  versions" holds the scenario of the requirement `The flake gives each
  tool's version and least version`, and a new case "A tool's package
  names no version but its pin's" holds the three scenarios of that
  requirement. True when `sluice exec main -- moon run nix:test` passes.

## 4. The set's tag reaches Flume's [set]

- [x] 4.1 `nix/modules/options.nix` declares `services.boomdrive.version`
  as design decision 5 says. `nix/modules/set-versions.nix` gives
  `services.flume.settings.set` only where Flume is on and the option holds
  a tag, its `version` the tag without the `v`, and its comment says so,
  citing `the-set-gives-flume-its-versions-in-host-set` and
  `flume-reads-the-sets-versions-from-its-managed-layers-set-table`. The
  comments of `darwin.nix` and `nixos.nix` that name the set's version say
  where it comes from. True when
  `sluice exec main -- moon run nix:typecheck` passes.
- [x] 4.2 `nix/tests/set-versions.nix` holds each scenario of the
  requirements of `service-modules` that this change adds or modifies, on
  nix-darwin and on NixOS: the option's default, a value that is no
  release tag, the tag of a pinning flake's lock, the set's version from
  the option, each tool's version, the set's versions with and without the
  set's switch, no tag and no `set`, Flume's forms, and a host's own and
  forced set version. `nix/tests/lib.nix`'s `setVersionsOf` and `toolsOf`
  give the set's tag, `v0.56.0`, where they give Flume the set's versions,
  and read nothing of `Cargo.toml`. True when
  `sluice exec main -- moon run nix:test` passes.
- [x] 4.3 `README.md`'s install with nix says what the requirement `The
  README names the set's versions` says, with design decision 4's line
  for a flake that pins the set. True when the README's words name
  `services.flume.settings.set`, `[set]`, `services.boomdrive.version` and
  `lib.pinnedTag`, and `sluice exec main -- moon run root:format` passes.

## 5. The install finds the tag that it adds

- [x] 5.1 `install.sh` takes `--version <tag>` and finds its tag as design
  decision 6 says, with no line `version=` and no variable named
  `version`. Its usage is `install.sh [--yes] [--version <tag>] [--cloud
  <address> --code <code>]` and `install.sh --uninstall [--yes]`, and its
  opening comment says how it finds the tag, citing
  `the-one-install-is-a-script-that-adds-the-set-from-the-flake`. Each
  file of `install-cases/usage/` gives that usage, and the new cases
  `a-version-that-is-no-tag` (`--version 0.56.0`) and
  `the-uninstall-with-a-version` (`--uninstall --version v0.56.0`) give
  their refusals. `check-install.sh` reads no `version=`. Its stub curl
  answers the ask for the latest release with a redirect to `v0.56.0`, and
  it holds each scenario of the `install` requirements this change adds
  or modifies (design decision 6). True when
  `sluice exec main -- moon run root:install` passes.
- [x] 5.2 `README.md`'s section on the install says that it adds the tag
  that GitHub marks latest, or the tag that `--version` names, and that
  `releases/download/v<version>/install.sh` adds the latest unless given
  `--version`. True when `sluice exec main -- moon run root:format` passes.
- [x] 5.3 The merge of `bolt/the-set-is-released-by-timbers-publish` at
  `c5b9c1ab`, which names crew's flake at crew's stable
  (`the-persons-machines-take-beta-and-other-peoples-take-stable`), keeps
  both changes in `install.sh`: its last line names the set by `$tag`, as
  5.1 has it, and crew's flake at crew's stable, the tag of GitHub's latest
  release of crew, as the base has it, and its opening comment says both.
  True when `sluice exec main -- moon run root:install` passes, its case
  of no attach command naming crew's stable and the stub's `v0.56.0`.

## 6. Boomdrive makes no version, tag or release of its own

- [x] 6.1 `Cargo.toml`'s `[workspace.package]` gives no `version`, and no
  crate under `crates/` gives `version` or `version.workspace`.
  `Cargo.toml`'s comment says that no file of the tree carries Boomdrive's
  version and that timber's publish names it, citing
  `no-file-of-a-tree-carries-a-version`. `Cargo.lock` keeps cargo's
  `0.0.0` for each crate (design decision 1). True when
  `devenv shell -- cargo metadata --locked --format-version 1 --no-deps`
  exits 0 and `git diff --exit-code Cargo.lock` shows no change.
- [x] 6.2 `.github/workflows/release.yml`, `release.sh` and
  `set-version.sh` are gone, with the task `root:workflow` and its comment
  in `moon.yml`. `the_static_checks_are_each_projects_format_lint_and_type_check`
  in `crates/boomdrive/tests/rules.rs` names no `root:workflow`.
  `.github/workflows/cache.yml`'s opening comment says that a push of a tag
  `v*` runs it, and names no workflow `release` (design decision 7). True
  when `devenv shell -- cargo test -p boomdrive --test rules the_static_checks_are_each_projects_format_lint_and_type_check`
  passes and `git ls-files -- .github/workflows/release.yml release.sh set-version.sh`
  prints nothing.
- [x] 6.3 `cliff.toml` names no `output` and holds no `[bump]`. Its body
  ends with `### Tools` and the one line that names `versions.json` and
  `install.sh`, in place of the table. Its opening comment says that
  timber's publish renders the set's notes under it, that it names no
  output, so Boomdrive takes no release commit, and that timber's version
  rule gives the bump, citing
  `a-versions-notes-are-rendered-by-the-version-rules-tool`,
  `a-release-commit-is-an-option-that-writes-only-git-cliffs-outputs` and
  `each-release-names-each-tools-least-version`. `devenv.nix`'s
  `release-preview` runs `git-cliff --unreleased`, and its description and
  comment say that it shows the notes since the newest tag and that
  timber's publish names the version. `devenv.nix` drops `setVersions`
  and `BOOMDRIVE_SET_VERSIONS`, and the comments on git-cliff and jq name
  only the tasks that run them (design decision 7). True when
  `devenv shell -- release-preview` exits 0 and prints notes headed
  `Unreleased`.
- [x] 6.4 `check-versions.sh [<root>]` checks what design decision 1
  lists, with one line for each finding that names the file and what it
  found, and passes over the tree. `root:versions` runs it, tagged
  `check-fast`, with its inputs: `Cargo.toml`, each crate's `Cargo.toml`,
  `install.sh`, `cliff.toml`, `.github/workflows/**/*` and the script. Its
  comment in `moon.yml` names `no-file-of-a-tree-carries-a-version` and
  `a-versions-tag-names-the-commit-that-main-landed`. True when
  `sluice exec main -- moon run root:versions` passes.
- [x] 6.5 `check-releases.sh` holds each scenario of the requirements of
  `releases` that this change adds or modifies, as design decision 7 says:
  the notes by `git cliff --unreleased --tag <tag>` under the tree's
  `cliff.toml` in scratch repositories, `root:commits` by
  `check-commits.sh`, `release-preview`, and `check-versions.sh` on a
  scratch copy with each break planted. It runs no `release.sh` and no
  `set-version.sh`. `root:releases` takes the inputs it reads, and its
  comment in `moon.yml` says what it proves. `check-commits.sh`'s comment
  and `root:commits`' comment say that timber's publish tags a commit of
  `main`, and that older tags name release commits off it. True when
  `sluice exec main -- moon run root:releases` passes.

## 7. The pages say how Boomdrive is versioned

- [x] 7.1 `README.md`'s paragraphs on releases and their notes, and
  `CLAUDE.md`'s, say what design decision 8 says. Neither names
  `set-version.sh`, `release.sh`, `release.yml`, a release commit off
  `main` or `0.0.0`, and the README's command `cargo run -p boomdrive --
  --version` stays. No file of the tree but `openspec/` cites
  `main-names-version-0-0-0`, `a-release-tags-a-release-commit-off-main` or
  `a-build-takes-its-version-from-its-tree`, and no file but those of
  `openspec/` and `check-releases.sh`, whose scenarios plant a workflow
  `release.yml` and hold the tree to have no `release.sh` and no
  `set-version.sh`, names those files. True when
  `git grep -n -F -e set-version.sh -e release.sh -e release.yml -e main-names-version-0-0-0 -e a-release-tags-a-release-commit-off-main -e a-build-takes-its-version-from-its-tree -- ':!openspec' ':!check-releases.sh'`
  finds nothing and `sluice exec main -- moon run root:format` passes.
- [x] 7.2 `openspec/specs/releases/spec.md`'s Purpose is the one design
  decision 8 gives, the change's one edit outside its deltas. True when
  `sluice exec main -- moon run root:changes` passes.
- [x] 7.3 No file of the tree but `openspec/` names the workflow `release`,
  which 7.1's search for its file misses. `CLAUDE.md`'s paragraph on
  `.github/workflows/cache.yml` says that a push of a tag `v*`, which
  timber's publish pushes, runs it, as the workflow's opening comment
  says (design decision 8). `site/check-site.sh`'s comment on the workflow
  pages names no reading of a workflow release by `check-releases.sh`,
  which reads none (`a-code-comment-says-its-point-or-names-a-claim`).
  `.github/workflows/cache.yml`'s opening comment runs to no line over 80
  characters. True when
  `git grep -n -E -e 'workflow release' -e 'which .release.' -- ':!openspec'`
  finds nothing, `awk '/^name:/ { exit } length > 80' .github/workflows/cache.yml`
  prints nothing and `sluice exec main -- moon run root:format` passes.

## 8. The claim says what was built

- [x] 8.1 The claim
  `boomdrive-names-no-version-in-its-tree-and-takes-no-release-commit`,
  which the propose stage proposed from design.md, says what the tasks
  built. Where a task departed from design.md, a new version of the
  claim, proposed with `boom propose --amends`, says how and why. True
  when `boom show boomdrive-names-no-version-in-its-tree-and-takes-no-release-commit`
  gives a newest version whose decision names each part that groups 1 to
  7 built.
