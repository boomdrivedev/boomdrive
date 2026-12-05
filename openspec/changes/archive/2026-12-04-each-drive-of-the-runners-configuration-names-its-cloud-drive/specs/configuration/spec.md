# configuration

## RENAMED Requirements

- FROM: `### Requirement: The local layer sets the repositories and a control plane's partitions alone`
- TO: `### Requirement: The local layer sets the repositories, each drive's cloud id and a control plane's partitions alone`

## MODIFIED Requirements

### Requirement: The local layer sets the repositories, each drive's cloud id and a control plane's partitions alone

The local layer MAY set each drive's `repositories`, and each drive's `cloud_id` on a drive that the managed layer names. In a control plane's table, it MAY set the keys its implementation lists: `partitions`, in crew's table and in the hosted one's. The runner SHALL read each as one key, its value whole. Every command of the runner SHALL read both layers (records 0009 and 0028, core.17 and flume record 0032).

#### Scenario: The local layer's repositories

- **WHEN** the managed layer keeps `agentplot/flume` in the account `own`'s drive `home`, and the local layer names `agentplot/sluice` in that drive
- **THEN** the runner keeps `agentplot/flume`, then `agentplot/sluice`, both in the drive `home`

#### Scenario: The local layer's cloud id

- **WHEN** the managed layer keeps `agentplot/flume` in the account `own`'s drive `home`, naming no `cloud_id`, and the local layer says `cloud_id = "drv-a"` in that drive and nothing else
- **THEN** the local layer is taken, and the drive `home` keeps `agentplot/flume` and names the cloud drive `drv-a`

#### Scenario: A partition enrolled from the local layer

- **WHEN** the managed layer's account `cloud` names `hosted`, and its hosted table names a loopback port with nothing on it. The local layer names the drive `work` of `cloud` and the hosted partition `work`, each with `example/app`. enroll runs for that `url` and `--drive work --repository example/app`, with a token.
- **THEN** enroll refuses with the control plane unreachable, exits 1, and writes no file

### Requirement: A local layer that sets any other key is not taken

A local file that sets any key the runner does not list for it SHALL not be taken, and the configuration SHALL be the managed layer alone: one of the runner's own, such as `repository_root`, `pin` or a flat `repositories`; any of an account or a drive but `drives`, `repositories` and `cloud_id`; or any of a control plane's tables it does not list, such as `type` or `url`. The runner SHALL name each by its dotted path, the shortest holding no key the local layer may set, never its value (core.4).

#### Scenario: A root in the local layer

- **WHEN** the managed layer keeps `agentplot/flume` in the drive `home`, and the local layer says `repository_root = "~/src"` and names `agentplot/sluice` in the drive `home`
- **THEN** the local layer is not taken: the repository root is the managed layer's, `agentplot/sluice` is not kept, and the runner names `repository_root` as a key the local layer does not set

#### Scenario: A key in a local drive

- **WHEN** the local layer's account `own` says `state_repository = "example/state"`, and its drive `home` names `agentplot/sluice` and says `stream = "home"`
- **THEN** the local layer is not taken, and the runner names `accounts.own.drives.home.stream` and `accounts.own.state_repository`

#### Scenario: A flat list in the local layer

- **WHEN** the local layer says `repositories = ["agentplot/sluice"]` at its top
- **THEN** the local layer is not taken, and the runner names `repositories`

#### Scenario: A control plane named in the local layer

- **WHEN** the local layer holds `[control_plane]` with `type = "hosted"`
- **THEN** the local layer is not taken, and the runner names `control_plane.type`

#### Scenario: A token in the local layer

- **WHEN** the local layer says `token = "..."`
- **THEN** the local layer is not taken, the runner names `token`, and the value appears in no output

## ADDED Requirements

### Requirement: A drive may name its drive in the cloud

A drive MAY hold `cloud_id`, the id of its drive in the cloud as `host.toml` names it: a string that is not empty. A drive that holds no `cloud_id` SHALL name no drive in the cloud. A `cloud_id` that is not a string, or is empty, SHALL be refused, naming its key by its path. Two drives MAY name one `cloud_id` (`a-launch-goes-to-the-cloud-drive-its-repositorys-drive-names`).

#### Scenario: A drive naming its cloud drive

- **WHEN** `[accounts.own.drives.home]` holds `repositories = ["agentplot/flume"]` and `cloud_id = "drv-a"`
- **THEN** it is read as the drive `home` of the account `own`, keeping `agentplot/flume` and naming the cloud drive `drv-a`

#### Scenario: A drive naming no cloud drive

- **WHEN** `[accounts.own.drives.home]` holds `repositories = ["agentplot/flume"]` alone
- **THEN** it is read with the drive `home` naming no drive in the cloud

#### Scenario: A cloud id of nothing

- **WHEN** the drive `home` of the account `own` says `cloud_id = ""`, or `cloud_id = 7`
- **THEN** it is refused, naming `accounts.own.drives.home.cloud_id`

#### Scenario: Two drives naming one cloud drive

- **WHEN** the drives `home` and `work` of the account `own` each say `cloud_id = "drv-a"`
- **THEN** it is read with both drives naming the cloud drive `drv-a`

### Requirement: The local layer's cloud id replaces the managed layer's, on a drive the managed layer names

A `cloud_id` that the local layer sets on a drive that the managed layer names under the same account SHALL replace the managed layer's, or name one where the managed layer names none. A local layer that sets `cloud_id` on a drive that the managed layer does not name under that account SHALL not be taken, and the runner SHALL name the key by its path and the drive (`a-launch-goes-to-the-cloud-drive-its-repositorys-drive-names`).

#### Scenario: A cloud id the local layer replaces

- **WHEN** the managed layer's drive `home` of the account `own` says `cloud_id = "drv-a"`, and the local layer's says `cloud_id = "drv-b"`
- **THEN** the local layer is taken, and the drive `home` names the cloud drive `drv-b`

#### Scenario: A cloud id on a drive only the local layer names

- **WHEN** the managed layer names the account `own`'s drive `home` alone, and the local layer names `example/crew` in the account `own`'s drive `work` and says `cloud_id = "drv-a"` there
- **THEN** the local layer is not taken, the runner names `accounts.own.drives.work.cloud_id` and the drive `work`, and keeps no repository of the drive `work`

#### Scenario: A cloud id under another account

- **WHEN** the managed layer holds the drive `home` under the account `own`, and the local layer says `cloud_id = "drv-a"` in the account `client`'s drive `home`
- **THEN** the local layer is not taken, and the runner names `accounts.client.drives.home.cloud_id` and the drive `home`

#### Scenario: A local cloud id of nothing

- **WHEN** the managed layer's drive `home` of the account `own` says `cloud_id = "drv-a"`, and the local layer says `cloud_id = ""` in that drive
- **THEN** the local layer is not taken, the runner names `accounts.own.drives.home.cloud_id`, and the drive `home` names the cloud drive `drv-a`

#### Scenario: A cloud id pinned

- **WHEN** the managed layer says `pin = ["accounts.own.drives.home.cloud_id"]` and `cloud_id = "drv-a"` in the account `own`'s drive `home`, and the local layer says `cloud_id = "drv-b"` in that drive and names `agentplot/sluice` there
- **THEN** the drive `home` names the cloud drive `drv-a` and keeps `agentplot/sluice`, and the runner names `accounts.own.drives.home.cloud_id` as passed over, pinned by `accounts.own.drives.home.cloud_id`
