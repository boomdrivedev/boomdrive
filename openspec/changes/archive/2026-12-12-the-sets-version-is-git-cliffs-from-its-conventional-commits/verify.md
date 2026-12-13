# Verify

The verify stage's report on `change/the-sets-version-is-git-cliffs-from-its-conventional-commits`
at `f2c9c4f9`, against `bolt/the-set-is-released-by-timbers-publish`.

## The checks

`sluice exec bolt/the-set-is-released-by-timbers-publish`, with no
command, run once: exit 0, `passed: 25 tasks (16 replayed)`, results
recorded for `f2c9c4f`. These are the bolt's required tasks, the ones
tagged `check-static`, for the projects that the head affects: `root`,
`boomdrive`, `boomdrive-control`, `nix`, `site` and `site-address`
among them. `root:commits` is now one of these tasks. The run's last
lines:

```
Tasks: 27 completed (17 cached)
replayed with no result sluice recorded: nix:lint; running them again
▮▮▮▮ nix:lint (146ms, 901d28bd)
passed: 25 tasks (16 replayed)
recorded 9 results under their keys for f2c9c4f
[exited with code 0]
```

The tasks name further checks in `check-fast`: `nix:test`,
`root:component`, `root:releases`, `root:versions` and the rules test.
No gate runs these, and this stage ran no wider suite. They are judged
below from the code that they read and run.

## OpenSpec

- `openspec instructions apply --change the-sets-version-is-git-cliffs-from-its-conventional-commits --json`:
  `state: all_done`, 11 of 11 tasks done.
- `openspec validate the-sets-version-is-git-cliffs-from-its-conventional-commits --strict`:
  `Change 'the-sets-version-is-git-cliffs-from-its-conventional-commits' is valid`.

## The specs against the work

### releases

- **The flake is one component of timber's policy.** `.config/timber.toml`
  declares one `[[component]]` `flake`, with `outputs = []` and
  `prefix = "v"`. `nix/tests/publish.nix` has two cases. `The component`
  runs `findings` on the tree's policy. `A second component` plants
  `runner` and requires a finding that names `runner`. Met.
- **The component's paths are every path but the site's.** The paths
  list each top-level entry that git tracks. The three that they leave
  out are `site`, `site-address` and `.github/workflows/pages.yml`, and
  `cliff.toml`'s `exclude_paths` leaves out the same three.
  `check-component.sh` fails for each tracked file that both hold or
  that neither holds, and names the file. `check-releases.sh` makes a
  scratch repository that holds an empty file for each tracked path,
  and runs the four scenarios on it: the tree, `notes.txt`, `site/**`
  added to the paths, and `.github/workflows/audit.yml`. `root:component`
  is tagged `check-fast`, with `cache: false`. Met.
- **timber's policy keeps the flake's bump.** `[version]` gives
  `features_always_bump_minor = true` and
  `breaking_always_bump_major = false`, and `cliff.toml` holds no
  `[bump]`. Case `The bump` checks the tree's policy. Case
  `A breaking change that makes 1.0.0` requires a finding that names
  `breaking_always_bump_major`. Met.
- **A version of the flake counts on main's provenance.**
  `[signers.main]` names `publish.yml@refs/heads/main` with the kinds
  `provenance` and `promotion`. `[acceptance]` requires a provenance
  that `main` signed, and nothing else. Cases
  `The signer and the acceptance` and `A signer of another workflow`
  check these. Met.
- **Main's publish job publishes and follows each landing.**
  `.github/workflows/publish.yml` runs on a push to `main` and on no
  other event. Its job `publish` reads the head's `Sluice-Tested`
  trailer, and the publish step runs only where that trailer is found.
  The step runs `nix run .#timber -- publish "$GITHUB_SHA" --json`, and
  then `timber follow "$version"`. The job is granted `contents: write`
  and `id-token: write`, and it is in the concurrency group
  `timber-publish` with `cancel-in-progress: false`. The workflow's
  top-level permissions are `contents: read`, and the job `cache` is
  granted `contents: read` alone. Cases `The publish job` and
  `A second job with the identity token` check this. Met.
- **The publish caches each release.** The job `cache` has
  `needs: publish` and runs only where `needs.publish.outputs.tag != ''`.
  It uses `./.github/workflows/cache.yml` with
  `tag: ${{ needs.publish.outputs.tag }}`. The step's `case` writes
  `tag=v$version` to `$GITHUB_OUTPUT` only for a version that holds no
  `-`. Cases `The call` and `A prerelease` check this. Met.
- **Boomdrive makes no version, tag or release of its own** (modified).
  `publish.yml` runs no `git commit`, `git tag`, `git push` or
  `gh release`. `check-versions.sh` keeps its checks, and its opening
  comment and the line that it prints on a pass now name the workflow
  `publish`. Met.

### merge-gate

- **The static tasks are each project's format, lint and type check**
  (modified). `root:commits` is tagged `[check-fast, check-static]`.
  `the_static_checks_are_each_projects_format_lint_and_type_check` in
  `crates/boomdrive/tests/rules.rs` lists `root:commits`. The
  `Add a feature` case in `check-releases.sh` holds the scenario of an
  unconventional commit. The comment in `.config/sluice.toml` names
  `root:commits` among the required tasks. Met.

### binary-cache

- **The workflow builds and pushes every package of every system**
  (modified). The triggers of `cache.yml` are `workflow_call`, which
  takes one input `tag` (`required: true`, `type: string`), and
  `workflow_dispatch`. It has no `push` trigger. The checkout of both
  jobs takes `ref: ${{ inputs.tag || github.ref }}`, and the
  concurrency group is `cache-${{ inputs.tag || github.ref }}`. The
  jobs ask for no permissions above the caller's `contents: read`. The
  build job reads the `cachix` environment's secret as it did before,
  under the caller's ref, `main`. In `nix/tests/workflow.nix`, the cases
  `A branch's push` and `A tag's push` check this. Met.

## The rest

- The words (task 6): the README's paragraph on releases and the
  paragraphs of `CLAUDE.md` on versions, on `cache.yml`, on the
  projects and on the layers say what the decisions say.
  `git grep -n -e 'at a push of its tag' -e 'a push of a tag' -- README.md CLAUDE.md .github`
  finds nothing.
- The claim (task 7): `boom show the-flake-is-one-component-that-mains-publish-job-versions`
  gives `361084e48458`, proposed, which amends `0e56d059bdad`. Its
  decision names each part that groups 1 to 6 built, and the bridge of
  the Migration Plan. It waits for the person to accept it.
- The workflow follow-up stays with ops and the person, as `tasks.md`
  says. Ops registers the repository with the drive and sets
  `TIMBER_DRIVE` and `TIMBER_REGISTRY`. After the bolt lands, `main`
  takes the merge `-s ours` of the newest release tag.

## Outcome

The checks pass, OpenSpec validates the change, and the work meets
every requirement and scenario of its specs. The change is ready to
archive.
