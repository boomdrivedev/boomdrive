## ADDED Requirements

### Requirement: A caller passes the service account's token

The workflow's `workflow_call` SHALL declare `OP_SERVICE_ACCOUNT_TOKEN` as its one secret, with `required: true`, since a called workflow gets no secret that its caller does not pass, an environment's among them. Each system's build job SHALL name the environment `cachix` and take the token's value from it, whether the workflow is called or run by hand. A caller that does not pass the token SHALL fail before any job runs.

#### Scenario: The token is the call's one secret

- **WHEN** the nix project's test reads the workflow's `workflow_call`
- **THEN** its keys are `inputs` and `secrets`, its secrets are `OP_SERVICE_ACCOUNT_TOKEN` alone, with `required: true`, and the job `build` names `environment: cachix`

#### Scenario: A caller that passes no service account token

- **WHEN** a workflow calls `cache` and passes no `OP_SERVICE_ACCOUNT_TOKEN`
- **THEN** actionlint fails the caller in the gate, and GitHub refuses the call before any job of `cache` runs
