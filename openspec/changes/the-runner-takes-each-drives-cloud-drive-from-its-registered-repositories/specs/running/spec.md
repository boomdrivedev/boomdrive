# Spec Delta

## ADDED Requirements

### Requirement: The give is held back while the registered layer does not read or a drive ties

While a `host.toml` of the accounts folder does not read, or its `registered_repositories` is not a table whose every value is a list of strings, or a drive of the configuration ties between cloud drives, a keeping pass SHALL give flume host nothing, no ask at all, so flume host keeps what it was last given. The first keeping pass after, where every file reads and no drive ties, SHALL give as a keeping pass does.

#### Scenario: A host.toml broken while running

- **WHEN** the drive `afterthought` names no `cloud_id` and takes `drv-b`, a keeping pass gives `drv-b`, `acct-1/host.toml` is then made `not = [toml` for two keeping passes, and is then mended
- **THEN** the two passes ask the stub flume host nothing, and the pass after the mend gives `drv-b` with `afterthought`'s repositories

#### Scenario: A tie holds the give back

- **WHEN** the drive `home` ties between `drv-a` and `drv-b`, the drive `work` says `cloud_id = "drv-c"`, and two keeping passes run
- **THEN** neither pass asks the stub flume host anything, and the runner says the tie's line once

## MODIFIED Requirements

### Requirement: The runner hears Flume's status from flume host

While `boomdrive run` carries a control plane's parts, it SHALL hold one subscription to flume host and keep the latest `document` as flume host sent it. Each pass SHALL read its status from that document, and run no `flume --json status`. A document that differs from the one held of the same ask SHALL wake every part. `boomdrive run --once` SHALL ask `{"ask":"status"}` for each read. A runner that carries no part SHALL hold none (core.13).

#### Scenario: Passes read the subscription

- **WHEN** the runner carries `home`, `poll_interval` is a second, and a stub flume host answers on the socket
- **THEN** three control passes run, the stub flume host is asked one subscription, which names the kept clone's folder, and the stub `flume` is asked no `status`

#### Scenario: A change heard wakes the parts

- **WHEN** the runner carries `home`, `poll_interval` is an hour, and its first control pass ended
- **AND** the stub flume host sends a document that differs from the one held
- **THEN** `home` makes a control pass within seconds

#### Scenario: A runner that carries no part

- **WHEN** the configuration names no control plane, and no drive names a `cloud_id` or takes a cloud drive
- **THEN** the runner makes no connection to flume host's socket

### Requirement: Each keeping pass gives flume host each drive's repositories

At each keeping pass, after it reads the registered layer, the runner SHALL give flume host, on its socket, each drive in the cloud that a configured drive names by its `cloud_id` or takes, with the address of each repository that the configuration gives those drives, whole in one ask. It SHALL give each id once, its repositories in the configuration's order, each once. `boomdrive run --once` SHALL give them once (`a-connected-host-registers-the-repositories-its-configuration-gives-each-drive`).

#### Scenario: A drive's repositories given

- **WHEN** the drive `boomdrive` keeps `boomdrivedev/flume` and `boomdrivedev/sluice`, names no `cloud_id` and takes `drv-a`, the drive `madswan` keeps `madswan-dev/website` and names no cloud drive, and a keeping pass runs
- **THEN** the stub flume host is given `drv-a` with `boomdrivedev/flume` and `boomdrivedev/sluice`, and nothing of `madswan` or `madswan-dev/website`

#### Scenario: A drive the runner linked by its name keeps its registration

- **WHEN** the drive `afterthought` names no `cloud_id` and keeps `afterthought/swancloud` and `afterthought/website`, `host.toml` names `drv-b` as `Afterthought` and registers both to it, the data directory holds an earlier runner's `drive-links.json`, and a keeping pass runs
- **THEN** the stub flume host is given `drv-b` with `afterthought/swancloud` and `afterthought/website`, and `drive-links.json` is byte for byte as it was

#### Scenario: Two drives that name one cloud drive

- **WHEN** the drive `home` keeps `agentplot/flume` and the drive `work` keeps `example/crew`, and each says `cloud_id = "drv-a"`
- **THEN** the stub flume host is given `drv-a` once, with `agentplot/flume` and `example/crew`

#### Scenario: A drive no attachment names is given too

- **WHEN** the drive `willdan` keeps `WilldanGroup/atlas-kit` and says `cloud_id = "drv-c"`, and no attachment names `drv-c`
- **THEN** the stub flume host is given `drv-c` with `WilldanGroup/atlas-kit`

#### Scenario: A repository whose clone is not made

- **WHEN** the drive `home` says `cloud_id = "drv-a"` and keeps `agentplot/flume`, whose clone is not yet made
- **THEN** the stub flume host is given `drv-a` with `agentplot/flume`

#### Scenario: A repository the configuration no longer gives

- **WHEN** the drive `home` says `cloud_id = "drv-a"` and keeps `agentplot/flume` and `agentplot/sluice`, a keeping pass runs, and the local layer that named `agentplot/sluice` is then removed before the next keeping pass
- **THEN** the second pass gives `drv-a` with `agentplot/flume` alone

#### Scenario: Given at each keeping pass

- **WHEN** the drive `home` says `cloud_id = "drv-a"`, and three keeping passes run with no change to the configuration
- **THEN** the stub flume host is given `drv-a`'s repositories at each of them

#### Scenario: boomdrive run --once gives them once

- **WHEN** `boomdrive run --once` runs, and the drive `home` keeping `agentplot/flume` says `cloud_id = "drv-a"`
- **THEN** the stub flume host is given `drv-a` with `agentplot/flume` once

#### Scenario: Nothing of flume's is written

- **WHEN** a keeping pass gives flume host `drv-a`'s repositories
- **THEN** flume's configuration folder and flume's state folder are byte for byte as they were

### Requirement: An ask naming no drive follows the last drive given, once

Where no configured drive names a cloud drive by its `cloud_id` or takes one, the runner SHALL give flume host nothing, except once after it gave drives earlier in the same run: it SHALL then give flume host one ask that names no drive, so flume host holds none of the runner's repositories.

#### Scenario: The last cloud id removed

- **WHEN** the drive `home` says `cloud_id = "drv-a"` in the local layer alone, a keeping pass gives `drv-a`, then the local layer is removed, and two more keeping passes run
- **THEN** the second pass gives flume host one ask naming no drive, and the third gives nothing

### Requirement: The give holds no registered repository

The runner SHALL give flume host only the repositories that its configuration gives each drive. It SHALL give no repository that only the attachments register, and no drive that only the attachments give, so a repository that a member removes from a drive on the page leaves it, once no configuration gives it (`a-connected-host-registers-the-repositories-its-configuration-gives-each-drive`).

#### Scenario: A registered repository is not given

- **WHEN** the drive `home` says `cloud_id = "drv-a"` and keeps `example/crew`, and `host.toml` registers `example/crew` and `agentplot/flume` to `drv-a`
- **THEN** the stub flume host is given `drv-a` with `example/crew` alone, and the runner keeps both

#### Scenario: A drive of the attachments' own is not given

- **WHEN** no drive of the configuration names a `cloud_id` or takes a cloud drive, and `host.toml` names `drv-b` as `Fubar` and registers `example/openmob` to it
- **THEN** the runner keeps `example/openmob` in the drive `fubar`, and gives flume host nothing
