## MODIFIED Requirements

### Requirement: Main's publish job publishes and follows each landing

On each push to `main`, the job `publish` SHALL run the flake's own `timber publish` on the pushed commit, then `timber follow --component <name>` with each version the publish named, of `flake` and of `policies`. It SHALL be the only job granted `id-token: write`, and its runs SHALL go one at a time, none cancelled (`mains-ci-job-runs-timber-follow-after-its-publish`).

#### Scenario: The publish job

- **WHEN** the nix project's test reads `.github/workflows/publish.yml`
- **THEN** it runs on a push to `main` alone, and its job `publish` reads no trailer of the head, runs no step under an `if`, runs `timber publish "$GITHUB_SHA"` and after it `timber follow --component flake` and `timber follow --component policies`, each with the version the publish named of its component, is granted `contents: write`, `id-token: write` and `packages: write`, and is in a concurrency group with `cancel-in-progress: false`

#### Scenario: A second job with the identity token

- **WHEN** the nix project's test reads `.github/workflows/publish.yml`
- **THEN** no job but `publish` is granted `id-token: write`

#### Scenario: A follow that names no component

- **WHEN** a copy of the workflow runs `timber follow "$version"` with no `--component`
- **THEN** the nix project's publish case names `timber follow` and `--component`

### Requirement: The publish caches each release

Where timber's publish names a release of the flake, a version with no prerelease part, the workflow `publish` SHALL call the workflow `cache` with the release's tag, `v<version>`, once the job `publish` has passed. It SHALL not call it where the publish names a prerelease, a version of the library alone or no version, or where timber refused the publish (`the-set-reaches-a-host-from-the-familys-cache`).

#### Scenario: The call

- **WHEN** the nix project's test reads `.github/workflows/publish.yml`
- **THEN** its job `cache` needs `publish`, runs only where `publish` gives a tag, names no status function in its `if`, so GitHub skips it where `publish` failed, uses `./.github/workflows/cache.yml` and gives it that tag

#### Scenario: A prerelease

- **WHEN** the nix project's test reads the step of the job `publish` that gives the tag
- **THEN** it gives no tag for a version that holds a `-`

#### Scenario: The flake's version alone

- **WHEN** the nix project's test reads the step of the job `publish` that gives the tag
- **THEN** the version it gives the tag of is the one the publish named of the component `flake`, selected by the component's name, never the first component's

### Requirement: Main's publish job reaches GitHub's registry by its own token

The job `publish` SHALL be the only job granted `packages: write`. Before the publish, it SHALL log in to `ghcr.io` by `docker login` with its own `GITHUB_TOKEN`, which timber's registry profile reads from Docker's configuration at use, since its forge identity token reaches the drive's timber store alone (`timber-keeps-no-credential@450181b543cb`; `a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity@d49745a67d91`).

#### Scenario: The registry's login

- **WHEN** the nix project's test reads `.github/workflows/publish.yml`
- **THEN** the job `publish` has a step `login`, before its step `publish`, that runs at each push, is given `GITHUB_TOKEN` from `github.token`, and runs `docker login ghcr.io --username "$GITHUB_ACTOR" --password-stdin` with that token on standard input, and no job but `publish` is granted `packages: write`

## ADDED Requirements

### Requirement: timber judges whether sluice landed the head

The job `publish` SHALL read no trailer of the head, `Sluice-Tested` among them, and run no step under an `if`: timber's publish refuses a head that sluice did not land, and a landing beside the chain is a landing. Where it refuses, the step `publish` SHALL end the job with timber's answer and exit code, before any follow (`publish-refuses-a-revision-that-has-not-landed`; `a-landing-beside-names-its-own-verdict-passed-with-nothing-run`).

#### Scenario: A publish job that reads sluice's trailer

- **WHEN** a copy of the job `publish` has a step that reads the head's `Sluice-Tested` trailer
- **THEN** the nix project's publish case names `Sluice-Tested`

#### Scenario: A publish step under an if

- **WHEN** a copy of the job `publish` runs its step `publish` under an `if`
- **THEN** the nix project's publish case names `if:`

#### Scenario: A publish that fails

- **WHEN** the nix project's test reads the step `publish`
- **THEN** where `timber publish` exits other than 0, its refusal of a head that did not land among them, the step prints the JSON answer timber wrote and ends with timber's exit code, and runs nothing after it
