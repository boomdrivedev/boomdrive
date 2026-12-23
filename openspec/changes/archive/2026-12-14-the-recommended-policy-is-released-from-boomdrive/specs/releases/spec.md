# Spec Delta

## ADDED Requirements

### Requirement: The policy library is a component of timber's policy

`.config/timber.toml` SHALL declare the `[[component]]` `policies`, over the paths `["policies/**"]`, with the tag `prefix` `policies-v` and the one output `recommended.toml`, packed by timber's `file` projection and made by the moon task `policies:release-recommended`. So each landing that changes the library is a version of the library, tagged `policies-v<version>` (`a-policy-is-a-released-file-that-a-repository-extends@1bcc7cb6406b`).

#### Scenario: The library's component

- **WHEN** the nix project's test reads `.config/timber.toml` as TOML
- **THEN** it holds a `[[component]]` named `policies`, whose `paths` are `policies/**`, whose `prefix` is `policies-v`, whose `outputs` are `recommended.toml` and whose `projections` give `file` for it, and `[build.outputs."recommended.toml"]` gives the task `policies:release-recommended`

#### Scenario: The library under the flake's prefix

- **WHEN** a copy of the policy gives the component `policies` the prefix `v`
- **THEN** the nix project's publish case names `policies` and `prefix`

### Requirement: The library's release carries the recommended policy as it is

`policies:release-recommended` SHALL copy `policies/recommended.toml`, unchanged, to `dist/recommended.toml`, its one declared output, and read only `policies/recommended.toml`. It SHALL carry no layer's tag. So the policy that a release carries holds the bytes that `policies:typecheck` read, and names no version of the library.

#### Scenario: The task

- **WHEN** the nix project's test reads `policies/moon.yml`
- **THEN** the task `release-recommended` copies `policies/recommended.toml` to `dist/recommended.toml`, declares `/dist/recommended.toml` as its one output and `/policies/recommended.toml` as its one input, and carries no layer's tag

### Requirement: A library version's notes hold the groups alone

`git cliff --unreleased --tag policies-v<version>`, under `cliff.toml`, SHALL print git-cliff's groups of the commits, headed by the tag, as for a version of the flake, and SHALL hold no section `Moving a host` and no section `Tools`, which are the flake's.

#### Scenario: A library version's notes

- **WHEN** the newest release tag is `v0.1.0`, followed by `feat(policies): a gate`, and `git cliff --unreleased --tag policies-v0.2.0` runs under `cliff.toml`
- **THEN** the notes are headed `policies-v0.2.0`, hold `**policies**: A gate` under Features, and hold no section `Moving a host` and no section `Tools`

## MODIFIED Requirements

### Requirement: The notes name each step a host takes by hand

After git-cliff's groups, the notes that `git cliff` makes under `cliff.toml` for a version of the flake, whose tag opens `v`, SHALL hold a section `Moving a host`. It holds one line for each footer `Host-move` of a commit in the release, whatever the case of the footer's name, in the commits' order. Each line gives the footer's words and a link to its commit. Where no commit of the release has the footer, the section SHALL hold one line that says a host takes no step by hand.

#### Scenario: Two steps

- **WHEN** the newest release tag is `v0.1.0`, followed by `fix(nix): the set takes Flume v0.39.0` with the footer `Host-move: Run flume host attach again.` and by `feat: a feature` with the footer `host-move: Remove the old socket.`, and `git cliff --unreleased --tag v0.2.0` runs under `cliff.toml`
- **THEN** the section `Moving a host` follows the groups, and holds `Run flume host attach again.` and then `Remove the old socket.`, each with a link to its commit

#### Scenario: No step

- **WHEN** the newest release tag is `v0.1.0`, followed only by `fix(nix): a fix` with no `Host-move` footer, and `git cliff --unreleased --tag v0.1.1` runs under `cliff.toml`
- **THEN** the section `Moving a host` holds one line, which says that a host takes no step by hand

### Requirement: The notes name versions.json

After the section `Moving a host`, the notes of a version of the flake SHALL hold a section `Tools` of one line, which says that each tool of the set, its version in the set and the SemVer range of its versions that the set runs with are in `versions.json`, beside `install.sh` (`each-release-names-each-tools-version-range@d6e9b494e965`). The notes SHALL hold no table of the tools.

#### Scenario: The tools of a release

