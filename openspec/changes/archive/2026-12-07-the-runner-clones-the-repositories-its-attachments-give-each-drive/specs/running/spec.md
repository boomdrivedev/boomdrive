# Spec Delta

## ADDED Requirements

### Requirement: The give holds no registered repository

The runner SHALL give flume host only the repositories that its configuration gives each drive. It SHALL give no repository that only the attachments register, and no drive that only the attachments give, so a repository that a member removes from a drive on the page leaves it, once no configuration gives it (`a-connected-host-registers-the-repositories-its-configuration-gives-each-drive`).

#### Scenario: A registered repository is not given

- **WHEN** the drive `home` says `cloud_id = "drv-a"` and keeps `example/crew`, and `host.toml` registers `example/crew` and `agentplot/flume` to `drv-a`
- **THEN** the stub flume host is given `drv-a` with `example/crew` alone, and the runner keeps both

#### Scenario: A drive of the attachments' own is not given

- **WHEN** the configuration names no `cloud_id` and no drive is linked, and `host.toml` names `drv-b` as `Fubar` and registers `example/openmob` to it
- **THEN** the runner keeps `example/openmob` in the drive `fubar`, and gives flume host nothing
