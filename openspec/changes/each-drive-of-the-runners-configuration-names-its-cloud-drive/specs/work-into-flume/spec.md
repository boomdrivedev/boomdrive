# work-into-flume

## MODIFIED Requirements

### Requirement: A launch is one `flume launch` naming what the launch gives

The runner SHALL turn a launch into one `flume --json launch --repository <the clone's container> --kind <kind> --name <name> --drive <drive>`, `<drive>` as its repository's drive gives it. It SHALL add `--base`, `--stream`, `--priority`, `--intent`, each `--recipient` with `--recipient boomdrive` after them, each `--hold`, `--hold-submission`, `--brief-file` and each `--agent` only where the launch gives it, and `--mark boomdrive:<id>`. It SHALL add no stream, priority or intent of its own.

#### Scenario: A unit's launch

- **WHEN** an offer `home/12` of `change` named `a` in `example/crew` on `bolt/x` is pulled, with stream `home`, priority 4, intent `home/x`, recipient `home/planner` and a brief, its clone is made, its stream has room, and the host has no attachment
- **THEN** the stub `flume` is run once as `flume --json launch --repository <the container> --kind change --name a --drive local --base bolt/x --stream home --priority 4 --intent home/x --recipient home/planner --recipient boomdrive --brief-file <a file holding the brief> --mark boomdrive:home/12`

#### Scenario: A launch naming no stream, priority or intent

- **WHEN** an offer of `fix` named `b` in `agentplot/flume` gives no stream, priority or intent, and the host has room
- **THEN** the stub `flume`'s arguments hold no `--stream`, `--priority` or `--intent`

## REMOVED Requirements

### Requirement: A launch names the one drive the host's attachments name

**Reason**: A host serves several drives, and a place goes only to the cloud drive that its own drive names. The accepted decision `a-launch-goes-to-the-cloud-drive-its-repositorys-drive-names` supersedes `the-runner-launches-into-the-one-drive-its-host-is-attached-to`, and the requirement "A launch names the cloud drive its repository's drive names" replaces this one.

**Migration**: On each host, write each drive's id in the cloud as `cloud_id` on the drive of the runner's configuration that it serves, in `services.boomdrive.accounts.<account>.drives.<drive>.cloud_id` or in `config.local.toml`. A drive that names none keeps each new place on the host, in `local`.

### Requirement: Several attached drives are said once while they stand

**Reason**: Several attached drives are no longer a reason for a launch to name `local`: each launch names the cloud drive of its repository's drive. The requirement "A cloud id no attachment names is said once while it stands" replaces this line.

**Migration**: None. A host attached to several drives names each drive's `cloud_id` in its configuration, and each place goes to its own drive's store.

## ADDED Requirements

### Requirement: A launch names the cloud drive its repository's drive names

At each launch the runner SHALL find the drive of its configuration that keeps the launch's repository, and read the drives that the host's attachments name. Where that drive names a `cloud_id` that an attachment names, the launch SHALL name `--drive <cloud_id>`; otherwise `--drive local`. It SHALL never name a drive that the launch's own drive does not name (`a-launch-goes-to-the-cloud-drive-its-repositorys-drive-names`; `a-places-drive-is-the-one-its-launch-names`).

#### Scenario: A drive whose cloud drive is attached

- **WHEN** the account `own`'s drive `home` keeps `agentplot/flume` and says `cloud_id = "drv-a"`, the accounts folder holds `acct-1/host.toml` naming `drv-a`, and an offer in `agentplot/flume` is launched
- **THEN** its `flume launch` names `--drive drv-a`

#### Scenario: Each drive to its own cloud drive

- **WHEN** the drive `home` keeps `agentplot/flume` and says `cloud_id = "drv-a"`, the drive `work` keeps `example/crew` and says `cloud_id = "drv-b"`, `acct-1/host.toml` names `drv-a` and `acct-2/host.toml` names `drv-b`, and an offer in each repository is launched
- **THEN** the launch in `agentplot/flume` names `--drive drv-a`, and the launch in `example/crew` names `--drive drv-b`

