## ADDED Requirements

### Requirement: The publish passes the cache its service account's token by name

The workflow `publish`'s call of the workflow `cache` SHALL pass the service account's token, `OP_SERVICE_ACCOUNT_TOKEN`, by name, and no other secret: a called workflow gets no secret that its caller does not pass, the environment `cachix`'s among them, and `secrets: inherit` would pass every secret the repository holds (binary-cache).

#### Scenario: The token passed by name

- **WHEN** the nix project's test reads `.github/workflows/publish.yml`
- **THEN** its job `cache` passes `OP_SERVICE_ACCOUNT_TOKEN: ${{ secrets.OP_SERVICE_ACCOUNT_TOKEN }}` under `secrets`, and no other secret, and no job of the workflow passes `secrets: inherit`
