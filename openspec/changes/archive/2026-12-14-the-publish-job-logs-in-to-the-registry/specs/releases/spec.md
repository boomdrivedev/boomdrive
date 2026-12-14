## MODIFIED Requirements

### Requirement: Main's publish job publishes and follows each landing

On each push to `main` whose head carries a `Sluice-Tested` trailer, the job `publish` of `.github/workflows/publish.yml` SHALL run the flake's own `timber publish` on the pushed commit, and then `timber follow` with the version that the publish named. Where the head carries no such trailer, it SHALL publish nothing. It SHALL be the only job granted `id-token: write`, and its runs SHALL go one at a time, none cancelled (`mains-ci-job-runs-timber-follow-after-its-publish`).

#### Scenario: The publish job

- **WHEN** the nix project's test reads `.github/workflows/publish.yml`
- **THEN** it runs on a push to `main` alone, and its job `publish` reads the head's `Sluice-Tested` trailer, runs `timber publish "$GITHUB_SHA"` and after it `timber follow`, is granted `contents: write`, `id-token: write` and `packages: write`, and is in a concurrency group with `cancel-in-progress: false`

#### Scenario: A second job with the identity token

- **WHEN** the nix project's test reads `.github/workflows/publish.yml`
- **THEN** no job but `publish` is granted `id-token: write`

## ADDED Requirements

### Requirement: Main's publish job reaches GitHub's registry by its own token

The job `publish` SHALL be the only job granted `packages: write`. Before the publish, it SHALL log in to `ghcr.io` by `docker login` with its own `GITHUB_TOKEN`, which timber's registry profile reads from Docker's configuration at use, since its forge identity token reaches the drive's timber store alone (`timber-keeps-no-credential@450181b543cb`; `a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity@d49745a67d91`).

#### Scenario: The registry's login

- **WHEN** the nix project's test reads `.github/workflows/publish.yml`
- **THEN** the job `publish` has a step `login`, before its step `publish`, that runs only where the head carries the trailer, is given `GITHUB_TOKEN` from `github.token`, and runs `docker login ghcr.io --username "$GITHUB_ACTOR" --password-stdin` with that token on standard input, and no job but `publish` is granted `packages: write`
