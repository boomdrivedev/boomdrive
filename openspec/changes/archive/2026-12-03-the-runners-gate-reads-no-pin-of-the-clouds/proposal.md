# Proposal

## Why

The gate's check `boomdrive-hosted:cloud-protocol` reads `workers/control-plane/runner-protocol/pin.json` from boomdrive-cloud's `main`. On 2026-12-03, boomdrive-cloud's `main` removed that pin on purpose, with the runner protocol's copies, checks and generator (its change `the-cloud-drops-the-runners-path`, commit 7750e567), because a host has no runner (`a-host-has-no-runner`). Since then the check fails on every candidate of `main`, naming a pin that no longer exists: submissions #291 and #293 failed on it.

The claims the check held boomdrive to no longer stand. `the-cloud-leads-the-runners-protocol` is superseded by `the-cloud-leads-each-stores-schema`, and `the-runner-and-the-cloud-share-a-protocol-version` has no accepted version. No standing claim asks boomdrive's gate to read the cloud's pin.

## What Changes

- **The gate reads no pin of the cloud's.** The task `boomdrive-hosted:cloud-protocol`, its script `check-cloud-protocol.sh`, and the task `boomdrive-hosted:cloud-protocol-checks` with its script `test-cloud-protocol.sh` go.
- **The protocol's README names no pin.** It no longer says the gate reads the cloud's pin, or that the cloud's `main` speaks version 7.
- **`.config/sluice.toml` names no check that reaches past the host.** The network stays open to the checks.

The runner's protocol, `spoken.json` and the crate's own tests of them stay. Removing the runner itself, as `a-host-has-no-runner` says, is a change of its own.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `runner-protocol`: the gate no longer refuses a runner that offers a version the cloud's `main` does not speak.

## Impact

- `crates/boomdrive-hosted`: `check-cloud-protocol.sh` and `test-cloud-protocol.sh` deleted; `moon.yml` loses `cloud-protocol` and `cloud-protocol-checks`; `protocol/README.md` loses the pin's lines.
- `.config/sluice.toml`: the executor's comment.
- No host changes. A runner already released keeps speaking its version.
