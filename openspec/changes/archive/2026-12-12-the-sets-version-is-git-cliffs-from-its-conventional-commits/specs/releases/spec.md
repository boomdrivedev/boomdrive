## ADDED Requirements

### Requirement: The flake is one component of timber's policy

`.config/timber.toml` SHALL declare one `[[component]]`, named `flake`, with no `outputs` and the tag `prefix` `v`. timber's publish SHALL name each version of the flake from this component, from the commits since its newest release tag that touch its paths (`boomdrives-version-is-git-cliffs-from-its-conventional-commits`).

#### Scenario: The component

- **WHEN** the nix project's test reads `.config/timber.toml` as TOML
- **THEN** it holds one `[[component]]`, named `flake`, whose `outputs` is empty and whose `prefix` is `v`

#### Scenario: A second component

- **WHEN** a copy of the policy also declares a `[[component]]` named `runner`
- **THEN** the nix project's publish case names `runner`

### Requirement: The component's paths are every path but the site's

The paths of the component `flake` SHALL hold every file that git tracks, but those under `site/` and `site-address/` and the workflow `.github/workflows/pages.yml`, and SHALL hold none of those. `cliff.toml`'s `exclude_paths` SHALL hold exactly the files that the component leaves out. So a landing that changes only the site makes no version and is in no notes. `root:component` SHALL fail naming each file that both hold or neither holds.

#### Scenario: The tree

- **WHEN** `root:component` runs on the tree
- **THEN** it passes

#### Scenario: A file outside the component

- **WHEN** `check-component.sh` runs on a copy of the tree that tracks a new file `notes.txt` at its root, which no path of the component holds
- **THEN** it fails, naming `notes.txt`

#### Scenario: The site in the component

- **WHEN** `check-component.sh` runs on a copy of the tree whose component's paths also hold `site/**`
- **THEN** it fails, naming a file under `site/`

#### Scenario: A workflow of the runner's

- **WHEN** `check-component.sh` runs on a copy of the tree that tracks a new workflow `.github/workflows/audit.yml`, which no path of the component holds
- **THEN** it fails, naming `.github/workflows/audit.yml`

### Requirement: timber's policy keeps the flake's bump

The policy's `[version]` SHALL set `features_always_bump_minor` to true and `breaking_always_bump_major` to false, the bump that `cliff.toml`'s `[bump]` gave before timber's publish named the versions. So a feature bumps the minor version, and while the major version is 0, a breaking change bumps the minor version too. `cliff.toml` SHALL hold no `[bump]`.

#### Scenario: The bump

- **WHEN** the nix project's test reads `.config/timber.toml` as TOML
- **THEN** its `[version]` gives `features_always_bump_minor` true and `breaking_always_bump_major` false

#### Scenario: A breaking change that makes 1.0.0

- **WHEN** a copy of the policy gives `breaking_always_bump_major` true
- **THEN** the nix project's publish case names `breaking_always_bump_major`

### Requirement: A version of the flake counts on main's provenance

The policy SHALL name the signer `main`, the identity of `.github/workflows/publish.yml` on `refs/heads/main`, with the kinds `provenance` and `promotion` alone. Its `[acceptance]` SHALL require a provenance that `main` signed, and nothing else (`timber-signs-in-a-ci-job-by-its-workflow-identity`).

#### Scenario: The signer and the acceptance

- **WHEN** the nix project's test reads `.config/timber.toml` as TOML
- **THEN** `[signers.main]` gives the workflow `https://github.com/boomdrivedev/boomdrive/.github/workflows/publish.yml@refs/heads/main` and the kinds `provenance` and `promotion`, and `[acceptance]` requires the kind `provenance` signed by `main` alone

#### Scenario: A signer of another workflow

- **WHEN** a copy of the policy gives `[signers.main]` the workflow `https://github.com/boomdrivedev/boomdrive/.github/workflows/cache.yml@refs/heads/main`
- **THEN** the nix project's publish case names `signers.main`

### Requirement: Main's publish job publishes and follows each landing

On each push to `main` whose head carries a `Sluice-Tested` trailer, the job `publish` of `.github/workflows/publish.yml` SHALL run the flake's own `timber publish` on the pushed commit, and then `timber follow` with the version that the publish named. Where the head carries no such trailer, it SHALL publish nothing. It SHALL be the only job granted `id-token: write`, and its runs SHALL go one at a time, none cancelled (`mains-ci-job-runs-timber-follow-after-its-publish`).

#### Scenario: The publish job

- **WHEN** the nix project's test reads `.github/workflows/publish.yml`
- **THEN** it runs on a push to `main` alone, and its job `publish` reads the head's `Sluice-Tested` trailer, runs `timber publish "$GITHUB_SHA"` and after it `timber follow`, is granted `contents: write` and `id-token: write`, and is in a concurrency group with `cancel-in-progress: false`

#### Scenario: A second job with the identity token

- **WHEN** the nix project's test reads `.github/workflows/publish.yml`
- **THEN** no job but `publish` is granted `id-token: write`

### Requirement: The publish caches each release

Where timber's publish names a release, a version with no prerelease part, the workflow `publish` SHALL call the workflow `cache` with the release's tag, `v<version>`, once the job `publish` has ended. It SHALL not call it where the publish names a prerelease or no version (`the-set-reaches-a-host-from-the-familys-cache`).

#### Scenario: The call

- **WHEN** the nix project's test reads `.github/workflows/publish.yml`
- **THEN** its job `cache` needs `publish`, runs only where `publish` gives a tag, uses `./.github/workflows/cache.yml` and gives it that tag

#### Scenario: A prerelease

- **WHEN** the nix project's test reads the step of the job `publish` that gives the tag
- **THEN** it gives no tag for a version that holds a `-`

## MODIFIED Requirements

### Requirement: Boomdrive makes no version, tag or release of its own

No workflow line of the tree SHALL run `git commit`, `git tag`, `git push` or `gh release`. `root:versions` SHALL fail where a workflow under `.github/workflows/` runs one of them, naming the workflow and the line. Only timber's publish, which the workflow `publish` runs, SHALL name and tag a version of the set (`a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it`).

#### Scenario: The tree's workflows

- **WHEN** `root:versions` runs on the tree
- **THEN** no workflow under `.github/workflows/` makes a commit, a tag or a release, or pushes, and the tree holds no `release.sh` and no `set-version.sh`

#### Scenario: A workflow that releases

- **WHEN** `check-versions.sh` runs on a copy of the tree with a workflow `.github/workflows/release.yml` that runs `gh release create "$TAG"`
- **THEN** it fails, naming `.github/workflows/release.yml` and that line
