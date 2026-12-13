# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its specs. Each command runs from the place's root as the
task writes it. A script that runs git does so in a scratch folder under
`${SLUICE_TMP:-${TMPDIR:-/tmp}}`, with no configuration of the host's git,
as `check-releases.sh` does. Each comment says its point or names the
claims it rests on, by the names design.md gives
(`a-code-comment-says-its-point-or-names-a-claim`). A file modeled on
crew's names crew's file and commit, `a16ae388`.

## 1. The flake is one component of timber's policy

- [x] 1.1 `.config/timber.toml` declares, above the installation it holds,
  the `[[component]]` `flake` of design decision 1, with its paths exactly
  as the decision lists them, the `[version]` of decision 2, and the
  `[signers.main]` and `[acceptance]` of decision 3. The header comment
  says that timber's publish names, tags and records each version of the
  flake from this policy, and each table's comment says its point, naming
  `boomdrives-version-is-git-cliffs-from-its-conventional-commits`,
  `timber-signs-in-a-ci-job-by-its-workflow-identity` and
  `the-flakes-github-release-follows-its-stable` where they bind it. A new
  `nix/tests/publish.nix`, listed in `nix/tests/default.nix`, gives a
  function `findings` that takes a policy and gives one line for each
  break of the releases requirements `The flake is one component of
  timber's policy`, `timber's policy keeps the flake's bump` and `A version
  of the flake counts on main's provenance`, each naming its table or key,
  as `nix/tests/channels.nix` does. Its cases run `findings` on the tree's
  policy, read with `builtins.fromTOML`, and on the copies that each
  scenario of those requirements plants. True when
  `sluice exec main -- moon run nix:test` passes, its channels cases among
  them.

## 2. The component and the notes leave out the same paths

- [x] 2.1 A new `check-component.sh [<root>]` checks what design decision 1
  says, its opening comment saying its point and naming
  `boomdrives-version-is-git-cliffs-from-its-conventional-commits`.
  `moon.yml` gives the task `root:component`, `sh check-component.sh`,
  tagged `check-fast`, with `runFromWorkspaceRoot: true` and
  `cache: false`, and a comment that says what it holds and why it reads
  the tracked tree. True when
  `sluice exec main -- moon run root:component` passes.
- [x] 2.2 `check-releases.sh` holds each scenario of the releases
  requirement `The component's paths are every path but the site's`. For
  each, it makes a scratch git repository that tracks an empty file at
  each path that `git ls-files` lists in the tree, with the tree's
  `.config/timber.toml` and `cliff.toml`, plants the scenario's break, and
  runs `check-component.sh` on it, requiring the failure and the file it
  names. `root:releases` takes `/check-component.sh` and
  `/.config/timber.toml` among its inputs, and its comment in `moon.yml`
  says that it proves the component's paths. True when
  `sluice exec main -- moon run root:releases` passes.
- [x] 2.3 `cliff.toml`'s comments name the component `flake`'s paths in
  `.config/timber.toml`, which leave out what `exclude_paths` leaves out,
  and `root:component`, which holds both to the tree, and say that
  timber's `[version]` holds the bump that git-cliff makes the version
  with (design decision 7). Its keys do not change. True when
  `sluice exec main -- moon run root:versions` passes and
  `devenv shell -- release-preview` prints notes headed `Unreleased`.

## 3. Main's publish job publishes and follows each landing

- [ ] 3.1 A new `.github/workflows/publish.yml` is the workflow of design
  decision 4, laid out as yamlfmt lays it out, its actions pinned by commit
  as `cache.yml`'s are, its opening comment saying what it runs and why
  and naming `mains-ci-job-runs-timber-follow-after-its-publish`,
  `timber-signs-in-a-ci-job-by-its-workflow-identity`,
  `a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity` and
  `the-set-reaches-a-host-from-the-familys-cache`. `nix/moon.yml`'s
  `lint` runs actionlint over `.github/workflows/publish.yml` beside
  `.github/workflows/cache.yml`, and its comment names both. True when
  `sluice exec main -- moon run nix:lint` passes and
  `sluice exec main -- moon run root:versions` passes.
