# Design

## Context

See proposal.md for why. The claims that this design builds to:

- `no-file-of-a-tree-carries-a-version@05cb6ae7f0ac`
- `a-versions-tag-names-the-commit-that-main-landed@ade12a012b73`
- `a-build-names-its-revision-and-takes-nothing-from-outside-its-tree@07614aabced1`
- `a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it@d130dd4a3ec3`
- `a-release-commit-is-an-option-that-writes-only-git-cliffs-outputs@f9ee780abce3`
- `boomdrives-version-is-git-cliffs-from-its-conventional-commits@9ca7954f63fd`
- `the-set-gives-flume-its-versions-in-host-set@2411e4e21d19` and
  `each-release-names-each-tools-least-version@6bf7d878f195`, the design
  agent's rulings on this change's questions. Both are proposed and wait
  on the person, and this change builds to them as the design agent said.
- `flume-reads-the-sets-versions-from-its-managed-layers-set-table@d6f5444a45e9`
- `timbers-binary-names-its-revision-and-its-build@0961172594e9`
- `a-versions-notes-are-rendered-by-the-version-rules-tool@69f971311f1b`

Where the version lives now:

| Place | Today |
|---|---|
| `Cargo.toml` | `[workspace.package] version = "0.0.0"`, each crate `version.workspace = true` |
| `Cargo.lock` | `0.0.0` for each crate |
| `install.sh` | `version=0.0.0`, which picks the tag it adds |
| runner | `boomdrive --version`, the hello, the start line and the hello to flume host give `CARGO_PKG_VERSION` |
| flake | `boomdrive.nix`, `launcher.nix`, `herdr-plugins.nix` and `set-versions.nix` read `Cargo.toml`'s version |
| release | `release.yml` runs `release.sh next`, `notes` and `commit`. `set-version.sh` writes the version into a release commit off `main`. `root:versions` holds `main` to `0.0.0` |

A flake's `self` gives its revision and never its tag. timber's file
projection packs a file's own bytes under any version, so timber cannot
write a version into `install.sh`. timber's publish renders the notes
from the commits alone, under the repository's `cliff.toml`.

flume, sluice, boom, timber and rollway made this change in their own
trees under the same name. This design takes their form wherever the
set has the same part.

## Goals / Non-Goals

**Goals:**

- No tracked file names Boomdrive's version, and checks hold the tree to it.
- The runner names its revision and its build.
- Boomdrive makes no version, tag or release of its own.
- The set's tag reaches Flume's `[set]` from the flake that pins the set.
- The install finds the tag that it adds.

**Non-Goals:**

- Running timber's publish. `.config/timber.toml`, the job on `main`, the
  making and attaching of `versions.json`, the GitHub release that follows
  `stable` and the dispatch of `cache` at each new tag are the later
  change of the bolt.
- crew's flake. It pins the set and fills `services.boomdrive.version`
  in crew's own change, which the planner queues.
- Tools whose releases name no version. The pins do not move in this
  change. The change that moves a pin to such a release takes the tool
  through its `withVersion`, writes the version into each manifest of
  `unversioned` that the set copies, and reads Flume's version where the
  runner reads `flume --version` today (see Risks).

## Decisions

### 1. The tree names no version

`Cargo.toml`'s `[workspace.package]` gives `edition` alone, and no crate
gives `version` or `version.workspace`. Cargo writes `0.0.0` in
`Cargo.lock` for a crate that names no version. That line is cargo's
record and names no release, as sluice's `cargo-lock-zero-version-is-cargos-record`
says for its crates, so `root:versions` does not read the lock.
`install.sh` loses `version=`.

`check-versions.sh` is rewritten for the requirements of `releases`. It
fails, naming the file and what it found, on each of these:

- a `version` under `[workspace.package]`;
- a crate's `version` or `version.workspace`;
- a line of `install.sh` that sets `version=`, at any indent;
- a line of a workflow under `.github/workflows/` that runs `git commit`,
  `git tag`, `git push` or `gh release`;
- an `output` under `cliff.toml`'s `[changelog]`, or a `[bump]`.

`root:versions` stays a `check-fast` task, as flume's and timber's do. Its
inputs are the files it reads. Test data that stands for a runner's text,
such as the crates' fakes of a hello, keeps its words, as do the
protocol's examples, whose released versions never change.

- Not taken: the check goes, with no task in its place, as boom's change
  did. The set's tree has four places a version crept into, and the
  check costs one script that already exists.

### 2. The runner names its revision and its build

`crates/boomdrive` takes flume's `build.rs` and `build/revision.rs` at
`b3eee8ab`, with timber's form named for boomdrive: `BOOMDRIVE_REVISION`
given to the build, else the checkout's HEAD, else `unknown`, with HEAD's
file and the branch's watched, and `BOOMDRIVE_BUILD`, `rustc -V` and the
target. A new `src/version.rs` gives `REVISION`, `BUILD` and `LINE`
(`revision <revision>, built by <build>`), and runs the revision's two
tests, as flume's `src/version.rs` does.

