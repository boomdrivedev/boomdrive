# service-modules

## ADDED Requirements

### Requirement: A drive's cloud id is written to the runner's file where the host sets it

`services.boomdrive.accounts.<account>.drives.<drive>.cloud_id` SHALL be written as the drive's `cloud_id` in the runner's file where the host sets it, and SHALL be absent from the drive's table where it is unset. A `cloud_id` that is not a string, or is empty, SHALL fail evaluation (`a-launch-goes-to-the-cloud-drive-its-repositorys-drive-names`).

#### Scenario: A drive with its cloud id beside a drive with none

- **WHEN** `accounts` names the account `own`, whose drive `home` keeps the owner `agentplot`'s `flume` and sets `cloud_id = "drv-a"`, and whose drive `garden` keeps the owner `example`'s `crew` and sets no `cloud_id`
- **THEN** the file is `nix/tests/files/cloud.toml`, byte for byte: `[accounts.own.drives.home]` holds `cloud_id = "drv-a"` and its repositories, and `[accounts.own.drives.garden]` holds its repositories alone

#### Scenario: A cloud id of nothing

- **WHEN** the drive `home` of the account `own` sets `cloud_id = ""`
- **THEN** evaluation fails, and no file is rendered

#### Scenario: The runner reads the cloud id

- **WHEN** the runner reads `nix/tests/files/cloud.toml`
- **THEN** it reads it, refusing no key, with the drive `home` naming the cloud drive `drv-a` and the drive `garden` naming none
