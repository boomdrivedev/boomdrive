# configuration

## MODIFIED Requirements

### Requirement: A drive may name its drive in the cloud

A drive MAY hold `cloud_id`, the id of its drive in the cloud as `host.toml` names it: a string that is not empty. A drive that holds no `cloud_id` SHALL name a drive in the cloud only by the link that the runner makes by its name and keeps in its own state, never in the configuration (work-into-flume). A `cloud_id` that is not a string, or is empty, SHALL be refused, naming its key by its path. Two drives MAY name one `cloud_id` (`a-launch-goes-to-the-cloud-drive-its-repositorys-drive-names`).

#### Scenario: A drive naming its cloud drive

- **WHEN** `[accounts.own.drives.home]` holds `repositories = ["agentplot/flume"]` and `cloud_id = "drv-a"`
- **THEN** it is read as the drive `home` of the account `own`, keeping `agentplot/flume` and naming the cloud drive `drv-a`

#### Scenario: A drive naming no cloud drive

- **WHEN** `[accounts.own.drives.home]` holds `repositories = ["agentplot/flume"]` alone
- **THEN** it is read with the drive `home` naming no `cloud_id`, and the runner writes nothing into the configuration's files for it

#### Scenario: A cloud id of nothing

- **WHEN** the drive `home` of the account `own` says `cloud_id = ""`, or `cloud_id = 7`
- **THEN** it is refused, naming `accounts.own.drives.home.cloud_id`

#### Scenario: Two drives naming one cloud drive

- **WHEN** the drives `home` and `work` of the account `own` each say `cloud_id = "drv-a"`
- **THEN** it is read with both drives naming the cloud drive `drv-a`