- `boomdrive --version` prints `boomdrive ` and `LINE`, through clap's
  `version`.
- `hello::runner_version` gives the same words. The control plane, crew's
  state and the hosted line `this runner is <runner_version>` carry them as
  text. None compares versions, and the hosted control plane's
  `newest_release` is said and never compared.
- The line `boomdrive run` starts with opens with the same words.
- The hello to flume host is `boomdrive/<revision>`. flume host reads only
  that a hello is there.

The runner reads no version at run time, and writes none beside its
binary. `a-tool-reads-its-version-from-the-package-that-installed-it`
binds boom, flume, sluice and weir, whose residents hand over by version.
No one compares the runner's version.

- Not taken: `withVersion` and a `boomdrive.version` beside the binary, as
  flume gives. Nothing would read it.

### 3. The flake's packages name no version

`nix/packages/boomdrive.nix` takes `name = "boomdrive"` and
`env.BOOMDRIVE_REVISION`, which `flake.nix` gives from `self.rev`, else
`self.dirtyRev`, else `unknown`. Its source has no `.git`. `launcher.nix`
(the launcher and its menu) and `herdr-plugins.nix` take names with no
version. None reads `Cargo.toml`.

### 4. One function reads a pin's tag

`nix/pinned-tag.nix` gives `pinnedTag lock input`, which the flake exports
as `lib.pinnedTag`. It reads the lock's JSON. It finds the node that the
root's input names, and gives its `original.ref` where that ref is a
release tag `v<major>.<minor>.<patch>`, else `null`. An input that follows
another gives `null`. A name that is no input of the root fails, naming
it.

The set uses it for its own tools. `nix/versions.nix` gives each tool
that is an input of the set's lock the version of the tag that the lock
pins it at, without the `v`. For a tool that the lock pins by no tag,
Rex's archive, and for Ghostty, which is no input, it gives the package's
version. Each tool's version still comes from its pin's tag, as
`withVersion` takes it (`the-set-gives-flume-its-versions-in-host-set@2411e4e21d19`,
point 4). A new case of `nix:test` holds each tagged tool's package to its
tag's version where the package gives one, and lets a package that names
none pass.

A flake that pins the set gives the set's modules its tag with the same
function:

```nix
{ services.boomdrive.version = boomdrive.lib.pinnedTag ./flake.lock "boomdrive"; }
```

- Not taken: each pinning flake reads its lock in its own words. The
  ruling asks one function, so no flake types the tag or reads its lock
  its own way.
- Not taken: the set reads its tools' tags from `flake.nix`'s URLs, as
  `nix/packages/tag.nix` does for worktrunk. The lock is what a pinner has
  too, and `nix:typecheck` already holds each URL's tag to the lock's.

### 5. The set's tag reaches Flume's [set]

`nix/modules/options.nix` declares `services.boomdrive.version`, of the
type `nullOr (strMatching "v[0-9]+\\.[0-9]+\\.[0-9]+")`, `null` by
default, its description naming `lib.pinnedTag`. `set-versions.nix` gives
`services.flume.settings.set` only where Flume is on and the option holds
a tag. `version` is the tag without its `v`, and `tools` is each tool of
`lib.versions` with a version. With no tag, it gives no `set`, and flume
host tells flume's version alone.

The ruling names the table `[host.set]` and the value the tag, such as
`v0.55.9`. The modules write the table that Flume's module writes and
flume reads, `[set]` through `services.flume.settings.set`
(`flume-reads-the-sets-versions-from-its-managed-layers-set-table@d6f5444a45e9`).
They give the tag's numbers, since Flume's `[set]` refuses a version
whose first character is no digit. The shape is the one that the modules
already give. Only the source of `version` changes.

### 6. The install finds its tag

`install.sh` reads its tag before it reads the profile:

- given `--version <tag>`, that tag, which the flags' check holds to
  `v<major>.<minor>.<patch>`;
- otherwise one ask, `curl -fsS -o /dev/null -w '%{redirect_url}'
  https://github.com/boomdrivedev/boomdrive/releases/latest`. The tag is
  what follows the last `/tag/` of the address that GitHub redirects to,
  held to the same form.

A failed ask, or an address with no tag, exits 1, naming the address and
`--version`, before anything is installed. The flake is
`github:boomdrivedev/boomdrive/$tag`. The words that name a version name
the tag's numbers, as before. The uninstall takes out the elements of
every release and asks nothing. The script names no variable `version`,
so `root:versions` finds no line `version=`.

`check-install.sh` reads no `version=`. Its stub curl answers the ask for
the latest release with a redirect to a fixed tag, `v0.56.0`. The cases
that held the install to run no curl allow that one ask. A case gives
`--version`, and one case has the ask fail. The usage line names
`--version <tag>` in every case of `install-cases/usage/`. Two new cases
are there: `a-version-that-is-no-tag` and `the-uninstall-with-a-version`.