- **WHEN** the newest release tag is `v0.1.0`, followed by `fix(nix): a fix`, and `git cliff --unreleased --tag v0.1.1` runs under `cliff.toml`
- **THEN** the section `Tools` follows `Moving a host`, holds one line that names `versions.json` and `install.sh`, and holds no table

### Requirement: The flake is one component of timber's policy

`.config/timber.toml` SHALL declare the `[[component]]` `flake`, with the outputs `install.sh` and `versions.json` and the tag `prefix` `v`, and beside it the library's, `policies`, and no other. timber's publish SHALL name each version of the flake from this component, from the commits since its newest release tag that touch its paths (`boomdrives-version-is-git-cliffs-from-its-conventional-commits`).

#### Scenario: The component

- **WHEN** the nix project's test reads `.config/timber.toml` as TOML
- **THEN** it holds the `[[component]]` named `flake`, whose `outputs` are `install.sh` and `versions.json` and whose `prefix` is `v`, and beside it only the `[[component]]` named `policies`

#### Scenario: A second component

- **WHEN** a copy of the policy also declares a `[[component]]` named `runner`, beside `flake` and `policies`
- **THEN** the nix project's publish case names `runner`

#### Scenario: A component with no versions.json

- **WHEN** a copy of the policy gives the component `flake` the outputs `["install.sh"]`
- **THEN** the nix project's publish case names `outputs` and `versions.json`

### Requirement: The component's paths are every path but the site's

The flake's paths SHALL hold every tracked file but the site's, under `site/` and `site-address/` and `.github/workflows/pages.yml`, and the library's, under `policies/`. The library's paths SHALL hold the files under `policies/`, and `cliff.toml`'s `exclude_paths` the site's. Each tracked file SHALL be held by exactly one of the three, and `root:component` SHALL fail naming each file that none or two hold.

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

#### Scenario: The library in the flake

- **WHEN** `check-component.sh` runs on a copy of the tree whose component `flake`'s paths also hold `policies/**`
- **THEN** it fails, naming a file under `policies/`

#### Scenario: The library with no paths of its own

- **WHEN** `check-component.sh` runs on a copy of the tree whose `.config/timber.toml` declares no component `policies`
- **THEN** it fails, naming a file under `policies/`

### Requirement: Main's publish job publishes and follows each landing

On each push to `main` whose head carries a `Sluice-Tested` trailer, the job `publish` SHALL run the flake's own `timber publish` on the pushed commit, then `timber follow --component <name>` with each version the publish named, of `flake` and of `policies`. With no such trailer, it SHALL publish nothing. It SHALL be the only job granted `id-token: write`, and its runs SHALL go one at a time, none cancelled (`mains-ci-job-runs-timber-follow-after-its-publish`).

#### Scenario: The publish job

- **WHEN** the nix project's test reads `.github/workflows/publish.yml`
- **THEN** it runs on a push to `main` alone, and its job `publish` reads the head's `Sluice-Tested` trailer, runs `timber publish "$GITHUB_SHA"` and after it `timber follow --component flake` and `timber follow --component policies`, each with the version the publish named of its component, is granted `contents: write` and `id-token: write`, and is in a concurrency group with `cancel-in-progress: false`

#### Scenario: A second job with the identity token

- **WHEN** the nix project's test reads `.github/workflows/publish.yml`
- **THEN** no job but `publish` is granted `id-token: write`

#### Scenario: A follow that names no component

- **WHEN** a copy of the workflow runs `timber follow "$version"` with no `--component`
- **THEN** the nix project's publish case names `timber follow` and `--component`

### Requirement: The publish caches each release

Where timber's publish names a release of the flake, a version with no prerelease part, the workflow `publish` SHALL call the workflow `cache` with the release's tag, `v<version>`, once the job `publish` has ended. It SHALL not call it where the publish names a prerelease, a version of the library alone or no version (`the-set-reaches-a-host-from-the-familys-cache`).

#### Scenario: The call

- **WHEN** the nix project's test reads `.github/workflows/publish.yml`
- **THEN** its job `cache` needs `publish`, runs only where `publish` gives a tag, uses `./.github/workflows/cache.yml` and gives it that tag

#### Scenario: A prerelease

- **WHEN** the nix project's test reads the step of the job `publish` that gives the tag
- **THEN** it gives no tag for a version that holds a `-`

#### Scenario: The flake's version alone

- **WHEN** the nix project's test reads the step of the job `publish` that gives the tag
- **THEN** the version it gives the tag of is the one the publish named of the component `flake`, selected by the component's name, never the first component's