- [ ] 3.2 `nix/tests/publish.nix` reads `.github/workflows/publish.yml` line
  by line, as `nix/tests/workflow.nix` reads `cache.yml`, and holds each
  scenario of the releases requirements `Main's publish job publishes and
  follows each landing` and `The publish caches each release`: the
  trigger, the job `publish`'s permissions, concurrency, trailer, publish,
  follow and the `case` that gives a tag only for a version with no `-`,
  and the job `cache`'s `needs`, `if`, `uses` and `with`. True when
  `sluice exec main -- moon run nix:test` passes.

## 4. The cache takes each release from the workflow publish

- [ ] 4.1 `.github/workflows/cache.yml` takes the triggers, the input, each
  checkout's `ref` and the concurrency group of design decision 5, and
  its opening comment says that the workflow `publish` calls it with each
  release's tag, since a tag that a job's own token pushes starts no
  workflow. `nix/tests/workflow.nix` holds each scenario of the
  binary-cache requirement `The workflow builds and pushes every package
  of every system` that this change modifies: the triggers
  `workflow_call` and `workflow_dispatch` and no `push`, the required
  string input `tag`, and each job's checkout of
  `${{ inputs.tag || github.ref }}`. True when
  `sluice exec main -- moon run nix:test` and
  `sluice exec main -- moon run nix:lint` pass.

## 5. Every branch's gate holds the commits to the convention

- [ ] 5.1 `root:commits` in `moon.yml` is tagged `check-fast` and
  `check-static`, and its comment says that every branch's gate runs it,
  as design decision 6 says. `check-commits.sh`'s opening comment says the
  same. `the_static_checks_are_each_projects_format_lint_and_type_check`
  in `crates/boomdrive/tests/rules.rs` names `root:commits` among the
  static tasks. True when
  `devenv shell -- cargo test -p boomdrive --test rules the_static_checks_are_each_projects_format_lint_and_type_check`
  passes.

## 6. The pages say how a version is made

- [ ] 6.1 `check-versions.sh`'s opening comment and its line of a pass say
  that no workflow line makes a commit, a tag or a release, and that
  timber's publish, which the workflow `publish` runs, tags each version
  (design decision 7). Its checks do not change. True when
  `sluice exec main -- moon run root:versions` passes.
- [ ] 6.2 `README.md`'s paragraph on releases says that the workflow
  `publish` runs timber's publish on each landing of `main`, that the
  component `flake` is every path but the site's, and that each release
  reaches the family's cache through the workflow `cache`, which
  `publish` calls. `CLAUDE.md`'s paragraph on Boomdrive's versions says
  the same and names `root:component`; its paragraph on `cache.yml` says
  that `publish` calls it with each release's tag, and no longer that a
  push of a tag runs it; its list of the projects says that `nix` owns
  `.github/workflows/publish.yml` too; and its table of the layers names
  the commits since the newest release tag (convco) in `check-static`,
  and the component's paths in `check-fast`. True when
  `git grep -n -e 'at a push of its tag' -e 'a push of a tag' -- README.md CLAUDE.md .github`
  finds nothing and `sluice exec main -- moon run root:format` passes.

## 7. The claim says what was built

- [ ] 7.1 The claim
  `the-flake-is-one-component-that-mains-publish-job-versions`, which the
  propose stage proposed from design.md, says what the tasks built. Where
  a task departed from design.md, a new version of the claim, proposed
  with `boom propose --amends`, says how and why. True when
  `boom show the-flake-is-one-component-that-mains-publish-job-versions`
  gives a newest version whose decision names each part that groups 1 to
  6 built.

## Workflow follow-up

- ops registers `boomdrivedev/boomdrive` with the drive and sets the
  repository's variables `TIMBER_DRIVE` and `TIMBER_REGISTRY` (design,
  Migration Plan, step 1).
- After the bolt lands, `main` takes the newest release tag's commit as a
  second parent by `git merge -s ours <tag>`, landed through sluice on the
  person's word (design, Migration Plan, step 2).
