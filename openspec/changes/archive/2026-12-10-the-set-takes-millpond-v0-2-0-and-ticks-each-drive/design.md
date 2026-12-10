# Design

## Context

millpond v0.2.0 moves each inbox from a git branch into millpond's store for a drive, opened through weir-resident and synced through the first account whose `host.toml` names the drive. Its commands name the drive with `--drive`, else `MILLPOND_DRIVE`, else `local`. Its host configuration keeps `host`, `secrets` and `declarations`, and refuses `inbox`. `millpond tick` takes `--drive` and `--limit` alone. Its design leaves "the service manager's tick of each drive with its `--drive`" to boomdrive, under `the-service-manager-ticks-millpond`, and its migration plan has each host "name each drive to the service manager's tick".

## Goals / Non-Goals

**Goals:**

- The set's millpond module works with millpond v0.2.0: it writes a host configuration millpond reads and ticks each drive the host names.
- A host whose configuration still names an inbox learns the move at evaluation, not from a tick that millpond refuses each minute.

**Non-Goals:**

- The runner's own tick of a configuration's `inboxes`, which crew's flake leaves empty: a change of the runner's.
- Reading an inbox's branch into a drive's store: millpond plans none.

## Decisions

### 1. The host names each drive in `services.boomdrive.millpond.drives`

The modules take a list of drive ids, `services.boomdrive.millpond.drives`, each of weir's form (letters, digits, `-` and `_`), and tick each in order with `millpond tick --drive <drive>`. The option lies beside `settings`, not in it, since millpond's host configuration names no drive. This is millpond's migration plan's own step.

- Not taken: ticking each drive that an account's `host.toml` names, read at each tick. It would follow `flume host attach` with no change to the host's configuration, but the tick would parse each account's `host.toml` in `/bin/sh`, and a host with no account, whose drive is `local`, would tick nothing. It is the family's to choose, and cheap to move to later.
- Not taken: `MILLPOND_DRIVE` in the job's environment. It names one drive, and a host serves several.

### 2. A `settings.inbox` fails evaluation

`settings` is freeform, so an `inbox` that a host's configuration still sets would be rendered and then refused by millpond at every tick. The modules fail evaluation on it instead, naming `services.boomdrive.millpond.drives`, as timber's module fails on `settings.gate` and `settings.ledger`.

### 3. Configuration and tick where a drive is named

The modules render and link millpond's host configuration, and declare the tick, where a drive is named, as they did where an inbox was. With no drive, they write and declare nothing of millpond's, so a host with no drive keeps its own `~/.config/millpond/config.toml`.

### 4. The tick reads only the exit

`millpond tick --drive <drive>` takes no `--json`. The tick discards its standard output as before and reads its exit and standard error alone.

## Risks / Trade-offs

- [A host that named inboxes and names no drive ticks nothing] → Its evaluation fails while `settings.inbox` stands, naming `drives`, so the move is made in the same edit.
- [A drive's store starts empty] → Each adapter starts with no cursor under `adapters/<drive>/` and lists again into the store; the drive's settings are recorded once by hand, as the release's notes say.

## Migration Plan

1. On each host that named inboxes, remove `services.boomdrive.millpond.settings.inbox` and name each drive in `services.boomdrive.millpond.drives`.
2. For each drive, record its settings once: `millpond settings --drive <drive> --set <the branch's .config/millpond.toml>`.
3. Rollback: the set before this change, whose millpond reads its branch, which this change leaves as it was.
