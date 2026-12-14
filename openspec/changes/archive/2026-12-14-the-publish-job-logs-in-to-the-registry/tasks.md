# Tasks

One agent works these in order. Each comment says its point or names the
claims it rests on (`a-code-comment-says-its-point-or-names-a-claim`).
No commit of the change carries a `Host-move` footer: no host takes a
step by hand.

## 1. The registry's login

- [x] 1.1 The job `publish` of `.github/workflows/publish.yml` is granted
  `packages: write`, beside `contents: write` and `id-token: write`, and
  logs in to `ghcr.io` with its own `GITHUB_TOKEN` in a step `login`
  before the step `publish`, where the head carries sluice's trailer. Its
  comments cite the claim of each place the job reaches. True when
  `nix/tests/publish.nix` holds the scenarios of the requirements `Main's
  publish job publishes and follows each landing` and `Main's publish job
  reaches GitHub's registry by its own token`, and
  `sluice exec main -- moon run nix:test` passes.
