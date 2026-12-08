# registered-repositories Specification

## Purpose
The repositories that the cloud registers to each drive the host's attachments name, which flume host keeps in `host.toml` and the runner keeps as a layer over its configuration: where each one goes, the drives only the attachments give, what is let go, what holds back and what is said.

## Requirements

### Requirement: The runner reads each drive's registered repositories from host.toml

At each read of the configuration that serves repositories, the runner SHALL read `registered_repositories` from each `host.toml` of flume's accounts folder: for each key that is the id of a drive that the same file's `drives` names, its list of `<owner>/<name>`. It SHALL pass over a key of a drive that the file does not name, and SHALL take a drive that two files name with every repository each gives it, each once (`a-connected-host-clones-each-repository-registered-to-its-drives`).

#### Scenario: A repository picked on the page

- **WHEN** the drive `home` of the account `own` says `cloud_id = "drv-a"` and keeps `example/crew`, and `acct-1/host.toml` names `drv-a` and holds `registered_repositories` giving `drv-a` the list `["agentplot/flume"]`
- **THEN** a keeping pass keeps `example/crew`, then `agentplot/flume`, both in the drive `home`

#### Scenario: A key of a drive the file does not name

- **WHEN** `acct-1/host.toml` names `drv-a` alone, and its `registered_repositories` gives `drv-x` the list `["agentplot/flume"]`
- **THEN** the runner keeps no clone of `agentplot/flume`

#### Scenario: One drive in two files

- **WHEN** `acct-1/host.toml` and `acct-2/host.toml` each name `drv-a`, the first registering `agentplot/flume` and the second `agentplot/flume` and `agentplot/sluice` to it
- **THEN** the runner keeps `agentplot/flume` once and `agentplot/sluice`

#### Scenario: No table

- **WHEN** every `host.toml` names `drv-a`, and none holds `registered_repositories`
- **THEN** the runner keeps what its configuration names, and says nothing of registered repositories

### Requirement: A cloud drive that no configured drive names is kept as a drive of its own

Where no drive of the configuration names, by its `cloud_id` or by the cloud drive it takes, a drive that an attachment names, the runner SHALL keep that drive's registered repositories in a drive of its own: after every drive of the configuration, one for each such drive in order of id, its repositories in order of address, each repository that an earlier drive keeps left there. A launch in one of its repositories SHALL name that drive's id.

#### Scenario: A drive made on the page

- **WHEN** the configuration names the drive `home` alone, with no `cloud_id`, and `host.toml` names `drv-b` as `Fubar` and registers `example/openmob` to it
- **THEN** a keeping pass keeps `example/openmob` in the drive `fubar`, after the drive `home`'s repositories

#### Scenario: A launch in a drive of its own

- **WHEN** `example/openmob` is kept in the drive `fubar` for the cloud drive `drv-b`, which an attachment names, and a control pass launches a place in `example/openmob`
- **THEN** the launch names the drive `drv-b`

### Requirement: A drive that only the attachments give is named from host.toml

Such a drive SHALL be named by its first name in `host.toml`, read in lower case with each space and each `_` read as `-`, where that reading is of the configuration's form of a drive's name and neither a drive of the configuration nor such a drive of a smaller id has it. Else it SHALL be named `drive-` and the first eight letters and digits of its id, in lower case, then `-2`, `-3` and on where that is taken.

#### Scenario: A name with a space

- **WHEN** `host.toml` names `drv-b` as `Fubar Drive`, and no drive of the configuration names it
- **THEN** its registered repositories are kept in the drive `fubar-drive`

#### Scenario: A name a configured drive has

- **WHEN** the drive `home` says `cloud_id = "drv-a"`, and `host.toml` names `7c9e6679-7425-40de-944b-e07fc1f90ae7` as `Home` and registers `example/crew` to it
- **THEN** `example/crew` is kept in the drive `drive-7c9e6679`

#### Scenario: No name

