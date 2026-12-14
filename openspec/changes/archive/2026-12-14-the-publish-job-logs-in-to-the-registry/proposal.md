# Proposal

## Why

The job `publish` of `.github/workflows/publish.yml` ran timber's
publish, and timber refused it: run 49381713907, at `main` 99b0a835,
answered from the store's source, the profile `OCI registry
ghcr.io/boomdrivedev/timber`, in the registry's words,
`{"errors":[{"code":"DENIED","message":"requested access to the resource
is denied"}]}`. The job had `contents: write` and `id-token: write`, and
logged in to no registry.

The trade of the job's forge identity token gives a sync token for the
drive's timber store in the cloud, where the records go, and no
credential for GitHub's registry, where the bytes go
(`a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity@d49745a67d91`).
timber keeps no credential: it reads the host's or the environment's at
use (`timber-keeps-no-credential@450181b543cb`). Its registry profile at
v0.16.0, the pin of `flake.lock`, reads the credential for the
registry's host from Docker's configuration, `$DOCKER_CONFIG/config.json`
or `~/.docker/config.json`, by the `docker_credential` crate, and asks
for `pull,push` for each write
(`the-registry-store-on-githubs-registry-asks-to-pull-and-push@90dc0c3ae2dd`).
So the job reaches the registry by its own `GITHUB_TOKEN`, which GitHub
makes for the job and ends with it.

## What Changes

- **The job `publish` is granted `packages: write`,** beside
  `contents: write` and `id-token: write`. No other job is.
- **The job logs in to `ghcr.io` before the publish,** in a step `login`
  that runs only where the head carries sluice's trailer:
  `docker login ghcr.io --username "$GITHUB_ACTOR" --password-stdin`,
  with the job's `GITHUB_TOKEN` on standard input. docker writes it under
  `auths` in `~/.docker/config.json`, where timber's registry profile
  reads it.
- The trade for the drive's timber store is unchanged, and the
  workflow's comments cite the claim of each place the job reaches.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `releases`: main's publish job is granted `packages: write`, and a new
  requirement has it log in to GitHub's registry with its own
  `GITHUB_TOKEN` before the publish.

## Impact

- Files: `.github/workflows/publish.yml` and `nix/tests/publish.nix`.
- The first publish creates the registry's packages under the
  organization `boomdrivedev`, as the store's root and the repository
  name them: `timber/boomdrivedev/boomdrive`, the repository's own, and
  `timber/boomdrivedev/boomdrive/flake`, the component's.
- No host takes a step by hand.
