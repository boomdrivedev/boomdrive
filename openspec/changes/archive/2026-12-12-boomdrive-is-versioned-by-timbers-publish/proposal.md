# Proposal

## Why

Boomdrive still writes its own version. `main`'s tree names `0.0.0` in
`Cargo.toml` and in `install.sh`. The workflow `release` tags a release
commit off `main`, in which `set-version.sh` writes the version. The
runner prints the version that cargo compiles in. The accepted rules
forbid each of these: no file of a tree carries a version, a version's
tag names a commit that `main` landed, a binary names its revision and
its build, git-cliff names each version in timber's publish, and a
release commit holds only git-cliff's outputs. design.md lists the
claims, with the two rulings of the design agent for the set's own tag
and for the table of tools. Each tool's change of this name makes the
same change in its own tree.

## What Changes

- **No file of the tree carries Boomdrive's version.**
  `[workspace.package]` and each crate name none, and `Cargo.lock` keeps
  the `0.0.0` that cargo writes for a crate with no version. `install.sh`
  has no `version=` line. `root:versions` holds the tree to this.
- **The runner names its revision and its build.** `boomdrive
  --version` prints `boomdrive revision <commit>, built by <rustc -V>
  for <target>`, the line of timber's binary. The hello and the line
  that `boomdrive run` starts with give the same words, and the hello to
  flume host gives `boomdrive/<revision>`. The flake's `boomdrive`
  package names no version and gives its build the flake's revision.
- **BREAKING** Boomdrive makes no version, tag or release of its own.
  The workflow `release` goes, with `release.sh`, `set-version.sh` and
  the task `root:workflow`. The releases made before this change, `v0.1.0`
  up to the newest, stay.
- **`cliff.toml` is the template of the set's notes.** It names no output,
  so Boomdrive takes no release commit. It holds no `[bump]`, since
  timber's version rule gives the bump. The notes keep their groups and
  `Moving a host`, and their table of tools gives way to one line that
  names `versions.json`. `release-preview` shows the notes since the
  newest tag, and names no version.
- **The set's release tag comes from the flake that pins the set.** The
  flake exports `lib.pinnedTag`, which reads the tag that a lock pins an
  input at. The set's modules take the set's tag from a new option,
  `services.boomdrive.version`, which the flake that pins the set fills
  with that function. Where the option holds no tag, the modules give
  Flume no `[set]`. Each tool's version in `lib.versions` and in Flume's
  `[set]` is the tag that the set's own lock pins it at, through the same
  function.
- **The install finds the tag that it adds.** `install.sh` adds the set at
  the tag of the release that GitHub marks latest, or at the tag that its
  new flag `--version` names.
- The README, `CLAUDE.md` and each comment that names the release commit,
  `0.0.0` or `set-version.sh` say how Boomdrive is versioned now.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `releases`: the next version, the workflow `release`, the release commit,
  `main`'s `0.0.0`, `set-version.sh`, the install's `version=` and the
  table of tools leave. The tree names no version, Boomdrive makes no
  version, tag or release of its own, the notes are `git cliff`'s under
  `cliff.toml` and name `versions.json`, and `release-preview` names no
  version.
- `running`: `boomdrive --version`, the start line and both hellos name the
  runner's revision and its build, never a version.
- `family-packages`: the runner's package and the set's herdr plugins name
  no version, the flake gives `lib.pinnedTag`, and each tool's version in
  `lib.versions` is its pin's tag.
- `service-modules`: `services.boomdrive.version` holds the set's release
  tag, Flume's `[set]` takes its version from it, and no `[set]` is given
  without it.
- `install`: the flag `--version`, and the tag of the release that GitHub
  marks latest in place of `version=`.
- `merge-gate`: `root:workflow` leaves the static tasks.

## Impact

- Code: `Cargo.toml` and each crate's `Cargo.toml`; a new `build.rs`,
  `build/revision.rs` and `src/version.rs` in `crates/boomdrive`, with
  `main.rs`, `hello.rs`, `run.rs` and `flume_host.rs` and their tests;
  `flake.nix`, `nix/packages/boomdrive.nix`, `launcher.nix`,
  `herdr-plugins.nix`, a new `nix/pinned-tag.nix`, `nix/versions.nix`,
  `nix/modules/options.nix`, `nix/modules/set-versions.nix` and
  `nix/tests`; `install.sh`, `check-install.sh` and `install-cases/`;
  `cliff.toml`, `check-versions.sh`, `check-releases.sh`, `moon.yml` and
  `devenv.nix`; the comments of `.github/workflows/cache.yml`; `README.md`
  and `CLAUDE.md`.
- Removed: `.github/workflows/release.yml`, `release.sh` and
  `set-version.sh`.
- Other repositories: crew's flake pins the set and must fill
  `services.boomdrive.version` with `lib.pinnedTag`. Until it does, a crew
  host's Flume gets no `[set]`, and flume host tells flume's version alone.
  This place cannot change crew. The planner queues crew's change.
- Out of scope, and the later change of the bolt
  `the-set-is-released-by-timbers-publish`: the set released by timber's
  publish. That change declares the flake to timber's publish in
  `.config/timber.toml`, with its component's paths, which leave out the
  site, and its version rule, and runs `timber publish` and `timber follow`
  on each landing of `main`. It makes `versions.json` from `lib.versions`,
  attaches it beside `install.sh`, makes the flake's GitHub release follow
  `stable`, and runs `cache` at each new tag. Until it lands, Boomdrive
  makes no new release, and the bolt does not land on `main`.
