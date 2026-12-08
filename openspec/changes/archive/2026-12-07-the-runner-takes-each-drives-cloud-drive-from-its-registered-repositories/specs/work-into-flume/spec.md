# Spec Delta

## ADDED Requirements

### Requirement: A launch names the cloud drive its repository's drive names or takes

At each launch the runner SHALL find the drive that keeps the launch's repository, and read the drives the host's attachments name. Where its `cloud_id`, else the cloud drive it takes, names a drive an attachment names, the launch SHALL name `--drive <that id>`; otherwise `--drive local`, never a drive its own drive does not name (`a-launch-goes-to-the-cloud-drive-its-repositorys-drive-names`; `a-places-drive-is-the-one-its-launch-names`).

#### Scenario: A drive whose cloud drive is attached

- **WHEN** the account `own`'s drive `home` keeps `agentplot/flume` and says `cloud_id = "drv-a"`, the accounts folder holds `acct-1/host.toml` naming `drv-a`, and an offer in `agentplot/flume` is launched
- **THEN** its `flume launch` names `--drive drv-a`

#### Scenario: Each drive to its own cloud drive

- **WHEN** the drive `home` keeps `agentplot/flume` and says `cloud_id = "drv-a"`, the drive `work` keeps `example/crew` and says `cloud_id = "drv-b"`, `acct-1/host.toml` names `drv-a` and `acct-2/host.toml` names `drv-b`, and an offer in each repository is launched
- **THEN** the launch in `agentplot/flume` names `--drive drv-a`, and the launch in `example/crew` names `--drive drv-b`

#### Scenario: A drive that names no cloud drive on an attached host

- **WHEN** the drive `garden` keeps `example/crew` and names no `cloud_id`, `acct-1/host.toml` names `drv-a` alone, with no name, and an offer in `example/crew` is launched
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

- **WHEN** `acct-1/host.toml` names `drv-a` with no name, the drive `home` keeps `agentplot/flume` and names no `cloud_id`, an offer in it is launched, then the local layer is written with `cloud_id = "drv-a"` in the drive `home`, and a second offer in it is launched at a later pass
- **THEN** the first `flume launch` names `--drive local`, and the second names `--drive drv-a`


#### Scenario: A launch into the cloud drive its drive takes

- **WHEN** the drive `afterthought` keeps `afterthought/swancloud` and names no `cloud_id`, `acct-1/host.toml` names `drv-b` with the name `Afterthought` and registers `afterthought/swancloud` to it, and an offer in `afterthought/swancloud` is launched
- **THEN** its `flume launch` names `--drive drv-b`

#### Scenario: No launch goes to a cloud drive by its name

- **WHEN** the drive `afterthought` keeps `afterthought/swancloud` and names no `cloud_id`, `acct-1/host.toml` names `drv-b` with the name `Afterthought` and registers none of its repositories, and an offer in `afterthought/swancloud` is launched
- **THEN** its `flume launch` names `--drive local`

#### Scenario: A tied drive's launch

- **WHEN** the drive `home` keeps `agentplot/flume` and `example/crew` and names no `cloud_id`, `acct-1/host.toml` registers `agentplot/flume` to `drv-a` and `example/crew` to `drv-b`, and an offer in `agentplot/flume` is launched
- **THEN** its `flume launch` names `--drive local`

#### Scenario: A cloud id wins over the cloud drive a drive takes

- **WHEN** the drive `afterthought` takes `drv-b`, the local layer then says `cloud_id = "drv-c"` in it, `acct-1/host.toml` names `drv-b` and `drv-c`, and an offer in its repository is launched at a later pass
- **THEN** its `flume launch` names `--drive drv-c`

### Requirement: A cloud drive no attachment names is said once while it stands

Where a launch's drive names, by its `cloud_id` or by the cloud drive it takes, a drive in the cloud that no attachment of the host names, the runner SHALL say one line naming the drive, that id and that the place goes to the drive `local`. It SHALL say nothing more of that drive's id while no attachment names it, and SHALL say the line again once an attachment has named it and then names it no more, or once the drive names another id that no attachment names.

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

- **WHEN** the drive `garden` names no `cloud_id` and takes no cloud drive, and an offer in its repository is launched
- **THEN** its `flume launch` names `--drive local`, and the runner says no line of the drive `garden`

#### Scenario: A taken cloud drive whose attachment is gone

- **WHEN** a keeping pass reads the drive `afterthought` as taking `drv-b`, `acct-1/host.toml`, which named `drv-b`, is then removed, and an offer in its repository is launched before the next keeping pass
- **THEN** its `flume launch` names `--drive local`, and the runner says one line naming `afterthought`, `drv-b` and `local`

## REMOVED Requirements

### Requirement: A launch names the cloud drive its repository's drive names

**Reason**: Replaced by "A launch names the cloud drive its repository's drive names or takes": a drive names its cloud drive by its `cloud_id`, else by the cloud drive it takes from the registered layer, never by a link.

**Migration**: None: a launch in a drive that names a `cloud_id` goes where it went; one in a drive the runner linked goes to the cloud drive that registers the drive's repositories.

### Requirement: A cloud id no attachment names is said once while it stands

**Reason**: Replaced by "A cloud drive no attachment names is said once while it stands", which says it of the cloud drive a drive takes where it said it of a link.

**Migration**: None: the line is the same.


### Requirement: A drive with no cloud id is linked once to the one attached drive of its name

**Reason**: The runner matches no drive by its name. A drive that names no `cloud_id` takes the cloud drive that registers the most of its repositories, read from `host.toml` at each pass (registered-repositories; the amended unit, approved by the user: "Its link of drives by name, drive-links.json, goes").

**Migration**: A drive the runner linked keeps its cloud drive where the host's flume writes `registered_repositories`, since the host registered the drive's repositories through the link. Elsewhere, set the drive's `cloud_id` in either layer.

### Requirement: A link is kept by the cloud drive's id in the runner's own state

**Reason**: No link is made, so none is kept: the cloud drive a drive takes is read again from `host.toml` at each pass, and the runner keeps no state of it.

**Migration**: The runner reads and writes no `<data>/drive-links.json`. A file that an earlier runner left is read by none and may be removed.

### Requirement: Two attached drives that match one drive link neither

**Reason**: No drive is matched by its name. A drive for which two cloud drives register as many of its repositories takes neither, and the runner says so (registered-repositories).

**Migration**: Name one of the cloud drives as the drive's `cloud_id`.

### Requirement: A links file that does not read links nothing

**Reason**: The runner reads no links file.

**Migration**: None: a `drive-links.json` left in the data directory is read by none and may be removed.
