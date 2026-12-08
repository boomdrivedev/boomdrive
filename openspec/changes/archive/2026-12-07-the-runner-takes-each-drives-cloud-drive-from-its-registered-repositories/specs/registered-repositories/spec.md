# Spec Delta

## ADDED Requirements

### Requirement: A drive that names no cloud id takes the cloud drive that registers its repositories

A drive of the configuration that names no `cloud_id` in either layer SHALL take, as if its local layer set it, the id of the drive that an attachment names and that registers the most of its own repositories, where one registers more than every other, and none where none registers one. No drive SHALL be matched to a cloud drive by its name, and a `cloud_id` that a layer sets SHALL win (`a-launch-goes-to-the-cloud-drive-its-repositorys-drive-names`).

#### Scenario: A drive the runner linked by its name

- **WHEN** the drive `afterthought` names no `cloud_id` and keeps `afterthought/swancloud`, and `host.toml` names `drv-b` as `Afterthought` and registers `afterthought/swancloud` to it
- **THEN** a keeping pass reads the drive `afterthought` as taking the cloud drive `drv-b`

#### Scenario: The most of its repositories

- **WHEN** the drive `home` names no `cloud_id` and keeps `agentplot/flume`, `agentplot/sluice` and `example/crew`, and `host.toml` registers `agentplot/flume` and `agentplot/sluice` to `drv-a` and `example/crew` to `drv-b`
- **THEN** the drive `home` takes `drv-a`, and keeps all three repositories

#### Scenario: No drive is matched by its name

- **WHEN** the drive `home` names no `cloud_id` and keeps `agentplot/flume`, and `host.toml` names `drv-a` as `Home` and registers `example/crew` to it alone
- **THEN** the drive `home` takes no cloud drive, and `example/crew` is kept in the drive `drive-drva`

#### Scenario: A cloud id wins

- **WHEN** the drive `home` says `cloud_id = "drv-c"` and keeps `agentplot/flume`, and `host.toml` registers `agentplot/flume` to `drv-a`
- **THEN** the drive `home` names `drv-c`, takes no other cloud drive, and keeps `agentplot/flume`

#### Scenario: A drive whose repositories no cloud drive registers

- **WHEN** the drive `garden` names no `cloud_id` and keeps `example/crew`, and `host.toml` registers no repository of `garden`'s
- **THEN** the drive `garden` takes no cloud drive

### Requirement: A drive that two cloud drives tie for takes none

Where two or more drives that an attachment names each register as many of a drive's own repositories, and none registers more, the drive SHALL take none of them. Its own repositories SHALL stay in it, and each other registered repository of those cloud drives SHALL go where it would go if the drive named none of them.

#### Scenario: A tie

- **WHEN** the drive `home` names no `cloud_id` and keeps `agentplot/flume` and `example/crew`, and `host.toml` registers `agentplot/flume` to `drv-a` and `example/crew` to `drv-b`
- **THEN** the drive `home` takes no cloud drive, and keeps both repositories

#### Scenario: A tie broken by a pick

- **WHEN** the drive `home` ties between `drv-a` and `drv-b`, and `host.toml` then registers `example/crew` to `drv-a` too
- **THEN** the next keeping pass reads the drive `home` as taking `drv-a`

### Requirement: What a drive takes is said once

The runner SHALL say `boomdrive: the drive <drive> takes the cloud drive <id>, which registers its repositories` at the first keeping pass where the drive takes that id, and `boomdrive: the drive <drive> takes the cloud drive <id> no more` at the first where it takes none and ties for none. While a `host.toml` does not read, nothing SHALL be said of what a drive takes, and nothing said SHALL be forgotten.

#### Scenario: Said once

- **WHEN** three keeping passes read the drive `home` as taking `drv-a`
- **THEN** the first pass says `boomdrive: the drive home takes the cloud drive drv-a, which registers its repositories`, and the other two say nothing of it

#### Scenario: A take that ends

- **WHEN** the drive `home` took `drv-a`, and `host.toml` then registers none of its repositories to `drv-a`
- **THEN** the next keeping pass says `boomdrive: the drive home takes the cloud drive drv-a no more`, and the pass after says nothing of it

#### Scenario: Nothing said while a file does not read

- **WHEN** the drive `home` took `drv-a`, which only `acct-1/host.toml` names, and that file is made `not = [toml` for two keeping passes, then mended
- **THEN** neither pass says a line of what `home` takes, and the pass after the mend says nothing of it either

