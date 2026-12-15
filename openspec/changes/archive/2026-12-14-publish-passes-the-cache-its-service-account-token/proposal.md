# Proposal

## Why

The workflow `cache`, which the workflow `publish` calls with each
release's tag, failed on every system with `OP_SERVICE_ACCOUNT_TOKEN is
not set in the cachix environment`: for v0.58.0 (run 49404868925, the
push of 0d4ea3c1, #96) and for v0.58.1 (the push of 87f7f04a, #98). So
no release since v0.57.1 has reached the family's cache
(`the-set-reaches-a-host-from-the-familys-cache@d46c67443ada`), and a
host that switches to v0.58.1 builds every package from source.

The secret exists: the environment `cachix` has held
`OP_SERVICE_ACCOUNT_TOKEN` since 2026-11-06, and every run of `cache` by
hand passed. The cause is the call. The job `cache` of `publish.yml`
passes no secrets, and GitHub's page on reusing workflows, in "Using
inputs and secrets in a reusable workflow", says: "The caller workflow
must still pass the secret. Use `secrets: inherit` or pass the secret by
name", and "If the caller workflow doesn't pass an environment secret,
the secret resolves to an empty string in the reusable workflow." The
called job's `environment: cachix` does not pass it by itself.

## What Changes

- **`publish` passes the service account's token by name.** Its job
  `cache` gives the workflow `cache`
  `OP_SERVICE_ACCOUNT_TOKEN: ${{ secrets.OP_SERVICE_ACCOUNT_TOKEN }}`
  under `secrets`, and no other secret: `secrets: inherit` would give the
  called workflow every secret the repository holds. The calling job
  names no environment, which GitHub does not allow a calling job; the
  called job `build` names `cachix` and takes the value from it.
- **`cache` declares the token as its one required secret.**
  `on.workflow_call.secrets` declares `OP_SERVICE_ACCOUNT_TOKEN` with
  `required: true`, so GitHub refuses a call that does not pass it, and
  actionlint fails such a caller in the gate. A run by hand,
  `workflow_dispatch`, reads the token from the environment `cachix` as
  it does today.
- The workflows' comments say where the token comes from, and
  `nix/tests/workflow.nix` and `nix/tests/publish.nix` hold the
  declaration and the call.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `binary-cache`: a new requirement, `A caller passes the service
  account's token`, has the workflow `cache` declare that token as the
  one required secret of its `workflow_call`.
- `releases`: a new requirement, `The publish passes the cache its
  service account's token by name`, has the workflow `publish` pass that
  token to `cache` by name, and no other secret.

## Impact

- Files: `.github/workflows/publish.yml`, `.github/workflows/cache.yml`,
  `nix/tests/workflow.nix` and `nix/tests/publish.nix`.
- The next release that `publish` names reaches the family's cache. No
  host takes a step by hand, and no commit of the change carries a
  `Host-move` footer.
- Out of scope: pushing v0.58.0 or v0.58.1 to the cache, a run of
  `cache` by hand, which is the person's call.
