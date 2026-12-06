# running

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

- **WHEN** the configuration names no control plane, and no drive names a `cloud_id` or has a link
- **THEN** the runner makes no connection to flume host's socket

## ADDED Requirements

### Requirement: The socket and its protocol are flume host's own

The runner SHALL find flume host's socket as flume host makes it: `host-<key>.sock` in `$FLUME_USER_SCRATCH` where it is set, else in `flume-<uid>` under `/tmp` resolved, `<key>` the first 10 hex digits of the SHA-1 of flume's state folder, `$XDG_STATE_HOME/flume` or `~/.local/state/flume`, resolved. It SHALL take flume host's answer to its hello only where it names the protocol of flume host at the least Flume, within ten seconds.

#### Scenario: The socket of a scratch home

- **WHEN** `XDG_STATE_HOME` names a folder holding `flume`, and `FLUME_USER_SCRATCH` names another folder
- **THEN** the socket is `host-<the first 10 hex digits of the SHA-1 of the resolved flume folder>.sock` in the second folder

#### Scenario: Another protocol

- **WHEN** flume host answers the hello with `protocol` 1, as flume host 0.38.3 does
- **THEN** the runner asks nothing on the connection, and Flume's status is unread, with words naming protocol 1 and the protocol the runner takes

#### Scenario: The least Flume's protocol

- **WHEN** flume host answers the hello with the protocol of flume host at the least Flume, then a document
- **THEN** the runner asks its status on the connection, and reads the document as Flume's status

### Requirement: Each keeping pass gives flume host each drive's repositories

At each keeping pass, after it links the drives, the runner SHALL give flume host, on its socket, each drive in the cloud that a configured drive names by its `cloud_id` or its link, with the address of each repository that the configuration gives those drives, whole in one ask. It SHALL give each id once, its repositories in the configuration's order, each once. `boomdrive run --once` SHALL give them once (`a-connected-host-registers-the-repositories-its-configuration-gives-each-drive`).

#### Scenario: A drive's repositories given

- **WHEN** the drive `boomdrive` keeps `boomdrivedev/flume` and `boomdrivedev/sluice` and is linked to `drv-a`, the drive `madswan` keeps `madswan-dev/website` and names no cloud drive, and a keeping pass runs
- **THEN** the stub flume host is given `drv-a` with `boomdrivedev/flume` and `boomdrivedev/sluice`, and nothing of `madswan` or `madswan-dev/website`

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

### Requirement: A runner that carries no part connects to flume host only to give the drives' repositories

A runner that carries no part SHALL connect to flume host's socket only to give it the drives' repositories, at each keeping pass as a runner that carries parts does (core.13).

#### Scenario: A runner that carries no part gives a linked drive's repositories

- **WHEN** the configuration names no control plane, and the drive `home` keeping `agentplot/flume` says `cloud_id = "drv-a"`
- **THEN** the stub flume host is given `drv-a`'s repositories at each keeping pass, and is asked no subscription and no status

### Requirement: An ask naming no drive follows the last drive given, once

Where no configured drive names a cloud drive by its `cloud_id` or its link, the runner SHALL give flume host nothing, except once after it gave drives earlier in the same run: it SHALL then give flume host one ask that names no drive, so flume host holds none of the runner's repositories.

#### Scenario: The last cloud id removed

- **WHEN** the drive `home` says `cloud_id = "drv-a"` in the local layer alone, a keeping pass gives `drv-a`, then the local layer is removed, and two more keeping passes run
- **THEN** the second pass gives flume host one ask naming no drive, and the third gives nothing

### Requirement: flume host that does not take the repositories is said once while it stands

Where flume host does not answer the ask, or refuses it, the keeping pass SHALL go on, and the runner SHALL say `boomdrive: flume host did not take the drives' repositories: <why>` once while that why stands, and `boomdrive: flume host takes the drives' repositories again` once it takes them after that (core.22, core.23).

#### Scenario: flume host stops and comes back

- **WHEN** the drive `home` says `cloud_id = "drv-a"`, the stub flume host stops, two keeping passes run, the stub starts again, and two more keeping passes run
- **THEN** one line says `boomdrive: flume host did not take the drives' repositories: ` and why, one line says `boomdrive: flume host takes the drives' repositories again`, and the last two passes each give `drv-a`

#### Scenario: A flume host that refuses the ask

- **WHEN** the stub flume host refuses the ask with the words `unknown ask`, and two keeping passes run
- **THEN** the runner says the line once, naming `unknown ask`, and each pass keeps the repositories as it would otherwise

## REMOVED Requirements

### Requirement: The socket is flume host's own

**Reason**: The runner moves to the flume release whose flume host takes the drives' repositories, and takes the protocol that flume host speaks there, which flume's change `a-connected-host-keeps-its-drives-and-reports-their-repositories` names. The requirement "The socket and its protocol are flume host's own" replaces this one, naming the least Flume's protocol rather than protocol 4.

**Migration**: None on a host beyond the moves that the flume release's notes name: the runner and flume host of one set speak one protocol.