- **WHEN** `host.toml` names `16fd2706-8baf-433b-82eb-8c7fada847da` with no name, and registers `example/crew` to it
- **THEN** `example/crew` is kept in the drive `drive-16fd2706`

#### Scenario: One name for two drives

- **WHEN** `host.toml` names `drv-b` and `drv-c` each as `Garden`, no drive of the configuration names either, and each has a registered repository
- **THEN** the repositories of `drv-b` are kept in the drive `garden`, and those of `drv-c` in the drive `drive-drvc`

### Requirement: A drive of the attachments' own is said once under each name

The runner SHALL say `boomdrive: the cloud drive <id> is kept as the drive <drive>, for the repositories registered to it` at the first keeping pass that keeps such a drive, and again only where its name changes. Nothing SHALL be said of a drive while it keeps its name.

#### Scenario: Said once

- **WHEN** three keeping passes keep `drv-b` as the drive `fubar`
- **THEN** the first pass says `boomdrive: the cloud drive drv-b is kept as the drive fubar, for the repositories registered to it`, and the other two say nothing of it

#### Scenario: A rename in the cloud

- **WHEN** a pass keeps `drv-b` as the drive `fubar`, and then `host.toml` names `drv-b` as `Garden`
- **THEN** the next pass says the line naming the drive `garden`, and keeps its repositories there

### Requirement: A registered repository is kept as a configured one is

A registered repository SHALL be kept as one the configuration names: its bare clone and its view made and fetched at each keeping pass and at a landing told of it, its clone packed and its view named where it is left. Where `code_workspaces` is true, it SHALL be a folder of its drive's workspace, after the drive's own repositories, and a drive of the attachments' own SHALL have a workspace as a configured drive does.

#### Scenario: Cloned at the next pass

- **WHEN** `boomdrive run --once` runs, the drive `home` says `cloud_id = "drv-a"` and keeps no repository, and `host.toml` registers `agentplot/flume` to `drv-a`
- **THEN** `<data>/repositories/agentplot/flume/flume.git` is a bare clone of origin, and `/h/Code/agentplot/flume` is its view

#### Scenario: A repository picked while the runner runs

- **WHEN** a running runner keeps `example/crew` in the drive `home` for `drv-a`, and `host.toml` then gains `agentplot/flume` among `drv-a`'s registered repositories
- **THEN** the next keeping pass clones `agentplot/flume`, with no restart and no change to the configuration's files

#### Scenario: A landing on a registered repository

- **WHEN** a running runner keeps the registered `agentplot/flume`, origin's `main` gains a commit, and the runner is told of a landing on `agentplot/flume`
- **THEN** the clone's `refs/remotes/origin/main` is that commit before the next keeping pass

#### Scenario: The workspaces

- **WHEN** `code_workspaces` is true, the drive `home` says `cloud_id = "drv-a"` and keeps `example/crew`, `host.toml` registers `agentplot/flume` to `drv-a`, and names `drv-b` as `Fubar`, registering `example/openmob` to it
- **THEN** `/h/Code/home.code-workspace` lists `example/crew`, then `agentplot/flume`, and `/h/Code/fubar.code-workspace` lists `example/openmob`

### Requirement: A registered repository that leaves is let go

A registered repository that leaves its drive's registration, or whose drive no `host.toml` names any more, and that no layer of the configuration keeps, SHALL be let go at the next keeping pass as a dropped repository is: left while a worktree, a place the runner launched or work the forge lacks holds it, and removed with its view once nothing does.

#### Scenario: Removed on the page

- **WHEN** a running runner keeps the registered `agentplot/flume`, whose view is clean, and `host.toml` then gives `drv-a` an empty list
- **THEN** the next keeping pass removes the clone and the view of `agentplot/flume`, and names them

#### Scenario: Removed while it holds work

- **WHEN** a running runner keeps the registered `agentplot/flume`, whose view holds an uncommitted change, and its registration ends
- **THEN** the next keeping pass leaves its clone and its view, names what holds them, and fetches it no more

#### Scenario: A drive of its own that leaves

