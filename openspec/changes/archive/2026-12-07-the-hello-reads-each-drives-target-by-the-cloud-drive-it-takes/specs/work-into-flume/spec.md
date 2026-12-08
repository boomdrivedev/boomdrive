## ADDED Requirements

### Requirement: Every pull's hello names the cloud drive each drive names or takes

The hello SHALL name each drive of the configuration, by its name, with the drive that a launch in its repositories names at the pull: the drive its `cloud_id`, else the cloud drive it takes, names where an attachment of the host, read at the pull, names it, and `local` otherwise. A drive none of whose clones is made SHALL be named too. The hello's reading SHALL say no line of a cloud id that no attachment names (`a-launch-goes-to-the-cloud-drive-its-repositorys-drive-names`).

#### Scenario: Each drive's target

- **WHEN** the drive `home` keeps `agentplot/flume` and says `cloud_id = "drv-a"`, the drive `work` keeps `example/app` and says `cloud_id = "drv-b"`, the drive `garden` keeps no repository whose clone is made and names no `cloud_id`, `acct-1/host.toml` names `drv-a` alone, with no name, and a pass pulls with no offer
- **THEN** the hello names `home` going to `drv-a`, `work` going to `local` and `garden` going to `local`, and the pass says no line naming `drv-b`

#### Scenario: A taken drive's target

- **WHEN** the drive `afterthought` keeps `afterthought/swancloud` and names no `cloud_id`, `acct-1/host.toml` names `drv-b` with the name `Afterthought` and registers `afterthought/swancloud` to it, and a pass pulls
- **THEN** the hello names `afterthought` going to `drv-b`

#### Scenario: No drive's target is a cloud drive by its name

- **WHEN** the drive `afterthought` keeps `afterthought/swancloud` and names no `cloud_id`, `acct-1/host.toml` names `drv-b` with the name `Afterthought` and registers none of its repositories, and a pass pulls
- **THEN** the hello names `afterthought` going to `local`

#### Scenario: The hello and the launch agree

- **WHEN** the drive `home` keeps `agentplot/flume` and says `cloud_id = "drv-a"`, `acct-1/host.toml` names `drv-a`, and a pass pulls an offer in `agentplot/flume` and launches it
- **THEN** the hello names `home` going to `drv-a`, and the `flume launch` names `--drive drv-a`

#### Scenario: An attachment made while the runner runs

- **WHEN** the drive `home` keeps `agentplot/flume` and says `cloud_id = "drv-a"`, a pass pulls with no accounts folder, then `acct-1/host.toml` naming `drv-a` is written, and a second pass pulls in the same run
- **THEN** the first hello names `home` going to `local`, and the second names `home` going to `drv-a`

## REMOVED Requirements

### Requirement: Every pull's hello names the drive each drive's launches go to

**Reason**: Replaced by "Every pull's hello names the cloud drive each drive names or takes": the hello reads a drive's target by its `cloud_id`, else by the cloud drive it takes from the registered layer, as a launch reads it, never by a link.

**Migration**: None: a drive that names a `cloud_id` goes where it went in the hello; one the runner linked goes to the cloud drive that registers the drive's repositories, as its launches do.
