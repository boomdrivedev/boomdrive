## ADDED Requirements

### Requirement: A launch names the one drive the host's attachments name

At each launch the runner SHALL read the drives that the host's attachments name: each `host.toml` in flume's `accounts` folder that reads, each drive once. Where they name one drive, the launch SHALL name it. Where they name none or more than one, it SHALL name `local`. A `host.toml` that does not read SHALL name no drive (`a-places-drive-is-the-one-its-launch-names`; `the-runner-launches-into-the-one-drive-its-host-is-attached-to`).

#### Scenario: A host attached to one drive

- **WHEN** the accounts folder holds `acct-1/host.toml` naming the drive `drv-a`, and an offer is launched
- **THEN** its `flume launch` names `--drive drv-a`

#### Scenario: A host attached to none

- **WHEN** the accounts folder is missing, and an offer is launched
- **THEN** its `flume launch` names `--drive local`

#### Scenario: Two accounts that name one drive

- **WHEN** `acct-1/host.toml` and `acct-2/host.toml` each name `drv-a`, and an offer is launched
- **THEN** its `flume launch` names `--drive drv-a`

#### Scenario: A host attached to two drives

- **WHEN** `acct-1/host.toml` names `drv-a` and `acct-2/host.toml` names `drv-b`, and an offer is launched
- **THEN** its `flume launch` names `--drive local`

#### Scenario: A host.toml that does not read

- **WHEN** `acct-1/host.toml` names `drv-a`, and `acct-2/host.toml` is not TOML, and an offer is launched
- **THEN** its `flume launch` names `--drive drv-a`

#### Scenario: An attachment made while the runner runs

- **WHEN** an offer is launched with no accounts folder, then `acct-1/host.toml` naming `drv-a` is written, and a second offer is launched in the same run
- **THEN** the first `flume launch` names `--drive local`, and the second names `--drive drv-a`

### Requirement: The attachments are read where flume keeps them

The runner SHALL read the host's attachments in `$XDG_CONFIG_HOME/flume/accounts`, else `~/.config/flume/accounts`, of the environment it started in, each account's file `<account>/host.toml`, through the form `weir-attach` reads. It SHALL write nothing there (`a-hosts-attachment-lies-in-flumes-configuration-folder`).

#### Scenario: A scratch configuration home

- **WHEN** the runner's environment names `XDG_CONFIG_HOME` as a folder whose `flume/accounts/acct-1/host.toml` names `drv-a`
- **THEN** the runner reads the drive `drv-a`, and the folder is left as it was

#### Scenario: No XDG_CONFIG_HOME

- **WHEN** the runner's environment names no `XDG_CONFIG_HOME`, and `~/.config/flume/accounts/acct-1/host.toml` names `drv-a`
- **THEN** the runner reads the drive `drv-a`

### Requirement: Several attached drives are said once while they stand

Where the host's attachments name more than one drive at a launch, the runner SHALL say one line naming each drive and that the place goes to the drive `local`. It SHALL say nothing more of it until the drives the attachments name change.

#### Scenario: Said once while they stand

- **WHEN** two launches in turn read the attachments naming `drv-a` and `drv-b`
- **THEN** the first says one line naming `drv-a`, `drv-b` and `local`, and the second says nothing of it

#### Scenario: Said again once they change

- **WHEN** a launch reads `drv-a` and `drv-b`, a second reads `drv-a` alone, and a third reads `drv-a` and `drv-b` again
- **THEN** the first and the third each say the line, and the second says nothing of it

## MODIFIED Requirements

### Requirement: A launch is one `flume launch` naming what the launch gives

The runner SHALL turn a launch into one `flume --json launch --repository <the clone's container> --kind <kind> --name <name> --drive <drive>`, `<drive>` the drive the host's attachments give it. It SHALL add `--base`, `--stream`, `--priority`, `--intent`, each `--recipient` with `--recipient boomdrive` after them, each `--hold`, `--hold-submission`, `--brief-file` and each `--agent` only where the launch gives it, and `--mark boomdrive:<id>`. It SHALL add no stream, priority or intent of its own.

#### Scenario: A unit's launch

- **WHEN** an offer `home/12` of `change` named `a` in `example/crew` on `bolt/x` is pulled, with stream `home`, priority 4, intent `home/x`, recipient `home/planner` and a brief, its clone is made, its stream has room, and the host has no attachment
- **THEN** the stub `flume` is run once as `flume --json launch --repository <the container> --kind change --name a --drive local --base bolt/x --stream home --priority 4 --intent home/x --recipient home/planner --recipient boomdrive --brief-file <a file holding the brief> --mark boomdrive:home/12`

#### Scenario: A launch naming no stream, priority or intent

- **WHEN** an offer of `fix` named `b` in `agentplot/flume` gives no stream, priority or intent, and the host has room
- **THEN** the stub `flume`'s arguments hold no `--stream`, `--priority` or `--intent`

### Requirement: A bolt is a launch

The runner SHALL take a launch of a kind that lands with no stages, as a bolt's base place is, as it takes any launch: under its lease, for a repository it keeps, while its stream has room as Flume's status gives it, counted against that room within the pass, and as one `flume launch` naming what the launch gives. It SHALL read no kind to tell such a launch from another, and SHALL ask no tool to make, move or remove a branch (core.9, core.15, core.52; Flume's 202).

#### Scenario: A bolt and its unit

- **WHEN** a pull offers `home/bolt/3` of kind `bolt` named `x` in `example/crew` on `main`, then `home/14` of kind `change` named `a` on `bolt/x`, both with stream `home`, whose `room` is 2, the clone is made, and the host has no attachment
- **THEN** the stub `flume` is run as `flume --json launch --repository <the container> --kind bolt --name x --drive local --base main --stream home --mark boomdrive:home/bolt/3`, then as `flume --json launch --repository <the container> --kind change --name a --drive local --base bolt/x --stream home --mark boomdrive:home/14`; both are answered `launched`, and no `sluice` command is run

#### Scenario: A bolt counts against its stream's room within its pass

- **WHEN** a pull offers the bolt `home/bolt/3`, then its unit `home/14`, both with stream `home`, whose `room` is 1
- **THEN** the bolt is launched and the unit is left unanswered; and at the next pass, whose listing gives `home` a `room` of 1 again, the unit is launched

### Requirement: No launch is made with a Flume older than the least

The least Flume the runner runs with SHALL be `0.41.0`, the first whose launch takes a drive and whose flume host speaks protocol 4. Where the first line of `flume --version`, as the hello reads it, names an older version, or none, the runner SHALL launch no offer, leaving each unanswered, or held where it was held, while acts and statuses go on. Where Flume is missing, a launch SHALL be tried as before (core.38; record 0030 as amended on 2026-11-09).

#### Scenario: A Flume older than the least

- **WHEN** an offer `a` is pulled with room for it, and the program the runner runs as `flume` prints `flume 0.38.3` for `--version`
- **THEN** no `flume launch` is run, and `a` has no answer in the report

#### Scenario: A Flume at the least

- **WHEN** the same offer is pulled again, and `flume --version` now prints `flume 0.41.0`
- **THEN** `a` is launched

### Requirement: A Flume older than the least is said once

The runner SHALL say one line naming what Flume said for `--version` and the least it runs with, at the first pass that reads it so, and nothing more of it until Flume's version changes.

#### Scenario: Said once while it lasts

- **WHEN** two passes in turn read `flume 0.38.3` for `--version`, with an offer pulled at each
- **THEN** the first says one line naming `flume 0.38.3` and `0.41.0`, and the second says nothing of it
