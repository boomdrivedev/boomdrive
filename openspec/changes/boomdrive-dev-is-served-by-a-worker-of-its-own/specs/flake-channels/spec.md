# Spec Delta

## MODIFIED Requirements

### Requirement: The flake's policy names none of the person's machines

The flake's policy SHALL declare no installation of the component `flake` that follows `beta`, and none that names `after`. The one installation that follows `beta` is the site's, `live`, which names no machine. The person's machines take the flake's beta through crew's beta and the repository that keeps them, which orders its own installations, so boomdrive's tree names none of them (no-private-text-or-real-host-name-in-the-repository).

#### Scenario: The flake's policy

- **WHEN** the flake's `.config/timber.toml` is read as TOML
- **THEN** `installations.site.live` alone gives `channel` `beta`, and no installation gives an `after`

#### Scenario: A host's installation

- **WHEN** a copy of the flake's policy declares `installations.flake.host-b` with `channel = "beta"` and `after = ["host-a"]`
- **THEN** the nix project's channels case names `host-b`
