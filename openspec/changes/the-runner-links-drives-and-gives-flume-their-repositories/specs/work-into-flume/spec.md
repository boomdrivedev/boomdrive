# work-into-flume

## MODIFIED Requirements

### Requirement: A launch names the cloud drive its repository's drive names

At each launch the runner SHALL find the drive of its configuration that keeps the launch's repository, and read the drives that the host's attachments name. Where that drive's `cloud_id`, else its link, names a drive that an attachment names, the launch SHALL name `--drive <that id>`; otherwise `--drive local`. A `cloud_id` SHALL win over a link. It SHALL never name a drive that the launch's own drive does not name (`a-launch-goes-to-the-cloud-drive-its-repositorys-drive-names`; `a-places-drive-is-the-one-its-launch-names`).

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

#### Scenario: A linked drive's launch

- **WHEN** the drive `afterthought` keeps `afterthought/swancloud` and names no `cloud_id`, `acct-1/host.toml` names `drv-b` with the name `Afterthought`, and an offer in `afterthought/swancloud` is launched
- **THEN** its `flume launch` names `--drive drv-b`

#### Scenario: A cloud id wins over a link

- **WHEN** the drive `afterthought` is linked to `drv-b`, the local layer then says `cloud_id = "drv-c"` in it, `acct-1/host.toml` names `drv-b` and `drv-c`, and an offer in its repository is launched at a later pass
- **THEN** its `flume launch` names `--drive drv-c`

### Requirement: A cloud id no attachment names is said once while it stands

Where a launch's drive names, by its `cloud_id` or by its link, a drive in the cloud that no attachment of the host names, the runner SHALL say one line naming the drive, that id and that the place goes to the drive `local`. It SHALL say nothing more of that drive's id while no attachment names it, and SHALL say the line again once an attachment has named it and then names it no more, or once the drive names another id that no attachment names.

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

- **WHEN** the drive `garden` names no `cloud_id` and has no link, and an offer in its repository is launched
- **THEN** its `flume launch` names `--drive local`, and the runner says no line of the drive `garden`

#### Scenario: A linked drive whose attachment is gone

- **WHEN** the drive `afterthought` is linked to `drv-b`, `acct-1/host.toml`, which named `drv-b`, is removed, and an offer in its repository is launched
- **THEN** its `flume launch` names `--drive local`, the runner says one line naming `afterthought`, `drv-b` and `local`, and the link to `drv-b` is kept

## ADDED Requirements

### Requirement: A drive with no cloud id is linked once to the one attached drive of its name

At each keeping pass and at each launch's turn, the runner SHALL link each configured drive that names no `cloud_id` and has no link to the one drive that the attachments name whose name matches the drive's key, compared in lower case with each space and each `_` read as `-`. It SHALL say `boomdrive: the drive <drive> is linked to the cloud drive <id>, which host.toml names <name>` once, when it links (`a-launch-goes-to-the-cloud-drive-its-repositorys-drive-names`).

#### Scenario: A drive linked by its name

- **WHEN** the drives `boomdrive` and `afterthought` name no `cloud_id`, and `acct-1/host.toml` names `drv-a` with the name `BoomDrive` and `drv-b` with the name `Afterthought`
- **THEN** the next keeping pass links `boomdrive` to `drv-a` and `afterthought` to `drv-b`, and says one line for each, naming the drive, the id and the name

#### Scenario: Spaces and underscores read as hyphens

- **WHEN** the drives `swan-cloud` and `boom-drive` name no `cloud_id`, `acct-1/host.toml` names `drv-a` with the name `Swan Cloud`, and `acct-2/host.toml` names `drv-b` with the name `boom_drive`
- **THEN** the next keeping pass links `swan-cloud` to `drv-a` and `boom-drive` to `drv-b`

#### Scenario: No drive of its name

- **WHEN** the drive `willdan` names no `cloud_id`, and `acct-1/host.toml` names `drv-c` with the name `Willdan Innovation` alone
- **THEN** `willdan` is linked to nothing, a launch in its repository names `--drive local`, and the runner says no line of it

#### Scenario: A drive with no name in host.toml

- **WHEN** the drive `home` names no `cloud_id`, and `acct-1/host.toml` names `drv-a` with no name
- **THEN** `home` is linked to nothing

#### Scenario: A drive with a cloud id is not linked

- **WHEN** the drive `willdan` says `cloud_id = "drv-c"`, and `acct-1/host.toml` names `drv-d` with the name `Willdan`
- **THEN** `willdan` is linked to nothing, and a launch in its repository names `--drive drv-c` where an attachment names `drv-c`