- Not taken: GitHub's API, `releases/latest`, read as JSON. It counts
  against an unsigned host's rate limit, and needs a JSON reader on a Mac
  with no Nix.
- Not taken: the set at `main`. The install would add what no release
  named.

### 7. Boomdrive makes no release of its own

`.github/workflows/release.yml`, `release.sh` and `set-version.sh` go,
with the task `root:workflow`, which linted only `release.yml`. The
merge gate's static tasks lose it. `cache.yml` keeps its trigger, a push
of a tag `v*` and by hand. Its comment no longer says that `release` runs
it.

`cliff.toml` keeps `[changelog]` and `[git]`, `exclude_paths` and
`tag_pattern` among them. It names no `output`, so Boomdrive takes no
release commit, and holds no `[bump]`, since timber's version rule gives
the bump. The later change's `[version]` carries what `[bump]` said:
`features_always_bump_minor = true`, `breaking_always_bump_major = false`
and `v0.1.0` first. The body keeps the groups and `Moving a host`. In
place of the table it ends with `### Tools` and one line: each tool of the
set, its version in the set and its least version are in `versions.json`,
beside `install.sh`. `exclude_paths` keeps the site's commits out of the
notes. Whether such a commit makes a version is the later change's, by
its component's paths.

`release-preview` runs `git-cliff --unreleased` and prints notes headed
`Unreleased`. The shell drops `setVersions` and
`BOOMDRIVE_SET_VERSIONS`. It keeps git-cliff and convco, which
`root:releases` and `root:commits` run, and jq, which
`check-toolchain.sh` reads.

`check-releases.sh` keeps its scratch repositories and runs `git cliff
--unreleased --tag <tag>` under the tree's `cliff.toml` for each scenario
of the notes. It runs `check-commits.sh` for each scenario of
`root:commits`, `release-preview` for its own, and `check-versions.sh` on
a scratch copy of the files it reads, with each break that the
requirements of `releases` plant. `root:releases`'s inputs are the files
it runs and reads.

### 8. The pages say how Boomdrive is versioned

`README.md` and `CLAUDE.md` lose the release commit, `0.0.0`,
`set-version.sh`, `release.sh` and the workflow `release`. They say that
timber's publish names and tags each version from the Conventional
Commits, that the tree names none, that `release-preview` shows the notes
since the newest tag, that `install.sh` adds the tag that GitHub marks
latest or the one `--version` names, and that a flake that pins the set
fills `services.boomdrive.version` with `lib.pinnedTag`.

`releases`' Purpose is changed in the spec file, the one change made
outside a delta, since a delta cannot carry an existing spec's Purpose
(as `the-runner-relays-a-terminal-only-through-flume` did). Its words:

> Boomdrive's notes and the tree's checks of its version. timber's
> publish names and tags each version of the set from the Conventional
> Commits since the newest tag, and the tree names none. It covers the
> notes that git-cliff makes under `cliff.toml`, `release-preview`, the
> check that every commit since the newest tag is conventional, and the
> check that no file of the tree names a version and no workflow makes a
> release (core.48; record 0024).

### 9. The decision is proposed to Boom

This design's decisions are proposed as one claim,
`boomdrive-names-no-version-in-its-tree-and-takes-no-release-commit`, in
the form of timber's claim of the same kind. Its sources are the claims
above.

## Risks / Trade-offs

- [crew's flake fills no tag until crew's change lands] → A crew host's
  Flume gets no `[set]`, and Machines shows flume's version alone, as on a
  Mac that the install set up. The set does not take the new option into
  a release until the later change. The planner queues crew's change.
- [the set's newest tags name release commits off `main`] → timber's
  version rule reads the release tags that the landed commit reaches, and
  `main` reaches no release commit. timber's first publish of the set may
  find no last tag. The later change settles where it starts, before it
  publishes.
- [a tag that a workflow's own token pushes starts no workflow] → `cache`
  ran because `release` asked for it. The later change asks for it after
  each publish.
- [an older release's address now gives the latest] →
  `releases/download/v<version>/install.sh` of a release after this
  change adds the latest tag unless given `--version`. The README says
  so.
- [Flume of no version on `--version`] → The runner holds a launch where
  `flume --version` names a Flume older than its least, or none. A Flume
  of timber's publish prints its revision, so the runner would hold every
  launch. This change moves no pin, so no host meets it. The change that
  moves Flume's pin reads Flume's version from its package.
- [a bolt that cannot land alone] → Until the later change lands, the bolt
  makes no release and stays off `main`.

## Migration Plan

Nothing reaches a host from this change alone. The bolt
`the-set-is-released-by-timbers-publish` lands on `main` with the later
change, and the first release of timber's publish follows. A host takes
it by its pin, as before. A host's own flake that pins the set adds the
line `services.boomdrive.version` to give Flume its `[set]`. To roll it
back, revert the bolt's landing.
