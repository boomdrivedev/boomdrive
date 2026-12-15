# Tasks

One agent works these in order. Each comment says its point or names the
claims it rests on (`a-code-comment-says-its-point-or-names-a-claim`).
No commit of the change carries a `Host-move` footer: no host takes a
step by hand.

## 1. The service account's token reaches the called workflow

- [x] 1.1 `.github/workflows/cache.yml` declares `OP_SERVICE_ACCOUNT_TOKEN`
  under `on.workflow_call.secrets` with `required: true`, and its opening
  comment says that a called workflow gets no secret that its caller does
  not pass, an environment's among them, that `publish` passes it by name,
  and that a run by hand reads it from the environment `cachix`.
  `nix/tests/workflow.nix` holds the binary-cache scenario `The token is
  the call's one secret`, and its case `A tag's push` reads the inputs of
  `workflow_call` alone. True when
  `sluice exec main -- moon run nix:test` passes.
- [x] 1.2 The job `cache` of `.github/workflows/publish.yml` passes
  `OP_SERVICE_ACCOUNT_TOKEN: ${{ secrets.OP_SERVICE_ACCOUNT_TOKEN }}`
  under `secrets`, and no other secret, and its comment says why it
  passes the token by name and names no environment.
  `nix/tests/publish.nix` holds the releases scenario `The token passed
  by name`. True
  when `sluice exec main -- moon run nix:test` and
  `sluice exec main -- moon run nix:lint` pass, actionlint reading the
  call against the declaration.