#### Scenario: An attachment made while the runner runs links at the next launch

- **WHEN** the drive `afterthought` names no `cloud_id`, an offer in its repository is launched with no accounts folder, then `acct-1/host.toml` naming `drv-b` with the name `Afterthought` is written, and a second offer in it is launched in the same run
- **THEN** the first `flume launch` names `--drive local`, the second links `afterthought` to `drv-b`, says the link's line and names `--drive drv-b`

#### Scenario: A link is said once

- **WHEN** the drive `afterthought` is linked to `drv-b`, and two more keeping passes and two launches in its repository follow
- **THEN** the runner says the link's line once in all

### Requirement: A link is kept by the cloud drive's id in the runner's own state

The runner SHALL keep each link, its drive's name and the cloud drive's id, in `<data>/drive-links.json`, the runner's own file in its data directory, and read it at its start. It SHALL write no file of the configuration and no file of flume's for a link. A link SHALL hold while the runner runs and across its starts, whatever name the attachments later give its id (`a-tools-file-is-written-only-by-its-own-module-by-hand-or-by-a-local-layer`).

#### Scenario: A rename in the cloud keeps the link

- **WHEN** the drive `afterthought` is linked to `drv-b`, and `acct-1/host.toml` then names `drv-b` with the name `Afterthought Studio`, and `drv-e` with the name `Afterthought`
- **THEN** a launch in its repository names `--drive drv-b`, and no line of a link or a match is said

#### Scenario: A start keeps the link

- **WHEN** the runner linked the drive `afterthought` to `drv-b`, stopped, and starts again while `acct-1/host.toml` names `drv-b` with no name
- **THEN** a launch in its repository names `--drive drv-b`, and the runner says no line of a link

#### Scenario: Nothing of the configuration or of flume's is written

- **WHEN** the runner links the drive `afterthought` to `drv-b`
- **THEN** `<data>/drive-links.json` names `afterthought` with `drv-b`, and the runner's configuration files and flume's accounts folder are byte for byte as they were

#### Scenario: A link removed by hand while the runner is stopped

- **WHEN** the runner is stopped, `afterthought` is removed from `<data>/drive-links.json`, and the runner starts while `acct-1/host.toml` names `drv-e` with the name `Afterthought`
- **THEN** its first keeping pass links `afterthought` to `drv-e`, and says the link's line

### Requirement: Two attached drives that match one drive link neither

Where two or more drives that the attachments name match a configured drive that names no `cloud_id` and has no link, the runner SHALL link none of them, and SHALL say `boomdrive: the drive <drive> matches the cloud drives <id> (<name>), …, so it is linked to none: name one as its cloud_id`, each match in order of its id, once while those matches stand. It SHALL say it again once the matches change and are still two or more.

#### Scenario: Two matches said once

- **WHEN** the drive `home` names no `cloud_id`, `acct-1/host.toml` names `drv-a` with the name `Home`, `acct-2/host.toml` names `drv-b` with the name `home`, and two keeping passes and a launch in its repository follow
- **THEN** `home` is linked to nothing, the launch names `--drive local`, and the runner says one line naming `home`, `drv-a` with `Home` and `drv-b` with `home`, once in all

#### Scenario: A third match said again

- **WHEN** the drive `home` matches `drv-a` and `drv-b` and the line was said, and `acct-3/host.toml` naming `drv-c` with the name `HOME` is then written
- **THEN** the next keeping pass says the line again, naming `drv-a`, `drv-b` and `drv-c`

#### Scenario: One match left links it

- **WHEN** the drive `home` matches `drv-a` and `drv-b`, and `acct-2/host.toml` is removed
- **THEN** the next keeping pass links `home` to `drv-a`, and says the link's line

### Requirement: A links file that does not read links nothing

Where `<data>/drive-links.json` is there and does not read as the runner's links, the runner SHALL link no drive and SHALL write nothing to the file. A launch whose drive names no `cloud_id` SHALL name `--drive local`. The runner SHALL say `boomdrive: the links in <file> cannot be read (<why>), so no drive is linked` once at its start.

#### Scenario: A links file that is not JSON

- **WHEN** `<data>/drive-links.json` holds `not json`, the drive `afterthought` names no `cloud_id`, `acct-1/host.toml` names `drv-b` with the name `Afterthought`, and the runner starts and launches an offer in its repository
- **THEN** the runner says the line once, naming the file, the launch names `--drive local`, and the file still holds `not json`

#### Scenario: No links file

- **WHEN** the data directory holds no `drive-links.json`, and no drive is linked in a run
- **THEN** the runner writes no `drive-links.json`, and says no line of it