### Requirement: A tie is said once while it stands

The runner SHALL say `boomdrive: the cloud drives <id>, <id> register as many of the drive <drive>'s repositories, so it takes none and flume host is given nothing: name one as its cloud_id`, each id in order, once while those ids tie for the drive, and again once they change and still tie.

#### Scenario: A tie said once

- **WHEN** the drive `home` ties between `drv-a` and `drv-b` for three keeping passes
- **THEN** the first pass says `boomdrive: the cloud drives drv-a, drv-b register as many of the drive home's repositories, so it takes none and flume host is given nothing: name one as its cloud_id`, and the other two say nothing of it

#### Scenario: A third drive ties

- **WHEN** the drive `home` ties between `drv-a` and `drv-b` and the line was said, and `host.toml` then registers one of its repositories to `drv-c` too, as many as each of the others
- **THEN** the next keeping pass says the line again, naming `drv-a`, `drv-b` and `drv-c`

### Requirement: A registered repository goes to the drive that names or takes its cloud drive

Each registered repository that no drive of the configuration keeps SHALL be kept in the first drive, in the configuration's order, that names its cloud drive by its `cloud_id` or, naming none, by the cloud drive it takes, after that drive's own repositories, in order of address. A repository that a drive of the configuration keeps SHALL stay where the configuration keeps it, and nothing SHALL be said of it. The managed layer's `pin` SHALL hold no registered repository.

#### Scenario: A repository the configuration keeps too

- **WHEN** the drive `home` says `cloud_id = "drv-a"` and keeps `agentplot/flume`, and `host.toml` registers `AgentPlot/flume` and `example/crew` to `drv-a`
- **THEN** the drive `home` keeps `agentplot/flume` once, then `example/crew`, and nothing is said of `agentplot/flume`

#### Scenario: A repository another configured drive keeps

- **WHEN** the drive `home` says `cloud_id = "drv-a"`, the drive `work` keeps `agentplot/sluice`, and `host.toml` registers `agentplot/sluice` to `drv-a`
- **THEN** `agentplot/sluice` is kept in the drive `work` alone

#### Scenario: A drive that takes its cloud drive

- **WHEN** the drive `atlas` names no `cloud_id` and keeps `example/crew`, and `host.toml` registers `example/crew` and `agentplot/flume` to `drv-a`
- **THEN** the drive `atlas` takes `drv-a`, and keeps `example/crew`, then `agentplot/flume`

#### Scenario: Two configured drives naming one cloud drive

- **WHEN** the drives `home` and `work` each say `cloud_id = "drv-a"`, and `host.toml` registers `agentplot/flume` to `drv-a`
- **THEN** `agentplot/flume` is kept in the drive `home`, the first of the two in the configuration's order

#### Scenario: Accounts pinned

- **WHEN** the managed layer says `pin = ["accounts"]` and its drive `home` says `cloud_id = "drv-a"`, and `host.toml` registers `agentplot/flume` to `drv-a`
- **THEN** the drive `home` keeps `agentplot/flume`, and nothing is said to be passed over

## MODIFIED Requirements

### Requirement: A cloud drive that no configured drive names is kept as a drive of its own

Where no drive of the configuration names, by its `cloud_id` or by the cloud drive it takes, a drive that an attachment names, the runner SHALL keep that drive's registered repositories in a drive of its own: after every drive of the configuration, one for each such drive in order of id, its repositories in order of address, each repository that an earlier drive keeps left there. A launch in one of its repositories SHALL name that drive's id.

#### Scenario: A drive made on the page

- **WHEN** the configuration names the drive `home` alone, with no `cloud_id`, and `host.toml` names `drv-b` as `Fubar` and registers `example/openmob` to it
- **THEN** a keeping pass keeps `example/openmob` in the drive `fubar`, after the drive `home`'s repositories

#### Scenario: A launch in a drive of its own

- **WHEN** `example/openmob` is kept in the drive `fubar` for the cloud drive `drv-b`, which an attachment names, and a control pass launches a place in `example/openmob`
- **THEN** the launch names the drive `drv-b`

## REMOVED Requirements

### Requirement: A registered repository goes to the configured drive that names its cloud drive

**Reason**: Replaced by "A registered repository goes to the drive that names or takes its cloud drive": a drive names its cloud drive by its `cloud_id` or by the cloud drive it takes, never by a link.

**Migration**: None: a registered repository goes to the drive that its cloud drive's `cloud_id` names, else to the one that takes it, as before it went to the linked one.