#### Scenario: A drive that names no cloud drive on an attached host

- **WHEN** the drive `garden` keeps `example/crew` and names no `cloud_id`, `acct-1/host.toml` names `drv-a` alone, and an offer in `example/crew` is launched
- **THEN** its `flume launch` names `--drive local`

#### Scenario: A host attached to none

- **WHEN** the drive `home` keeps `agentplot/flume` and says `cloud_id = "drv-a"`, the accounts folder is missing, and an offer in `agentplot/flume` is launched
- **THEN** its `flume launch` names `--drive local`

#### Scenario: Two accounts that name one drive

- **WHEN** the drive `home` keeps `agentplot/flume` and says `cloud_id = "drv-a"`, `acct-1/host.toml` and `acct-2/host.toml` each name `drv-a`, and an offer in `agentplot/flume` is launched
- **THEN** its `flume launch` names `--drive drv-a`

#### Scenario: A host.toml that does not read

- **WHEN** the drive `home` keeps `agentplot/flume` and says `cloud_id = "drv-a"`, `acct-1/host.toml` is not TOML, `acct-2/host.toml` names `drv-a`, and an offer in `agentplot/flume` is launched
- **THEN** its `flume launch` names `--drive drv-a`

#### Scenario: An attachment made while the runner runs

- **WHEN** the drive `home` keeps `agentplot/flume` and says `cloud_id = "drv-a"`, an offer in it is launched with no accounts folder, then `acct-1/host.toml` naming `drv-a` is written, and a second offer in it is launched in the same run
- **THEN** the first `flume launch` names `--drive local`, and the second names `--drive drv-a`

#### Scenario: A cloud id written while the runner runs

- **WHEN** `acct-1/host.toml` names `drv-a`, the drive `home` keeps `agentplot/flume` and names no `cloud_id`, an offer in it is launched, then the local layer is written with `cloud_id = "drv-a"` in the drive `home`, and a second offer in it is launched at a later pass
- **THEN** the first `flume launch` names `--drive local`, and the second names `--drive drv-a`

### Requirement: A cloud id no attachment names is said once while it stands

Where a launch's drive names a `cloud_id` that no attachment of the host names, the runner SHALL say one line naming the drive, its `cloud_id` and that the place goes to the drive `local`. It SHALL say nothing more of that drive's `cloud_id` while no attachment names it, and SHALL say the line again once an attachment has named it and then names it no more, or once the drive names another `cloud_id` that no attachment names.

#### Scenario: Said once while it stands

- **WHEN** the drive `home` keeps `agentplot/flume` and says `cloud_id = "drv-a"`, no attachment names `drv-a`, and two offers in `agentplot/flume` are launched in turn
- **THEN** both launches name `--drive local`, the first says one line naming `home`, `drv-a` and `local`, and the second says nothing of it

#### Scenario: Said again once it changes

- **WHEN** the drive `home` says `cloud_id = "drv-a"`, a launch in its repository reads no attachment naming `drv-a`, a second reads `acct-1/host.toml` naming `drv-a`, and a third reads the accounts folder with that file removed
- **THEN** the first and the third each say the line, and the second names `--drive drv-a` and says nothing of it

#### Scenario: Each drive said of its own

- **WHEN** the drive `home` says `cloud_id = "drv-a"`, the drive `work` says `cloud_id = "drv-b"`, no attachment names either, and an offer in a repository of each is launched
- **THEN** the runner says one line naming `home` and `drv-a`, and one line naming `work` and `drv-b`

#### Scenario: A drive with no cloud id says nothing

- **WHEN** the drive `garden` names no `cloud_id`, and an offer in its repository is launched
- **THEN** its `flume launch` names `--drive local`, and the runner says no line of the drive `garden`