- **WHEN** `code_workspaces` is true, the drive `fubar` of `drv-b` keeps `example/openmob`, whose view is clean, and `drv-b` leaves the account's `host.toml`
- **THEN** the next keeping pass removes the clone and the view of `example/openmob`, and `/h/Code/fubar.code-workspace`

### Requirement: Nothing is let go while the registered repositories do not read

While a `host.toml` of the accounts folder does not read, or its `registered_repositories` is not a table whose every value is a list of strings, a keeping pass SHALL keep the registered repositories that it reads and the configuration's, SHALL let go of no repository, and SHALL set no workspace and remove none, as while a local layer is not taken.

#### Scenario: A host.toml broken while running

- **WHEN** a running runner asked for workspaces keeps the registered `agentplot/flume`, and its `host.toml` is made `not = [toml`
- **THEN** the next passes remove neither `agentplot/flume`'s clone nor its view, and leave every workspace as it is; and once the file reads again with no registration of `agentplot/flume`, the pass after lets it go

#### Scenario: A value that is not a list

- **WHEN** `host.toml` names `drv-a`, and its `registered_repositories` gives `drv-a` the string `"agentplot/flume"`
- **THEN** a keeping pass lets go of no repository

### Requirement: How the registered repositories were read is said once each way

A keeping pass SHALL say `boomdrive: <file>: the registered repositories are not read, so nothing is let go: <why>` for each file that does not read, where that line was not the last said of the file, and `boomdrive: the registered repositories are read again` once every file reads after one did not. A pass that reads them as the one before did SHALL say nothing of them.

#### Scenario: A fault said once

- **WHEN** a running runner's `acct-1/host.toml` is `not = [toml` for three keeping passes, and is then mended
- **THEN** the runner says one line naming `acct-1/host.toml` as not read, then one line saying the registered repositories are read again

### Requirement: An entry that is no repository's address is passed over

An entry of a drive's registered repositories that is not a repository's address of the configuration's form SHALL be passed over, and the runner SHALL say `boomdrive: <file>: the cloud drive <id> registers <entry>, which is no repository's address, so it is passed over` once while it stands. Every other entry SHALL be kept, and the entry SHALL hold back no let go.

#### Scenario: A name of dots

- **WHEN** `host.toml` registers `agentplot/..` and `agentplot/flume` to `drv-a`, for two keeping passes
- **THEN** the runner keeps `agentplot/flume`, and says once that `drv-a` registers `agentplot/..`, which is no repository's address

### Requirement: The registered repositories are written nowhere

The runner SHALL write no file for the registered repositories, and keep no copy of them: they SHALL be read again from `host.toml` at each read. The configuration's files, flume's configuration folder and flume's state folder SHALL be byte for byte as they were (`a-tools-file-is-written-only-by-its-own-module-by-hand-or-by-a-local-layer`).

#### Scenario: Nothing of the configuration or of flume's written

- **WHEN** a keeping pass keeps `agentplot/flume`, which `host.toml` registers to `drv-a`, and `example/openmob`, which it registers to `drv-b`, which no configured drive names
- **THEN** the managed file, `config.local.toml`, flume's configuration folder and flume's state folder are byte for byte as they were

### Requirement: Each command that serves a repository serves a registered one

Each keeping pass, each landing's keep, each control pass and `boomdrive forge-token` SHALL read the registered repositories over the configuration as each `host.toml` stands at that read. `boomdrive forge-token get` SHALL give a token for a registered repository as for one the configuration keeps.

#### Scenario: A token for a registered repository

- **WHEN** the configuration names `[forge]` and keeps no repository, `host.toml` registers `agentplot/flume` to `drv-a`, and git asks `get` for `agentplot/flume`
- **THEN** standard output holds `username=x-access-token` and the token minted for `agentplot/flume`, and it exits 0

#### Scenario: A repository registered nowhere

- **WHEN** `host.toml` registers `agentplot/flume` to `drv-a`, and git asks `get` for `someone/else`
- **THEN** it exits 1, naming `someone/else` as a repository of no drive this host serves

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
