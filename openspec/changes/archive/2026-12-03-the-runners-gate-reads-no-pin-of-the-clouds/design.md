# Design

## Context

boomdrive-cloud dropped the runner's path on 2026-12-03 (`a-host-has-no-runner`), with the pin `workers/control-plane/runner-protocol/pin.json` that boomdrive's gate read. The check now fails on every candidate of `main`.

## Decisions

### Decision 1: The check and its fixture tests go, and nothing replaces them

The check enforced `the-runner-and-the-cloud-share-a-protocol-version`, which has no accepted version, under `the-cloud-leads-the-runners-protocol`, which `the-cloud-leads-each-stores-schema` supersedes. The cloud keeps no copy of the runner's protocol to compare against.

Option not taken: point the check at another file of the cloud's. The cloud speaks no runner's protocol, so no file of its states one.

### Decision 2: The sandbox keeps its network

With the check gone, no check reaches past the host but what it starts there: the flake's checks evaluate it offline, from the inputs the shell fetched. The network stays open in `.config/sluice.toml`, and its comment says so.

Option not taken: close the network with `network = false` in this change. That changes what every check may reach, and no gate run here proves each passes with it closed. It is cheap to make in a change of its own.
