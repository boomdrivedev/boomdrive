# Boomdrive

The runner on each host, one binary named `boomdrive`. It keeps the
clones and views of the repositories its configuration names, and turns
the control plane's work into `flume launch` calls, carrying their
results back. It reaches the control plane through one interface,
`crates/boomdrive-control`, and carries two implementations of it.
crew's, `crates/boomdrive-crew`, reads and writes records in crew's state
repository. A hosted control plane's, `crates/boomdrive-hosted`, keeps one
outgoing WebSocket for each partition the host is enrolled in, and holds
the runner's protocol with it, one JSON Schema per version under
`protocol/`. From this tree:

    devenv shell -- cargo run -p boomdrive-program -- --version

[The family's example](examples/README.md) shows the set's tools at work
together: one script that you run by hand takes a claim that boom keeps,
through a unit that Rollway plans and Flume launches, to its commit that
sluice lands on `main`, signed by your own security key.

## The configuration

`boomdrive` reads its configuration in two layers of TOML, in Flume's
words. The managed layer is the file `--config <file>` names, else
`$XDG_CONFIG_HOME/boomdrive/config.toml`, else
`~/.config/boomdrive/config.toml`, written by Nix, a fleet or a person.
The local layer is `config.local.toml` in that same directory,
`$XDG_CONFIG_HOME/boomdrive/` or `~/.config/boomdrive/`, whatever
`--config` names, written by the operator or a control plane and read
over the managed one. A host with no local file reads the managed layer
alone. The managed layer names the accounts the host serves, each
account's drives, each drive's repositories by their GitHub address and
its drive in the cloud, the root their views are kept under, how often they are fetched,
whether each drive has a VS Code workspace and the Boomdrive App whose
key the runner holds:

```toml
# The root each repository's view is kept under, at <repository_root>/<owner>/<name>; ~/Code where none is named.
repository_root = "~/Code"
# How often every repository is fetched; 2m where none is named.
fetch_interval = "2m"
# Whether each drive has a VS Code workspace, <repository_root>/<drive>.code-workspace; false where none is named.
code_workspaces = true

# The account `own`'s drive `home`: each repository it keeps, by its GitHub address.
[accounts.own.drives.home]
repositories = ["boomdrivedev/flume"]
# The id of the drive's drive in the cloud, as host.toml names it; none where it is absent.
cloud_id = "01937c3e-0000-7000-8000-000000000001"

# The account `own`'s drive `work`.
[accounts.own.drives.work]
repositories = ["example/crew"]

# The Boomdrive App whose key the runner holds, and mints every tool's forge token from; none where the table is absent.
[forge]
# The App's id, which each token's JWT names.
app_id = 123456
# The path of the App's private key, outside the Nix store and readable by its owner alone.
key_file = "~/.config/boomdrive/app.pem"
```

An account is what the runner enrolls with a control plane. A drive is
one account's body of work, `[accounts.<account>.drives.<drive>]`, and
its `repositories` are the repositories it keeps, in the order kept.
The runner keeps every drive's repositories, in the file's order.
`accounts`, each account's `drives` and each drive's `repositories` are
required, and each may be empty: a host that keeps none says
`accounts = {}`, and a drive that keeps none yet says
`repositories = []`. An account holds only its `drives` and a drive
only its `repositories` and its `cloud_id`. An account's or a drive's
name is 1 to 32 lower-case letters, digits and `-`, starting with a
letter, and a drive's name is given once on the host, across its accounts. A
repository belongs to one drive: addresses are compared without case,
and two that differ only in case, in one drive or in two, are refused
as one repository named twice. `repository_root` is an absolute path or
begins with `~/`. `fetch_interval` is `<n>s`, `<n>m` or `<n>h`. A key the
runner does not read is refused, so the file has no place for a
credential. A file written for an earlier runner is refused with what
to write instead: `views` is `repository_root` now, `fetch_every` is
`fetch_interval`, and a flat `repositories` is `accounts`, each
repository named under its drive. Nor does the file name a stream or a
kind, at its top, in an account or in a drive: those are each host's
Flume configuration, and a key naming one is refused, saying so.

A drive's `cloud_id` is the id of its drive in the cloud, as the
host's `host.toml` names that drive: a string that is not empty, which
the runner holds to no other form, since weir's reading of `host.toml`
owns it. Two drives may name one. A drive with no `cloud_id` names a
drive in the cloud only by the one it takes from the repositories the
cloud registers (below), as if its local file set it: the drive, among
those the host's attachments name, that registers more of the drive's
own repositories, both files', than every other. Where two or more
register as many and none registers more, it takes none, and where none
registers one, it takes none either. No drive is matched to a drive in
the cloud by its name: a drive `afterthought` takes the cloud drive
`Afterthought` only where that drive registers its repositories, as it
does where the runner gave them to it. A `cloud_id` that either file
sets wins, and a drive that names one takes none. The runner says what
each drive takes, and each tie, once while it stands (see
[Running on a host](#running-on-a-host)). Each launch in a drive's
repository goes to the cloud drive its `cloud_id`, else the one it
takes, names where an attachment of the host names it, and to the
host's own drive, `local`, otherwise (see
[Carrying the control plane's work](#carrying-the-control-planes-work)).
A `cloud_id` that is empty or is not a string is refused, naming its
key.

`[forge]` names the Boomdrive App, the family's one GitHub App, whose
key the runner holds on a host whose control plane does not hold it
(record 0007 as amended on 2026-11-09 and 2026-11-11). It holds the
App's `app_id`, a positive integer, and its `key_file`, the path of the
App's private key, both required and nothing else. The file holds where
the key is kept, never the key, so it still holds no credential.
`key_file` is absolute or begins with `~/`, and lies outside the Nix
store, which every user reads. The key is read at each mint, never with
the configuration, and a key file that anyone but its owner may read
refuses the mint: give it mode 0600. Beside a hosted control plane,
which holds the App and mints the host's tokens itself, `[forge]` is
refused. Where the file names no `[forge]`, the host's own git
credential helper answers every fetch.

`code_workspaces = true` asks for one VS Code workspace for each drive,
at the repository root under the drive's name,
`<repository_root>/<drive>.code-workspace`, so VS Code titles its window
`— <drive> (Workspace)`. Its `folders` are the drive's kept
repositories, each by its view's path from the root, `<owner>/<name>`,
in the file's order, set at every pass; the rest of the file, the
settings VS Code writes into it, is kept. A drive's workspace goes with
its drive: once the drive has left the configuration and no clone the
runner holds was kept for it, the runner removes the workspace, and no
other. A file there the runner cannot read as a JSON object, one with
comments in it say, is left as it is and named at every pass.
`code_workspaces` is `true` or `false`, and where it is absent or
`false` the runner writes and removes no workspace.

The local layer sets each drive's `repositories`,
`accounts.<account>.drives.<drive>.repositories`, each drive's
`cloud_id`, `accounts.<account>.drives.<drive>.cloud_id`, on a drive
the managed layer names, and in a control plane's table,
`[control_plane.<type>]`, its `partitions`, and nothing else, `[forge]` among what it may not set; each is read whole, as the managed layer's is. Its repositories
add to the managed layer's: a drive both layers name keeps the managed
layer's repositories, in their order, then each of the local layer's
the managed layer does not name, and a drive or an account only the
local layer names is declared by it, after the managed layer's. So a
control plane that drops a drive drops only the repositories it wrote.
A repository is still in one drive on the host, and a drive's name is
given once: a local layer that names a repository the managed layer
keeps in another drive, or a drive the managed layer holds under
another account, is not taken. Its `cloud_id` replaces the managed
layer's, or names one where the managed layer names none, so a host
names a drive's cloud drive with no rebuild. The local layer sets it
only on a drive the managed layer names under the same account: a local
layer that sets `cloud_id` on a drive the managed layer does not name
there, a drive only the local layer declares among them, is not taken.
Its `partitions` replace the managed layer's. A local layer a control
plane or the operator might write:

```toml
# Added to the managed layer's drive `home`.
[accounts.own.drives.home]
repositories = ["boomdrivedev/sluice"]
# The id of the drive `home`'s drive in the cloud, replacing the managed layer's.
cloud_id = "01937c3e-0000-7000-8000-000000000002"

# A drive the managed layer does not name, declared here.
[accounts.own.drives.garden]
repositories = ["boomdrivedev/timber"]
```

The managed layer may pin a key the local layer could set: `pin`, at its
top, lists keys in TOML's dotted spelling, such as
`"accounts.own.drives.home.repositories"`,
`"accounts.own.drives.home.cloud_id"` or
`"control_plane.hosted.partitions"`, or a table holding one, such as
`"accounts"`, `"accounts.own.drives.home"` or `"control_plane"`. A
pinned key the local layer sets is passed over and named, and the rest
of the local layer is taken. A pin of anything else is refused as the
managed layer's fault.

A local file that sets any other key, `repository_root`, `pin`, a flat
`repositories`, a key of an account or a drive other than `drives`,
`repositories` and `cloud_id`, or a control plane's `type` among them,
that is not TOML, or that holds a value the runner or the control plane's
implementation refuses, is not taken at all, and the managed layer is
read alone. While such a file stands, a pass keeps the managed layer's
repositories, lets go of none and sets or removes no workspace, since
the layer it could not take may name them. Removing the file lets go of
what only it named. Each pass says one line of the local file where its
reading changes: taken, with each key passed over; not taken, with why;
or gone.

The cloud registers repositories to each drive, the ones a member picks
on its page among them, and flume host keeps each drive's in its
account's `host.toml`, in the table `registered_repositories`, by the
drive's id:

```toml
[registered_repositories]
01937c3e-0000-7000-8000-000000000002 = ["boomdrivedev/sluice", "boomdrivedev/timber"]
```

The runner reads them as a third layer over the two files, in memory,
at each read of the configuration that keeps or serves repositories:
from each `<account>/host.toml` of flume's accounts folder,
`$XDG_CONFIG_HOME/flume/accounts`, else `~/.config/flume/accounts`, by
weir's reader, each key for a drive that the same file's `drives`
names, and none other. It adds repositories and takes none away. A
registered repository that a drive of either file keeps stays there.
Else it is kept in the first drive, in the file's order, that names
its cloud drive by `cloud_id` or by the cloud drive it takes, after that
drive's own repositories, in order of address; a drive that ties keeps
its own, and the other repositories of the cloud drives it ties for go
where they would go if it named none of them. Else it is kept in a drive of the
attachments' own for that cloud drive, after every drive of the files,
one for each such cloud drive in order of its id, whose launches name
that id. Such a drive is named by its first name in `host.toml`, in
lower case with each space and each `_` read as `-`, so `Fubar Drive`
is the drive `fubar-drive`, where
that is a drive's name and no other drive has it; else `drive-` and the
first eight letters and digits of its id, in lower case, so
`7c9e6679-7425-…` is `drive-7c9e6679`, then `-2`, `-3` and on where that
is taken. A repository is still kept in one drive. A registered
repository is kept as a file's is: cloned, fetched, packed, a folder of
its drive's workspace where `code_workspaces` is true, and let go as a
dropped repository is once its drive no longer registers it and no
file keeps it. The runner writes nothing for them, neither this file,
`config.local.toml`, nor any file of flume's, and keeps no copy: each
read reads each `host.toml` again. The managed layer's `pin` holds no
registered repository, since none is a key of either file. While a
`host.toml` there does not read, or its `registered_repositories` is
not a table whose every value is a list of strings, a pass keeps what
it reads and the files', lets go of none and sets or removes no
workspace, as while a local file is not taken. An entry that is no
repository's address is passed over, and holds nothing back.

## Running on a host

`boomdrive run` is the long-running process a host starts and keeps
alive. It makes a pass over the configuration at once, then one every
`fetch_interval`, timed from the start of the pass before, and reads the
file again at every pass. A pass that cannot read it names why and
does nothing else, so a file mid-edit never drops a repository. A pass:

- clones each repository the configuration names into the runner's data
  directory, `$XDG_DATA_HOME/boomdrive`, else `~/.local/share/boomdrive`,
  at `repositories/<owner>/<name>/<name>.git`, in the bare-container
  layout flume reads; or fetches the clone it has, over https, never
  prompting. Where the configuration names `[forge]`, a fetch goes
  through the App's token alone, minted for its repository and kept in
  the runner's memory until five minutes before its end, the host's own
  credential helpers emptied for that call; with no credential where
  the App is not installed on the repository or no token could be
  minted, the mint's words named after git's where the fetch fails; and
  through the host's own credential helper where it names no `[forge]`.
  A fetch that fails drops the repository's kept token. A fetch, a new
  clone's among them, still going at thirty seconds is stopped with
  everything it started, as boomdrivedev/sluice record 0109 bounds every
  try of a call to a remote. The repository is then named not fetched,
  or not cloned with nothing left, and is fetched again at the next
  pass, while the pass keeps every other repository;
- points the clone's HEAD at origin's default branch, making that
  branch at origin's tip where the clone lacks it. It moves no branch
  of the clone: it reads each at `origin/<branch>`, and the clone's own
  ref of a branch sluice keeps is sluice's copy, which sluice levels;
- keeps a view of each repository at `<repository_root>/<owner>/<name>`,
  a worktree of the clone detached at `origin/<default>`. It makes the
  view where the folder is missing and never over a folder that is
  there. Each pass moves the view to `origin/<default>`, whoever put it
  where it is, while it is detached, holds no uncommitted change to a
  tracked file, and is at a commit that `origin/<default>` holds or that
  the runner last put it at. A view on a branch, with such a change, at
  a commit of your own, or with a rebase or a bisect under way is left
  as it is. A view it leaves away from `origin/<default>` is named
  in one line, `<owner>/<name>: view left at <path>, at <commit>, <n>
  commits behind origin/<default>`, once while it stays at one commit,
  however far origin moves, and again where it comes to stand at
  another. The runner keeps its status of the views it leaves at
  `<data>/status.json` in its data directory, each with the commit it
  stands at and how far behind origin it is as of the last pass;
- lets go of each repository the configuration no longer names. It is
  never fetched again, and its clone and view are removed once neither
  holds work the forge lacks and no place the runner launched there is
  left to end; until then they are left, and what holds them is named at
  the runner's first pass and whenever it changes. While
  the runner's report holds a launch at a place there whose status, as
  last carried, Flume still lists and has not read tidied or gone, the
  repository is drained: nothing more is launched in it, and its place
  is followed to its end through its clone;
- where `code_workspaces` is true, keeps each drive's VS Code workspace
  at `<repository_root>/<drive>.code-workspace`, writing it only when its
  `folders` are not the drive's kept repositories, whole and renamed
  over the old one, and removes the workspace of a drive that has gone
  with its last clone;
- packs the clones itself: git's own collection is off in every clone,
  `gc.auto` at `0` and `maintenance.auto` at `false`, so no fetch or
  commit there starts one.
  Once every repository is kept, the pass packs each kept clone holding
  more than 6,700 loose objects or more than 50 packs, git's own bounds,
  dropping only what nothing of the clone reaches past two weeks,
  touching no ref, log or worktree, and saying `<owner>/<name>: packed
  <n> loose objects and <m> packs`. It holds no lock while it packs, so
  no launch waits on it, and a dropped repository's clone is not packed.

The status also names each kept repository whose clone the last pass
that tried it could not make, configured or registered, with the words
the pass named it with, `<owner>/<name>: not cloned: <why>`, git's then
the mint's where a mint was refused. An entry leaves once the clone is
made or the repository is no longer kept; a fetch that fails leaves it
as it was.

`boomdrive status` prints the runner's status, one line for each view
the runner leaves, in the pass's words, with the count as of its last
pass, then one line for each repository not cloned,
`<owner>/<name>: not cloned: <why>`; `boomdrive status --json` prints it
as one JSON object,
`{"left":[{"address":…,"view":…,"at":…,"behind":…,"default":…}],"not_cloned":[{"address":…,"why":…}]}`,
with no `not_cloned` where none is. It
reads the status alone, never git or the forge, takes no lock and writes
nothing, so it answers while the runner runs. It exits 0 where it
printed the status, 1 where the runner has written no status it can
read, naming the file and why, and 2 where `HOME` is unset or for a
usage error.

The runner says each thing it does or names as one line on standard
error, `<owner>/<name>: <words>`. A pass in which nothing changed says
nothing. Told of a landing, it keeps that one repository at once,
between passes or between two repositories of a pass. Sent SIGTERM or
SIGINT, it ends each call to a remote it has in flight, a clone's fetch,
or weir-branch's fetch or push of a state repository, as the call's
limit would, asking it to end and killing it two seconds later with
everything it started, and begins none after. The repository is named
not fetched, or not cloned with nothing left, or the partition unread or
its report unsent, with the words `<call> with <remote> was stopped as
its caller asked`, and the next start fetches or pulls it again. The
runner then stops before the next repository it would keep or pack, lets
each part of its control plane end the pass it has in hand, and exits 0.
It opens no listening socket: every connection it makes is outgoing.

Every process the runner starts, git, Flume, sluice, millpond, crew,
each tool's `--version` and the host's credential store among them, runs
in a process group of its own, which ends with the runner. Each has its
record in `children/` of the runner's data directory, written before its
program runs and removed once its group has ended, and the runner runs at
most 64 at one time, a process past that waiting for one to end. When
the runner ends, by its stop or at the end of `run --once`, it ends each
process it started that still runs, giving its group two seconds, and
waits for it, so none outlives it. A start sweeps what an earlier runner
left: once it holds the data directory, and before its first process, it
ends each group whose record names a runner that has ended, where the
group's leader still runs as the record was written, and removes each
record of a runner that has ended, signalling no other process.

Where the configuration names a control plane, each part of it, a crew
partition or a hosted partition, runs its control passes on its own,
on a thread of its own from the end of the first keeping pass: on its
own timer, at once when its control plane wakes it, and saying its own
reach. No part's pull, act, command or report waits on another part's,
or on a keeping pass. Each line the runner says of a part's pass names
its label after `boomdrive:`, as `boomdrive: <label>: <words>`, or
begins with the id of the want it is about. What the parts share on the
host is a clone, which the keeper keeps and a launch goes into in turn,
the report file, each part saving its own share of it, and Flume's
room. A hosted partition is an account's enrollment, so the drives of
one hosted account share that account's connection, in the order its
control plane gives their work.

crew runs no service, so a crew partition runs crew's own command,
`crew _reported <label>`, after a report whose commit to its runner
branch adds, changes or removes a place, and after its first report of
each start. crew's command asks for the landing of each proven bolt that
is not held. The partition runs it on a thread of its own, one run at a
time, so no report, launch or act of any partition waits on it. It runs
`crew` on the runner's `PATH`, in a process group of its own, stopped at
five minutes or at the runner's stop with everything it started. A
failed run is said once for each cause, as `crew: crew _reported <label>
<words>; it runs again after the next report`, and is run again after
each report until it succeeds.

The runner keeps no watch over Flume's places, and runs no `flume
settle`. Flume's resident, `flume host`, keeps that watch: it settles
the places at each change it hears from sluice's resident, and a minute
after its last settle. On a host on the set, Flume's own module runs it
as the user's service, the launchd agent `flume-host` on nix-darwin and
the user unit `flume-host` on NixOS.

Each pass ends, before its thread waits, with millpond's tick of each
inbox the configuration's `inboxes` names, `millpond tick --inbox <name>
--json`, in that order, once and awaited: a keeping pass on the
runner's loop, and each part's control pass on the part's thread. A
file that names no `inboxes` runs none. The first keeping pass, which
each part's first control pass follows at once, shares their ticks. No
two passes tick at once: a pass that ends while another's ticks are
under way shares them, and waits for nothing. A keeping pass whose
reading of the configuration failed ticks all the same, the inboxes of
the last reading, and a runner told to stop begins none. millpond
decides what a tick runs, and the runner reads nothing of its answer.
It says one line when an inbox's tick is refused or gives no answer,
and one when millpond ticks it again, and no tick stops a pass. The
set's modules write no file of the runner's and no `inboxes`. On a host
on the set, they install millpond with the set's switch and write
millpond's own host configuration from
`services.boomdrive.millpond.settings`, linked at
`~/.config/millpond/config.toml`, and the service manager ticks each
inbox it names once a minute, in the job `boomdrive-millpond-tick`, or
from millpond 0.6.0 on keeps `millpond host` running, as
**Installing with nix** says.

`boomdrive run --once` makes one pass and exits, 0 when every git call
succeeded and 1 when one failed, or a workspace could not be read or
written. A repository left by rule, for a folder of the user's or work
the forge lacks, is not a failure, nor is a workspace left because the
runner cannot read it. Where
the configuration names a control plane, `--once` makes one control
pass of each part after the keeping pass, side by side, and exits 1 too
when no part both pulled and reported. A part that could not be read
while another reported, or a tool a pass could not run or read, is
named, and is not a failure. `--once` ticks each inbox once, after its
passes, and a tick millpond refused or gave no answer to is named, and
is not a failure either. `--once` stops on SIGTERM or SIGINT as
`run` does, ending each call to a remote in flight and beginning none
after; once stopped it keeps no further repository and begins no part's
pass and no tick, lets each part end the pass in hand, says
`boomdrive: stopped`, and exits 1.

Each keeping pass, before the give and before it keeps a repository,
reads the registered repositories over the configuration (see
[The configuration](#the-configuration)), and so does each landing's
keep and each control pass; only the keeping pass says the layer's
lines, each once each way. It says `boomdrive: the cloud drive <id> is
kept as the drive <drive>, for the repositories registered to it` at
the first pass that keeps a drive of the attachments' own, and again
only where its name changes; `boomdrive: <file>: the registered
repositories are not read, so nothing is let go: <why>` for each
`host.toml` that does not read, where its why is not the one last said
of it; `boomdrive: the registered repositories are read again` once
every file reads after one did not; `boomdrive: <file>: the cloud
drive <id> registers <entry>, which is no repository's address, so it is
passed over` once while that entry stands; `boomdrive: the drive <drive>
takes the cloud drive <id>, which registers its repositories` at the
first pass where a drive takes that id; `boomdrive: the drive <drive>
takes the cloud drive <id> no more` at the first where it takes none
and ties for none; and `boomdrive: the cloud drives <id>, <id> register
as many of the drive <drive>'s repositories, so it takes none and flume
host is given nothing: name one as its cloud_id`, each id in order, once
while those ids tie for the drive, and again once they change and still
tie. While a `host.toml` does not read, nothing is said of what a drive
takes, and nothing said of it is forgotten.

While a `host.toml` does not read, or its `registered_repositories` is
not a table whose every value is a list of strings, or a drive ties,
the keeping pass gives flume host nothing, no ask at all, so flume host
keeps what it was last given and no registration is withdrawn for what
the runner could not read or could not choose; the first pass after,
where every file reads and no drive ties, gives as a keeping pass does.
The runner keeps no state of what a drive takes: it reads it from
`host.toml` again at each pass. It reads and writes no
`<data>/drive-links.json`, and a file of that name that an earlier
runner left in its data directory is read by none.

Either form refuses to start, exiting 2 and touching nothing, when
`HOME` is unset, the configuration cannot be read, or another runner
holds the data directory: one runner keeps a data directory at a time.
It also refuses, exiting 2, when git is missing or older than 2.48,
which it asks through its own children once it holds the data
directory: a runner refused for its git has made its data directory,
its lock and `children/`, and nothing more.

The host's service manager keeps `boomdrive run` alive: launchd's
`KeepAlive` on a Mac, `Restart=always` in a systemd user unit on a box.
An exit 2 means the host needs fixing, and the service manager's
throttle keeps it from spinning.

## Giving every tool its forge token

Every tool on a Boomdrive host takes its forge token from the runner
(record 0007 as amended on 2026-11-09, 2026-11-11 and 2026-11-18; record
0053; core.33).
`boomdrive forge-token [--config <file>] <get|erase>` speaks git's
credential-helper protocol, reading the configuration as `run` does, its
local layer over its managed one:

- `get` reads git's `protocol`, `host` and `path` from standard input,
  passing over every other key. For `https`, `github.com` and a
  repository of a drive the host serves, it mints a token from the App's
  key `[forge]` names, for that repository alone, by two calls to
  GitHub's API, each stopped at ten seconds. It answers on standard
  output alone:

      username=x-access-token
      password=<token>
      password_expiry_utc=<its end, in seconds since the epoch>

  Each `get` mints in its own process and keeps the token no longer: its
  asker keeps what it was given. git sends the path only where
  `credential.useHttpPath` is set.
- `erase` reads what it is sent and answers nothing. Since no process
  keeps a token it gave, it drops nothing and revokes nothing at GitHub,
  and the next `get` mints afresh, never giving the erased token.
- Any other operation, `store` among them, is a usage error.

A refusal is one line on standard error, `boomdrive forge-token:
<words>`, and nothing on standard output, which git reads as the
protocol, so the command takes no `--json`. It exits 1 for a request it
will not answer: another protocol or host, no path, a repository of no
drive the host serves, or one the App is not installed on, saying to
install the App there; or GitHub's refusal or silence, naming the call.
It exits 2 for a host to fix: a configuration it cannot read, no
`[forge]`, or a key file that cannot be read, that others may read, or
that holds no RSA private key in PEM. No token reaches a file, the data
directory, a log or standard error.

A repository whose account is served by a hosted control plane takes
its tokens from that plane, which holds the App; any other repository's
are minted from `[forge]`, and a host whose every account is under a
hosted control plane holds no App's key. For such a repository `get`
reads and checks git's request as above, then asks the hosted control
plane for the repository's token, by one request of version 5
of its protocol to `runner/forge-token`, under the key of a partition
served the repository, each such partition asked in its table's order
until one gives it, the asks together stopped at twenty seconds. It
gives the token in the same three lines, and keeps it no longer.
`[forge]` is refused beside the hosted control plane, and not read. A
`get` the control plane answers that the App's installation does not
cover the repository exits 1, saying to install the App there, with the
control plane's words; any other refusal exits 1 with the hosted
implementation's words, the control plane's as given; and one where no
partition served the repository has its key in the host's store exits
2, naming the command that enrolls each such partition. `erase` answers nothing, as on any
host.

The running runner's own fetches take their token the same way: on a
host whose control plane holds the App, each fetch of a served
repository is given the control plane's token, kept in the runner's
memory as a minted token is, until five minutes before its end, the
control plane's word that the App's installation does not cover a
repository for fifty-five minutes, and a refusal not at all.

The set's sluice takes no token from it yet. It reads a credential
command, `[forge] credential`, as every sluice from v0.84.0 does
(boomdrivedev/sluice record 0108), but the Boomdrive module does not
yet give it `boomdrive forge-token` and the App's id. Once it does, a
host writes no credential command of its own (core.57). Until then a
host keeps sluice's own `[forge] key`.

## Which channel each host takes

The flake has two channels in timber, beta and stable, which its
policy, `.config/timber.toml`, holds. beta takes each version that the
flake's gate landed. stable moves only by a promotion that a member's
passkey signs, never a host's key, so no agent on a host can move it,
and it does not move until the flake's policy names the person as its
approver (`the-persons-machines-take-beta-and-other-peoples-take-stable`).

The person's own machines take beta. crew pins the flake's beta
(`crew-follows-each-set-release-by-an-update-place`), and the repository
that keeps the person's machines pins crew's beta and orders them, one
after another. The flake's policy names none of them
(`no-private-text-or-real-host-name-in-the-repository`).

Another person's host takes stable. `install.sh`'s GitHub release, from
which the install below is served, follows the flake's stable
(`the-flakes-github-release-follows-its-stable`), and a host that runs
crew takes crew's stable, the tag of GitHub's latest release of crew.
Once crew goes, such a host pins the flake's stable. The nix project's
test holds the flake's policy to what these three paragraphs say of it
(`nix/tests/channels.nix`).

No machine's deployer reads the boot or the cloud: each machine takes
the version its channel names.

## Installing on a Mac in one command

Each release has `install.sh` beside it, which GitHub serves at
`https://github.com/boomdrivedev/boomdrive/releases/latest/download/install.sh`
and at `releases/download/v<version>/install.sh`. The script names no
version of its own (`no-file-of-a-tree-carries-a-version`): it adds the
set at the tag of the release that GitHub marks latest, which it asks
GitHub for once, or at the tag that `--version <tag>` names, so
`releases/download/v<version>/install.sh` too adds the latest release
unless given `--version v<version>`. Where GitHub does not answer, or
names no tag, it stops before it installs anything, naming the address
it asked and `--version`. The cloud's page shows its command, with the
cloud's address and a one-time code:

    sh -c "$(curl -fsSL https://github.com/boomdrivedev/boomdrive/releases/latest/download/install.sh)" install --yes --cloud <address> --code <code>

It runs on macOS on Apple silicon. Where the host has no Nix, it
installs Nix with Nix's own installer, at the release and digest it
pins, and sets Nix to use the family's cache; where Nix does not use the
cache, it adds the cache's two lines to Nix's configuration and restarts
Nix's daemon. It says first what it adds, asks before each, and `--yes`
answers yes. It then adds the set at that tag to the person's
Nix profile with one `nix profile add`: flume, sluice, herdr with its
plugins, Rollway, and git. It adds no runner and no crew: a host that runs crew
takes crew's flake, `github:boomdrivedev/crew`, at crew's stable, the
tag of GitHub's latest release of crew, which carries crew and the
runner (`a-host-that-runs-crew-takes-the-boomdrive-crew-flake`;
`the-persons-machines-take-beta-and-other-peoples-take-stable`).
Given `--cloud` and `--code`, which it takes together or not at all, its
last command is `flume host attach --cloud <address> <code>`, with the
profile's own flume, and its exit is the attach's; no other program it
runs has the code. Given neither, it attaches nothing, and names
`flume host attach` for the cloud and crew's flake at crew's stable, the
tag of GitHub's latest release of crew, for a host that runs crew. It
stops, installing nothing and spending no code, on Linux, where
`services.boomdrive` sets up the set, where flume's file,
`~/.config/flume/config.toml`, links into the Nix store, since the
host's Nix configuration sets up the set, and where the person's Nix
profile holds an element of another release's set, naming both versions
and `install.sh --uninstall`. Where the profile holds the set of the
tag it adds, it adds nothing and goes on to attach.

`install.sh --uninstall` takes out what an install added, and nothing
else, and asks GitHub nothing:

    sh -c "$(curl -fsSL https://github.com/boomdrivedev/boomdrive/releases/latest/download/install.sh)" install --uninstall

It takes out of the person's Nix profile, with one `nix profile remove`,
each element of `github:boomdrivedev/boomdrive/v<version>`, of any
release, that is one of the packages an install adds or an earlier
release's install added, `boomdrive` and `crew` among them, and the git
whose nixpkgs is the one that the set's flake locks; a git or a crew
from any other source stays. Before any element, it boots out each
launch agent that an earlier release's `boomdrive setup` loaded, the
runner's and sluice's daemon's, and removes its plist. It names each
element and agent first, and asks, as the install does, `--yes`
answering yes. It keeps Nix, the cache's lines in Nix's configuration,
each tool's data and settings, and the person's repositories, and says
so. A host that an earlier release's install set up takes a new release
by the new release's `install.sh --uninstall`, then its install.

## Installing with nix

The flake at this repository's root, `github:boomdrivedev/boomdrive`,
gives the family's host tools pinned together, for `aarch64-darwin`,
`aarch64-linux` and `x86_64-linux`:

- Flume, at a release tag through its own flake, with its herdr plugin
  from its tag; `default` is Flume, the set's resident. Its own package
  names no version, so the set's Flume is that package given its tag's
  version by its `withVersion`, with `flume.version` beside its binary,
  which Flume reads for its version
  (`a-tool-reads-its-version-from-the-package-that-installed-it`);
- sluice, the finished file of its release on GitHub for the computer's
  system, an input that the flake's lock names by its hash, compiled
  nowhere here
  (`the-flakes-set-is-each-tool-at-a-release-tag`), with
  `sluice.version` beside its programs. Its module and its plugins come
  from its source at the same version, and the flake's test fails where
  the file and the source name two;
- herdr, through its own flake at the release Flume's tag pins, which
  Flume's terminal profile was checked against, and `herdr-plugins`,
  Flume's and sluice's herdr plugins in one package;
- Rex, the other terminal Flume drives, through its own flake by the
  URL its release keeps for good, the one Flume's tag locks, which
  Flume's Rex profile was checked against. Rex publishes no source, so
  its flake packages Rex's release binary, and the set's Rex moves only
  with the set's Flume;
- worktrunk, through its own flake at the release sluice's tag pins,
  which sluice's worktree driver was checked against;
- timber, which delivers what the merge queue lands, the finished file
  of its release, as sluice is, with `timber.version` beside its binary,
  and its module and its herdr plugin, `timber-herdr-plugin`, from its
  source at the same version;
- boom, the ledger of the claims a project makes about itself, through
  its own flake at its release tag, given its tag's version by its
  `withVersion`, as Flume is, with its Claude Code plugin,
  `boom-claude-plugin`, from the same tag at boom's revision;
- millpond, through its own flake at its release tag;
- headwater, which sees each release newer than what a repository pins,
  through its own flake at its release tag, that flake's own package,
  which names no version, its git crates fetched by their hashes, with
  its Boomdrive plugin, `headwater-boomdrive-plugin`, `plugins/boomdrive`
  of the same tag at the tag's version, as Rollway's is: millpond's
  adapter `headwater` and Flume's kind `headwater/bump`;
- Rollway, the family's planning tool, which runs on each host as a
  command line, through its own flake at its release tag, `rollway`
  that flake's own package, unchanged, with its Boomdrive plugin,
  `rollway-boomdrive-plugin`, `plugins/boomdrive` of the same tag at
  Rollway's version: Flume's kind `rollway/plan`;
- Ghostty, from the flake's nixpkgs at the release Flume's window
  profile was checked against: built from source on Linux, and on
  macOS, where nothing builds its app from source, Ghostty's own
  release as nixpkgs' `ghostty-bin` gives it;
- SecretSpec, from the flake's nixpkgs, which reads each key a host
  holds for a reader or an MCP server, by name, from where the host
  names
  (`secretspec-reads-each-key-a-host-holds-for-a-reader-or-an-mcp-server`);
- the Boomdrive launcher, `boomdrive-launcher`, of this tree: a
  menu-bar app, `Boomdrive`, on macOS and a desktop entry on Linux,
  which runs `flume open` to show the host's agents;
- the set's marketplace of Claude Code plugins,
  `boomdrive-claude-plugins`: a marketplace named `boomdrive` holding
  every Claude Code plugin the set's tools ship but boom's, each from
  its tool's tag and at its version: Flume's `flume`, sluice's `sluice`
  and `sluice-board`, worktrunk's `worktrunk`, and timber's `timber`,
  which keeps a session in a timber repository publishing only through
  `timber publish`;
- `boomdrive`, the runner, built from this tree. The set runs no runner
  (`a-host-has-no-runner`): no module installs it, and the install adds
  none. It stays an output so crew's flake takes it from here, and the
  family's cache holds it
  (`boomdrives-flake-builds-the-runner-for-crews-flake`).

The set holds nothing of crew's: no crew, none of crew's companions,
Pending You, Plannotator or plannotator-tui, and no portless. A host
that runs crew takes crew's flake, `boomdrive-crew`, which carries them
with the runner (`a-host-that-runs-crew-takes-the-boomdrive-crew-flake`).
Each tool reports its release's version. nixpkgs builds nothing for an
Intel Mac, so the flake gives it nothing. git alone is the host's own.

To put Flume, sluice, herdr and the set's herdr plugins in your profile:

    nix profile add github:boomdrivedev/boomdrive#flume github:boomdrivedev/boomdrive#sluice github:boomdrivedev/boomdrive#herdr github:boomdrivedev/boomdrive#herdr-plugins

`herdr-plugins` holds Flume's and sluice's herdr plugins in one package,
at `share/herdr/plugins/flume` and `share/herdr/plugins/sluice`, and its
version is this tree's, the release's. Each plugin's own package has
`bin/open.sh` at its top, so one profile cannot hold the two side by
side; herdr's own `herdr plugin link` links each from the profile. The
same line may add `github:boomdrivedev/boomdrive#ghostty`,
`github:boomdrivedev/boomdrive#rex`,
`github:boomdrivedev/boomdrive#worktrunk`,
`github:boomdrivedev/boomdrive#timber`,
`github:boomdrivedev/boomdrive#boom`,
`github:boomdrivedev/boomdrive#millpond`,
`github:boomdrivedev/boomdrive#headwater`,
`github:boomdrivedev/boomdrive#rollway` and
`github:boomdrivedev/boomdrive#secretspec`.

An older nix spells it `nix profile install`. nix asks whether to
accept the flake's `nixConfig`, which names the family's cache,
`boomdrive` on Cachix, and its key: answer `y`, and `y` again to keep
the answer, and the binaries come from the cache. nix uses a
substituter a flake names only for a trusted user, or where its
daemon's `trusted-substituters` names it, so anyone else trusts the
cache in the host's nix settings, as below.

A host's configuration takes the flake as an input, and nix reads no
input's `nixConfig`. So a host that wants the binaries trusts the
family's cache in its own nix settings:

```nix
nix.settings.extra-substituters = [ "https://boomdrive.cachix.org" ];
nix.settings.extra-trusted-public-keys = [ "boomdrive.cachix.org-1:vHLgmasPg2jKqkvPXWOOrYzspoGL2xxsW4fAuHBtiag=" ];
```

Where nix-darwin does not manage nix, the same two settings go in nix's
own `nix.conf`. Leave the flake's `nixpkgs` its own: the packages are
made with it, so they are the store paths the cache holds. A host that
makes it follow its own, `inputs.boomdrive.inputs.nixpkgs.follows`,
changes every one of them, and builds them all.

A host that trusts no cache, or declines nix's question, gets the same
packages, built from the source the flake's lock names, at the same
store paths. So does a host whose path the cache no longer holds.
Distrust costs only the time to build. Three tools are never built:
such a host downloads sluice's and timber's files from their releases on
GitHub, each checked against the hash the flake's lock names, and Rex,
which publishes no source, as its release binary from where Rex's flake
names.

The flake at `main` moves with each change that lands. On each landing
of `main`, the workflow `timber`, whose one step is timber's action, runs
timber's publish, which names and
tags each version of the set, `v<version>`, from the Conventional
Commits since the newest tag, on the commit of `main` that landed
(`a-versions-tag-names-the-commit-that-main-landed`), and then timber's
follow of each version it named. The two files of a version of the set, `install.sh`
and `versions.json`, are built by the checks of the merge, on GitHub, and
the publish takes them from timber's store.
timber's policy declares three components. The flake, `flake`, is
every path of the tree but the site's, `site/`, `site-address/` and
`.github/workflows/pages.yml`, the policy library's, `policies/`, and the
pool's template's, `templates/` and `.github/workflows/pool-images.yml`,
so a landing that changes only those makes no version of the set and is
in none of its notes. The site, `site`, has versions of its own, `site-v<version>`, which timber
publishes and deploys nowhere: the workflow `pages` publishes the site.
The template, `aws-codebuild`, is the two CloudFormation templates by
which a team makes a pool on AWS CodeBuild in its own account, each of
its versions tagged `aws-codebuild-v<version>`
(`templates/aws-codebuild/README.md`). The policy library is the recommended policy and the
format every policy is written in (`policies/README.md`), and no version
of it is published from here. No file of the tree names a version
(`no-file-of-a-tree-carries-a-version`): every build of the runner, by
cargo or by the flake, names its root tree and its build, by weir's crate
`weir-git-tree`, as `cargo run -p boomdrive-program -- --version` prints
them, and never a commit. So two commits with one tree give one runner,
which the task `nix:tree`, in no gate and run by its name, builds at two
such commits
(`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`).
A flake that pins the set gives the set's modules its tag with
`lib.pinnedTag`. Each release has its notes, and each release of the flake reaches the
family's cache through the workflow `cache`, which starts once the run of
`timber` that published the release passed, so the cache is built once for
it; a prerelease, and a
landing that makes no version, builds nothing.
`devenv shell -- release-preview` shows the notes of the commits since
the newest tag, headed `Unreleased`, since timber's publish names the
version. To stay on one set, pin a tag,
`github:boomdrivedev/boomdrive/<tag>`, each of whose `cache` jobs passed
in the run of `cache` named for its commit, which prints `success` for each
of them:

    gh run view --repo boomdrivedev/boomdrive "$(gh run list --repo boomdrivedev/boomdrive --workflow cache.yml --limit 200 --json databaseId,displayTitle --jq "map(select(.displayTitle == \"cache $(gh api repos/boomdrivedev/boomdrive/commits/<tag> --jq .sha)\"))[0].databaseId")" --json jobs --jq '.jobs[] | "\(.name): \(.conclusion)"'

That run's job `boot (aarch64-linux)` boots a NixOS system with
the module on `aarch64-linux`, its guest emulated on GitHub's arm runner:
the set's user lingers, the user units of `flume host` and sluice's
daemon start with no login and stay up, and each tool of the set
answers its version. The boot also starts one place with the set's
Flume, on a repository of the box's own: its agent is Flume's stand-in
for Claude Code, under an account that names it as a host's account
names Claude Code, a Nix wrapper first on the account's `PATH`, while
the user's own `PATH` finds another `claude` first, and the user logs
in by zsh under NixOS's own startup files. The boot passes only once
the place's one stage ends delivered at its first start
(`the-boot-starts-a-place-before-a-set-reaches-a-box`). A NixOS host
pins a tag whose boot passed.

A release's notes, which git-cliff renders under `cliff.toml`, name,
after git-cliff's groups of its commits, each step that a host takes by
hand to move to it, under **Moving a host**, and under **Tools** say
that each tool of the set, its version and the SemVer range of its
versions that the set runs with are in `versions.json`, beside
`install.sh`. Each release attaches `versions.json` beside `install.sh`,
one line of JSON that lists each tool of the set with its `version` in
the set and its `requires`, the range of the tool's versions that the
set runs with, in Cargo's version-requirement syntax, and names no
runner:

    {"boom":{"requires":">=0.46.0, <0.48.0","version":"0.47.0"},"flume":{"requires":">=0.60.1, <0.63.0","version":"0.62.1"},...}

A reader takes a range with a SemVer library, as the `semver` crate
reads it, and parses none by hand: a host's boom 0.46.1 is in boom's
range above, and its flume 0.60.0 is not. The flake's `lib.versionsJson`
makes the file from `lib.versions`, only where every system gives each
tool a version and a range, and the same ones, and fails otherwise,
naming the tool, so no one writes it by hand; `nix:test` gives it to
`boomdrive-versions`, which reads each range with the `semver` crate and
holds it to the set's version
(`each-release-names-each-tools-version-range`). A step comes from
its commit's footer `Host-move`, one footer for each step, whatever the
commit's type, and the notes give it with a link to its commit:

    fix(nix): the set takes Flume v0.39.0

    Host-move: Run flume host attach again on each host.

A change that moves a tool's tag names in such a footer each step that
the tool's release asks of a host. A change that moves sluice or
Flume to a breaking release names one: with
no submission queued and no place open, the host empties the earlier
release's state, then installs,
and every host that serves the same repositories through sluice moves
with it (`an-upgrade-of-flume-or-sluice-starts-with-no-state`). sluice's
state is `~/.local/state/sluice`, each repository's `<repository>.git/sluice`
folder and its `refs/sluice/*`, and the `checks/` and `servers/`
folders of its herdr plugin under
`~/.local/state/herdr/plugins/agentplot.sluice/`; Flume's is `~/.local/state/flume` and its
places under `~/.local/share/flume/places`. A reset empties each of
these folders and keeps the folder itself, which a host's layout can make
a link to another disk, and deletes the `refs/sluice/*` refs. A tool's
version is the tag that the set's lock pins it at, from the flake's
`lib.versions.<system>`, and its range runs from the oldest release of
the tool that the set runs with to below its next breaking release after
the set's version, from `nix/tool-requirements.nix`, which the change
that moves the tool's tag sets.

A host's configuration imports its platform's module,
`darwinModules.default` for nix-darwin or `nixosModules.default` for
NixOS, and turns on the set's switch, `services.boomdrive.enable`:

```nix
{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    nix-darwin = {
      url = "github:nix-darwin/nix-darwin";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    boomdrive.url = "github:boomdrivedev/boomdrive";
  };

  outputs =
    { nix-darwin, boomdrive, ... }:
    {
      darwinConfigurations.host-a = nix-darwin.lib.darwinSystem {
        modules = [
          boomdrive.darwinModules.default
          {
            # The rest of the host's configuration, system.primaryUser among it.
            services.boomdrive.enable = true;
          }
        ];
      };
    };
}
```

The set's switch runs no runner
(`the-sets-switch-runs-flume-host-and-sluices-daemon-and-no-runner`).
It turns on, by default, Flume's module, whose service runs
`flume host`, Flume's resident, sluice's module with its daemon,
`services.sluice.daemon.enable`, so sluice's own module keeps
`sluice daemon` running, timber's module, and each switch of the
Boomdrive module's own: herdr, Ghostty, Rex, worktrunk, millpond,
headwater, Rollway and the launcher. Each tool keeps its own switch, and
a host's own value wins.
`flume host` and sluice's daemon are services of the set's user: the
launchd agents `flume-host` and `sluice` of `system.primaryUser`'s login
on nix-darwin, and the systemd user units `flume-host.service` and
`sluice.service` of `services.boomdrive.user` on NixOS, where the set's
switch makes that user linger, so the user's manager runs both from
boot on a host no one logs into (`the-service-manager-starts-each-resident`).
Flume reads each submission from sluice's daemon, and a read of sluice's
starts no host process.

The set's switch also keeps the server of each other tool that has one
running, as that user: `timber serve` as `timber-serve`, and, where boom
is on, `boom host --managed` as `boom-host`, from boom's first version with
`--managed`, which the set's boom is not yet. With checks that use a
tool's server, install the service: a check in the merge queue's sandbox
can't start a server that isn't running. Each starts at the sign-in, on
NixOS at boot, and again whenever it ends, but boom's not where it exits 0,
by which it says that a newer `boom host` has run on the computer. A switch
that changes the tool starts it anew once. On a Mac each writes
`~/Library/Logs/<job>.log`, and on NixOS the user's journal. A host turns
one off alone:

```nix
services.boomdrive.servers.timber.enable = false;
```

A computer that has the set already gets one more process at its next
switch, timber's, and a second where boom is on, once the set's boom knows
`--managed`. At rest each only waits for a question. timber's server before
0.33.0 ends after ten idle minutes and is started again.

The switch declares no option of a runner's:
`services.boomdrive.package`, `accounts`, `settings`, `logFile`,
`dataDir` and `cloneDirs` are not declared, so a host that sets one
fails evaluation by nix's own words, which name it.

The module brings Flume's, sluice's, timber's and boom's own modules,
`services.flume`, `services.sluice`, `services.timber` and
`services.boom`, each from its tool's flake at the tag this flake names,
and the flake gives each again as `darwinModules.<tool>` and
`nixosModules.<tool>`. A host that also imports timber's or boom's
module from that tool's own flake takes it once. Each but boom's writes
its own tool's file from its `settings`, each key as that file names
it, and links it at the tool's own path, `~/.config/flume/config.toml`,
`~/.config/sluice/config.toml` and `~/.config/timber/config.toml`.
timber's file is written from `services.timber.settings`, and holds its
header alone where the host sets none, which binds as no file does. A
file of your own there is moved once to `config.toml.before-nix`, so
move its values into the tool's `settings` in the switch that takes this
flake. Without the set's switch, the module turns on none of the three,
nor sluice's daemon: a host turns on each it wants by that tool's own
`enable`, its package the set's.

On nix-darwin, each switch signs a copy of flume at
`/Library/Application Support/Boomdrive/flume`, as root and before
nix-darwin loads its agents, with a code-signing identity the host makes
once, `Boomdrive runner`, kept in its System keychain, and names the
build it was made from in `flume.source` beside it. It keeps
`flume.version` beside the copy, the same bytes as the one beside the
package's flume, so the copy gives the version its package installed
(`a-tool-reads-its-version-from-the-package-that-installed-it`), and on
the same build it writes that file alone where it differs. `flume host`'s
agent runs that copy where it is of the agent's own package, so macOS
asks once for what `flume host` reads, and a later build asks nothing
again (`on-macos-flume-hosts-service-runs-a-signed-copy`). Where the
copy could not be signed, or its version file not kept, the agent runs
the package's own flume and the switch says why. Every other key of the agent is Flume's module's own.
A host that holds the identity from an earlier release keeps it, and the
runner's old copy, `/Library/Application Support/Boomdrive/boomdrive`,
stays where it is.

boom's switch, `services.boom.enable`, is the host's alone, with the
set's switch or without: the set's switch does not turn it on. With it
on, boom's own module puts boom in the system profile, links its Claude
Code plugin there at `share/boom/claude-code`, and puts that folder on
each login's `CLAUDE_CODE_PLUGIN_DIRS`, once and ahead of any paths of
yours, so every session, an agent Flume starts or your own, loads the
plugin beside the boom of its release. The set's marketplace does not
list boom's plugin, and the Claude Code step below neither installs it
nor removes it. `services.boom.package` and `services.boom.plugin` are
the set's `boom` and `boom-claude-plugin` by default, the paths the
family's cache holds; a host gives its own, of one version, which boom's
module requires, or `null` for none. boom makes its own store when it
first runs, and its settings are yours to write; the module writes no
file of boom's:

```nix
services.boom.enable = true;
services.boom.plugin = null;    # a host whose Claude Code loads boom's plugin its own way
```

With boom's switch on, the set names `BOOM_DRIVE` in
`services.flume.settings.agents.drive_variables`, Flume's `[agents]`
table for every agent on the host, so Flume sets it to the place's drive
at each agent's start, and each agent Flume starts, and boom's plugin's
hooks in it, reads and writes boom's records of its place's drive,
`local` for a place of `local`
(`flumes-agents-take-booms-drive-variable-where-boom-is-on`). A host's
own list replaces the set's whole, `[ ]` giving none, and every other
key of its `agents` stays beside it. Flume refuses each stage of an
account whose `env` gives `BOOM_DRIVE`, naming the variable, the
account and the layer: drop it from the account's `env`, or give the
host's own list:

```nix
services.flume.settings.agents.drive_variables = [ ];    # a host whose agents get no drive variable
```

Wherever the set installs Flume, with the set's switch or without, the
set gives Flume's configuration `[set]`, by `services.flume.settings.set`:
`version`, the set's version, such as `0.55.9` for the release
`v0.55.9`, and `[set.tools]`, one key for each tool the set carries,
each that tool's version, such as `boom = "0.47.0"`. No file of the tree
names a version (`no-file-of-a-tree-carries-a-version`), and a flake
knows its revision but never its tag, so the set's version comes from
the flake that pins the set: it fills `services.boomdrive.version` with
the tag that its own lock pins the set at, read by the set's
`lib.pinnedTag`, and the set gives that tag without its `v`. Each tool's
version is the tag that the set's own lock pins the tool at, as
`lib.versions` gives it, each in the form Flume's `[set]` takes
(`the-set-gives-flume-its-versions-in-host-set`). Where a flake points an
input of the set's, such as `sluice` or `sluice-aarch64-darwin`, at another
file than the set's lock names, the set cannot know that file's version: it
names none for the tool, here, in its package and in its plugins, and the
evaluation warns, naming the input. Such a tool then counts as older than
any that names a version. flume host tells the
cloud both at each connection, so Machines shows the set's version and
the machine's own page each tool's, from the Flume release that reads
them; the set's Flume passes over `[set]` until then
(`flume-reads-the-sets-versions-from-its-managed-layers-set-table`). A
host does not give them: its own value that differs from the set's fails
evaluation, and its `lib.mkForce` alone overrides it. A flake that gives
no tag, such as one that pins the set by a revision, gives no `[set]`,
and neither does a Mac set up by the install alone, so its flume host
tells Flume's version alone:

```nix
services.boomdrive.version = boomdrive.lib.pinnedTag ./flake.lock "boomdrive";    # the flake that pins the set gives its tag
services.flume.settings.set.version = lib.mkForce "0.55.9";    # a host that names the set's version on purpose
```

Each tool's module puts its tool in the system profile, the set's unless
the host gives its own. A host that installs its own Flume, sluice and
timber says so in each tool's `package`, `services.flume.package`,
`services.sluice.package` and `services.timber.package`, `null` for
none:

```nix
services.flume.package = null;
services.sluice.package = null;
services.timber.package = null;
```

Each tool's `package` may name the host's own package instead. A host
that keeps a tool's file its own sets that tool's `enable = false`, and
installs the tool itself: a host that keeps its own
`~/.config/timber/config.toml` sets `services.timber.enable = false`.

Each of the other tools of the set has a switch of its own, which the
set's switch turns on: `services.boomdrive.herdr.enable`,
`services.boomdrive.rex.enable`, `services.boomdrive.ghostty.enable`,
`services.boomdrive.worktrunk.enable`, `services.boomdrive.millpond.enable`,
`services.boomdrive.headwater.enable`,
`services.boomdrive.rollway.enable`,
`services.boomdrive.secretspec.enable` and
`services.boomdrive.launcher.enable` are each on by default where
`services.boomdrive.enable` is, and a host's own value wins, with the
set's switch or without. Where a switch is on, its tool's `package` is
installed; where it is off, none of it is. So a host with the set's
switch gets every one of them, and a way to see its agents:

- It installs herdr, Ghostty and the Boomdrive launcher, `Boomdrive` in
  `/Applications/Nix Apps` on macOS or in the desktop's applications on
  Linux. The launcher is the set's own, with the one entry
  `Default stream`, which runs `flume open` with no session and shows
  the default stream's own session, and shows Flume's words where Flume
  refuses. On macOS a click puts `Boomdrive` in the menu bar, and its
  menu holds `Default stream` and `Quit Boomdrive`.
- Wherever herdr is on, at each switch it writes herdr's configuration
  as the set's user, `~/.config/herdr/config.toml`, or under
  `XDG_CONFIG_HOME` where it is set, holding `[terminal] shell_mode =
  "login"`, but only where the set's user has no file there. Login mode
  starts each new pane's shell as the program the pane's `SHELL` names,
  so a pane Flume opens runs Flume's pane shell on Linux as on macOS,
  where herdr's default, `auto`, does so on macOS alone. A file, or a
  link, already there is yours: the set changes none, never writes the
  file again, and sets no `HERDR_CONFIG_PATH`. A host that writes its own
  file sets `shell_mode = "login"` in it for Flume's agents to start. A
  herdr server already running reads the file again at
  `herdr server reload-config`, or at its next start.
- Wherever herdr is on, at each switch it links each plugin of
  `services.boomdrive.herdr.plugins` into the set's user's herdr with
  herdr's own `herdr plugin link`, which starts no server. A relink
  enables a plugin you disabled, so leave one you want off out of the
  list. A plugin left out stays linked until `herdr plugin unlink`. A
  herdr already running takes a new plugin at its next start.
- herdr's plugins follow the tools the set installs: by default the
  list holds the set's plugin of each tool the set installs, each only
  beside the set's own build of it, so the plugin linked is built from
  the same pin as the command line. Flume's, sluice's and timber's are
  there where that tool's module is on with the set's package. A host
  that runs its own build of a tool, or turns that tool's module off,
  gets no plugin of the set's for it: where it wants that tool's pane,
  it lists its own build's plugin in `services.boomdrive.herdr.plugins`,
  and a list given is linked as given.
- It sets Flume's `host.multiplexer` to `herdr` where herdr is on, and
  `host.terminal_app` to `ghostty` where Ghostty is on, with the set's
  switch or without, unless the host names its own in
  `services.flume.settings.host`. Where the host writes Flume's older
  `host.terminal`, it sets no `multiplexer`.
- It installs worktrunk's `wt`, `services.boomdrive.worktrunk.package`,
  which sluice's worktree driver calls.
- It installs Rex, `services.boomdrive.rex.package`, the other terminal
  Flume drives from the `PATH`. It names Rex in no setting of Flume's,
  so Flume opens herdr until the host names Rex in
  `services.flume.settings`, and it starts no Rex server: Flume's Rex
  profile starts its own.
- It installs Rollway, `services.boomdrive.rollway.package`, the
  family's planning tool, which runs on each host as a command line
  (`rollway-runs-on-hosts-and-in-the-cloud-and-never-in-ci`). It runs
  nothing of it at activation and writes no file of it, and starts its
  server, `rollway host`, from Rollway's first version that has one: Rollway reads its drive from `--drive`, else
  `ROLLWAY_DRIVE`, else `local`. It gives Rollway's plugin,
  `services.boomdrive.rollway.plugin`, to Flume as the source `rollway`,
  `services.flume.sources.rollway`, whose kinds folder is the plugin's,
  so Flume finds `rollway/plan@<version>` there, and the plan kind's
  commands find `rollway` on `flume host`'s `PATH`, which holds the
  system profile. It is a default, and a host's own
  `services.flume.sources.rollway.kinds_dir` wins. The plugin is the
  set's `rollway-boomdrive-plugin` only beside the set's own Rollway: a
  host that gives its own Rollway gets no plugin of the set's, and gives
  its own plugin where it wants one, or `null` for none. The set locks
  no kind: a host takes the cloud's planning launch only once a person
  runs `flume kinds lock --host rollway/plan@1` on it, or a
  repository's lock records the kind, as the act of trust
  (`the-set-gives-rollways-plan-kind-to-flume-and-locks-no-kind`).
- It installs millpond, `services.boomdrive.millpond.package`, and,
  where `services.boomdrive.millpond.drives` names a drive, writes
  millpond's host configuration from
  `services.boomdrive.millpond.settings`, each key as millpond names it,
  and links it at `~/.config/millpond/config.toml`. The configuration
  names no inbox: a drive's inbox is millpond's store for the drive, and
  a `services.boomdrive.millpond.settings.inbox` fails evaluation, naming
  `drives`. The service manager then ticks each drive `drives` names
  once a minute, in order, by `millpond tick --drive <drive>`, in one
  job of the set's user,
  `boomdrive-millpond-tick`, never run twice at once: a launchd user
  agent on nix-darwin that launchd starts every 60 seconds, logging to
  `~/Library/Logs/boomdrive-millpond-tick.log`, and a oneshot systemd
  user service on NixOS that a user timer starts every 60 seconds
  (`the-service-manager-ticks-millpond`). The job runs with the system
  profile's programs, `/run/current-system/sw/bin`, first on its `PATH`,
  so an adapter whose declaration names a bare command, as headwater's
  names `headwater`, starts the one the host installs. A tick millpond
  refuses is said in one line, naming the drive and millpond's words,
  and stops no tick after it. A tick that runs past 600 seconds is
  ended, as each interval job of the set's is, below. From millpond
  0.6.0 on, the service manager keeps `millpond host` running as
  `millpond-host` in the place of that job, never beside it, with the
  `PATH` of Flume's service. It ticks each drive that the host's
  `host.toml` files list, so a drive that only `drives` names is ticked
  no more. A switch ends the timer before it starts `millpond host`, and
  `services.boomdrive.servers.millpond.enable = false` turns it off and
  brings no timer back. Where Flume is on
  and `services.boomdrive.millpond.drives` names a drive, the module
  gives Flume's managed configuration `[host] inbox = "millpond"` and
  `[host] sources`, those drives, so flume host records each standing
  follow of each as the drive's source `headwater-follows`
  (`a-drive-follows-releases-by-one-choice-and-one-yes`). Each is a
  default, which a host's own `services.flume.settings.host.inbox` or
  `services.flume.settings.host.sources` wins: where two hosts tick one
  drive, one of them names it, and the other gives its own `sources`
  without it.
- It installs headwater, `services.boomdrive.headwater.package`, and
  gives its plugin, `services.boomdrive.headwater.plugin`, to millpond
  and to Flume: millpond's `declarations` name the plugin's
  `adapter.toml`, so millpond's host configuration declares the adapter
  `headwater`, and Flume's source `headwater`,
  `services.flume.sources.headwater`, names the plugin's kinds folder,
  so Flume finds `headwater/bump@<version>` there. Each is a default, and
  a host's own `services.boomdrive.millpond.settings.declarations` or
  `services.flume.sources.headwater.kinds_dir` wins. The plugin is the
  set's `headwater-boomdrive-plugin` only beside the set's own
  headwater: a host that gives its own headwater gets no plugin of the
  set's, and gives its own plugin where it wants one, or `null` for
  none. The set locks no kind: a kind of headwater's runs only once a
  repository records `headwater/bump` in its `.config/flume.lock`, in
  one chore, or a person records it in the host's lock with
  `flume kinds lock --host`, as the act of trust
  (`the-set-gives-headwaters-plugin-to-millpond-and-flume-and-locks-no-kind`).
- It installs SecretSpec, `services.boomdrive.secretspec.package`, and,
  where the host names a provider, writes SecretSpec's user-global file,
  as the agents' users below say.
- It turns on timber's module, which installs timber,
  `services.timber.package`, and links timber's file, and timber's herdr
  plugin is linked with Flume's and sluice's.

Each of the apps it installs by its own options, herdr, Rex, Ghostty,
worktrunk, headwater, Rollway, SecretSpec and the launcher, is the set's
by default, and each may name the host's own package instead, or `null`
for none, or turn its switch off, `services.boomdrive.ghostty.enable = false`,
which also leaves Flume's `host.terminal_app` the host's:

```nix
services.boomdrive.herdr.package = null;
services.boomdrive.rex.package = null;
services.boomdrive.ghostty.package = null;
services.boomdrive.worktrunk.package = null;
services.boomdrive.headwater.package = null;
services.boomdrive.rollway.package = null;
services.boomdrive.secretspec.package = null;
services.boomdrive.launcher.package = null;
```

A host makes its own launcher entries by the set's launcher's override,
made with the set's own nixpkgs, so its compiled menu is the set's, and
gives that package as `services.boomdrive.launcher.package`, installed
as given. Each entry runs `flume open` with its session; on macOS the
menu holds each entry, then `Default stream`, and on Linux the desktop
entry has an action for each. The menu stays in the menu bar until you
quit it: after a switch that changes the entries, quit it and open it
again.

```nix
services.boomdrive.launcher.package = boomdrive.packages.aarch64-darwin.boomdrive-launcher.override {
  drives = [ { drive = "home"; session = "home"; } ];
};
```

timber's serving process, `timber serve`, which serves the host's
registries at one fixed address, `127.0.0.1:7420`, runs as the service
`timber-serve` with the set's switch. Without it, timber's herdr pane,
or a timber command, starts it where nothing answers there. A host that
runs it as a service of its own sets
`services.boomdrive.servers.timber.enable = false`, so one runs. A host with a `timber` of its own, in a user's
profile, sets `services.timber.package` to `null` or to its own, so one
`timber` runs: a user's own comes ahead of the system profile's on
`PATH`, and the set's goes unused.

With the set's switch and Flume, each switch installs the set's
marketplace, `boomdrive-claude-plugins`, and the Claude Code plugins of
the tools it installs into every Claude Code home your Flume accounts
use, as `flume status` gives each account's home, and into Claude Code's
default home, where your own sessions start (record 0044, point 3). It
runs, as the set's user, Claude Code's own commands alone, finding
`claude` on the profiles' `PATH` or in `~/.local/bin`:

- `claude plugin marketplace add`, which adds the marketplace `boomdrive`
  or points it at the switch's build, and `claude plugin list`;
- `claude plugin install` for each plugin of a tool the switch installs
  that the home lacks, `claude plugin update` for each whose version is
  not the marketplace's, and `claude plugin uninstall` for each of the
  marketplace's plugins whose tool the switch no longer installs.

Each switch changes nothing else in a Claude Code home: no other
marketplace, plugin, server or setting. A home that installed one of
these plugins from another marketplace keeps both until you uninstall
your own. A command Claude Code refuses is said in one line, and stops
nothing. A session already running loads the plugins at its next start,
or after `/reload-plugins`.

With no herdr package, no configuration is written and nothing is
linked; with no plugin, nothing is linked. A host with a
herdr of its own may give it as `services.boomdrive.herdr.package`, and
its configuration is written and the plugins are linked with it. A host with no display sets Ghostty and
the launcher `null`, and Flume's `host.terminal_app` its own. A Mac that
keeps a Ghostty of its own in `/Applications` sets the set's `null`, so
macOS opens one Ghostty. A host with a `wt` of its own, in a user's
profile or home-manager's `programs.worktrunk`, sets
`services.boomdrive.worktrunk.package` to `null` or to its own, so one
`wt` runs: a user's own comes ahead of the system profile's on `PATH`,
and the set's goes unused. worktrunk's shell integration, which lets
`wt switch` change your shell's folder, is yours to install with
worktrunk's own `wt config shell install`: neither the modules nor the
shell install it.

A host without the set's switch imports the same module and takes only
the tools it turns on, each already built: Flume's, sluice's and
timber's by their own modules' `enable`, and the others by their
switches. Each tool's own module writes and links its file as it does
with the set's switch. herdr's plugins follow the tools turned on, and
herdr's configuration is written and its plugins linked wherever herdr
is on, as the set's user: on nix-darwin
`system.primaryUser`, under their home, and on NixOS
`services.boomdrive.user`, which is also Flume's, sluice's and timber's
`user` by default wherever the host names it, with the set's switch or
without. Without the set's switch, nothing else runs as that user, and
on NixOS the user does not linger. A step that would run as the set's
user where none is named fails evaluation, naming the option to set. A
NixOS host without the set's switch that wants Flume, sluice, herdr
with their panes and worktrunk:

```nix
{
  imports = [ boomdrive.nixosModules.default ];
  services.flume.enable = true;
  services.sluice.enable = true;
  services.boomdrive = {
    user = "alice";
    herdr.enable = true;
    worktrunk.enable = true;
  };
}
```

It installs the set's Flume, sluice, herdr and worktrunk, writes alice's
herdr configuration where alice has none, links Flume's
and sluice's herdr plugins into alice's herdr, and tells Flume herdr is
its multiplexer. A host that imports the module and turns nothing on
gets nothing of the set's.

### One user's part, with no root

On a Linux machine whose system is somebody else's, a user takes the set
as one path of the Nix store, which they switch to and back by
themselves. `lib.userPart.<system>` makes it from the options of
`nixosModules.default`, evaluated with no system around them. It takes
the `user`, their `home`, `/home/<user>` where none is named, and
`settings`, a NixOS module of those options:

```nix
{
  inputs.boomdrive.url = "github:boomdrivedev/boomdrive";
  outputs =
    { boomdrive, ... }:
    {
      packages.aarch64-linux.default = boomdrive.lib.userPart.aarch64-linux {
        user = "alice";
        settings.services.boomdrive.enable = true;
      };
    };
}
```

```console
$ part=$(nix build --no-link --print-out-paths .)
$ $part/check     # says what would change, and changes nothing
$ $part/switch    # puts this version in place
$ ~/.local/state/nix/profiles/boomdrive-1-link/switch    # and back to the first
```

The path holds the set's programs in `bin`, the module's user units in
`systemd/user`, the module's activation in `activate`, and a login's
lines in `etc/profile.d/boomdrive.sh`. `switch` runs as that user alone:
it makes the path the current generation of their Nix profile
`boomdrive`, links the units into `~/.config/systemd/user`, ends,
restarts and starts what differs, and runs the activation. It says each
change in a line, and run again it changes nothing. An earlier
generation's own `switch` goes back to it. A switch that ends short says
why, and the next one finishes it, whichever version's it is. Neither
touches a tool's data, so each tool says itself whether an older version
of it works with what a newer one wrote: a Flume older than the newest
that ran on the machine starts no agent.

A login finds the programs by one line, in `~/.zprofile` for zsh and, for
bash, in the first there is of `~/.bash_profile`, `~/.bash_login` and
`~/.profile`. `switch` writes the line for both shells, each where no such
file is there, and otherwise names the line to add.

The part holds the programs that the module installs for the same
settings. So boom is there where the settings say
`services.boom.enable = true`, and the runner, `boomdrive`, never is.
A changed setting counts with the switch: Flume, sluice and timber read
theirs as they stand, so their services go on as the same process, and a
change of Flume's `telemetry`, which it reads at its start alone, starts
`flume-host` again.

What needs the system stays the module's. `agentUsers`, a file under
`/etc` and any other option of NixOS's fail evaluation, and a setting of
Claude Code's managed documents warns that the machine's owner puts the
document there. That owner also turns on lingering, by
`loginctl enable-linger <user>`, and trusts the family's cache. A user
whom the machine's own configuration sets up by the module already is
refused.

On a person's own computer with no Boomdrive Cloud, agents run as the
person, as Claude Code does. On a host that the cloud serves, agents
run as two system users of their own, one for the operation phase and
one for the inception and construction phases, and neither holds the
person's sign-ins (`agents-run-as-two-users-of-their-own`). The two
users are a setting, `services.boomdrive.agentUsers.enable`, off by
default with the set's switch or without, and the cloud's setup turns
it on for a host that nobody sits at
(`a-persons-own-mac-with-no-cloud-runs-agents-as-the-person`). Beside
it, a host names where SecretSpec reads each key it holds for a reader
or an MCP server
(`secretspec-reads-each-key-a-host-holds-for-a-reader-or-an-mcp-server`):

```nix
{
  services.boomdrive = {
    agentUsers.enable = true;
    secretspec.provider = "onepassword+token://drive-keys";
  };
}
```

With the setting on, the modules make the two users and the grant
(`the-set-makes-the-agents-two-users-and-lets-only-the-sets-user-run-as-them`):

- `services.boomdrive.agentUsers.operation.name`, `boomdrive-operation`
  by default, is the operation phase's user, and
  `services.boomdrive.agentUsers.construction.name`,
  `boomdrive-construction` by default, the user of the inception and
  construction phases. The two names differ from each other and from
  the set's user's, and evaluation fails, naming the options, where two
  are one.
- Each is a system user in a group of its own by its name and no other
  group, so neither is an administrator, and neither reads a file that
  one of the set's user's groups reads. Each has a login shell, since
  Flume runs an agent in its user's login environment, and a home that
  only it reads, mode 0700: `/Users/<name>`, its shell `/bin/zsh`, on
  nix-darwin, where each activation sets the home's mode as root before
  any step of the set's, and `/var/lib/<name>`, its shell
  `users.defaultUserShell`, on NixOS.
- On nix-darwin, each user and its group take a fixed id,
  `services.boomdrive.agentUsers.operation.uid`, 470, and
  `services.boomdrive.agentUsers.construction.uid`, 471, by default:
  under 500, so macOS keeps them off its login window, and above the ids
  of macOS's own system users and of Nix's build users. Each user is
  hidden, and nix-darwin makes it as a known user and group. A host
  whose ids collide sets its own; nix-darwin refuses to make a user
  whose id another user holds, and names it. On NixOS the system picks
  the ids.
- One sudo rule lets the set's user alone run any program as either
  agent user, with no password: two entries of
  `security.sudo.extraRules` on NixOS, which needs `security.sudo.enable`,
  and on nix-darwin one line of `security.sudo.extraConfig`, beside a
  host's own lines:

      alice ALL=(boomdrive-operation,boomdrive-construction) NOPASSWD: ALL

  No rule of the set's lets an agent user run a program as another
  user. The setting needs the set's user, and fails evaluation without
  one, naming what to set.

The setting gives Flume, sluice and timber nothing: until Flume starts
each agent as its phase's user, which Flume's own change does, agents
still run as the set's user. A host that turns the setting off keeps
the users an earlier activation made, since nix-darwin removes only a
user it still knows and NixOS keeps a user it no longer declares: the
host removes them and their groups with the system's own commands.

SecretSpec has a switch of its own, `services.boomdrive.secretspec.enable`,
on by default with the set's switch, and installs
`services.boomdrive.secretspec.package`, the set's SecretSpec by
default; a host's own replaces it, and `null` installs none.
`services.boomdrive.secretspec.provider` is null by default, so no file
is written. Where SecretSpec is on with a package and the host names a
provider, each activation writes SecretSpec's user-global file,
`~/.config/secretspec/config.toml`, under `XDG_CONFIG_HOME` where it is
set, holding `[defaults]` with that provider alone: for the set's user,
and with the setting on, for each agent user under its own home
(`the-set-writes-secretspecs-provider-only-where-a-user-has-none`). It
writes the file only where that user has none, there or at SecretSpec's
earlier path on macOS, `~/Library/Application Support/secretspec/config.toml`,
so a person's own providers and aliases stay as they are. A host that
changes its provider removes the file, and the next activation writes
it again. A provider holds no secret: an empty one, or one whose part
before its `@` holds a `:`, as a password or a token does, fails
evaluation, naming the option and never its value; an account, as
`onepassword://work@drive-keys`, is taken. The service account's token
is the host's, kept in each user's credential store, where SecretSpec's
1Password provider reads it from `OP_SERVICE_ACCOUNT_TOKEN` or from what
`secretspec config provider` keeps: the modules write no token.

Every Claude Code session on the host exports Claude Code's own
telemetry to the collector the host names, and nowhere else, whatever
its account and its configuration home:

```nix
services.boomdrive.claude-code.telemetry.collector = "http://localhost:4318";
```

`services.boomdrive.claude-code.telemetry.collector` is an `http://`
address on the host's own loopback, `localhost`, `127.0.0.1` or
`[::1]`, with a port and at most a path, as sluice's `[telemetry]` names
its own, and any other address fails evaluation. Beside it, `metrics`
and `logs` are on by default, and `traces`, Claude Code's beta, is off
unless named, `traces = true`. A collector with every signal off fails
evaluation. The collector holds each backend's key and chooses where
each signal goes: the set names no backend.

With the set's switch on and a collector named, each switch writes
`10-boomdrive-telemetry.json` into Claude Code's managed settings,
`/Library/Application Support/ClaudeCode/managed-settings.d` on
nix-darwin, as root, and `/etc/claude-code/managed-settings.d` on
NixOS. Claude Code reads that folder in every session on the host, and
no setting of a person's or a project's overrides a key it sets. The
document holds telemetry keys alone. Each signal on goes to the
collector's `/v1/<signal>`, OTLP over HTTP, protobuf, by its own
endpoint, and each signal off is pinned `none`. It names no general
endpoint, header or resource attribute. It pins off every setting that
adds a session's words, its prompts, responses, tool details, tool
content and API bodies, so a session exports none of its words. It pins
on Claude Code's own session, account and repository attributes, so
each session carries its account and the repository its `origin` names.

With the set's switch on and a collector named, the same collector is
Flume's and sluice's: the modules turn each on to send to it through its
own settings, `services.flume.settings.telemetry` and
`services.sluice.settings.telemetry`, `send = true` and the collector
with its trailing `/` dropped, which each tool's own module writes into
its `[telemetry]`, Flume's into its managed file and sluice's into its
own. Which of its traces, metrics and logs each tool sends, and as what,
stays that tool's own setting, at its own defaults: Flume sends a
place's trace, its records and its metrics, and sluice its traces, its
metrics and, as logs, which task of a failed check failed and where its
output is kept, never the output. Claude Code's `metrics`, `logs` and
`traces` reach its sessions alone. `send = false` in a tool's own
`telemetry` turns that tool's telemetry off. A tool's `collector` other
than the host's fails evaluation, whatever priority it is given, so
every tool of the set sends to the one collector the host names.

Without a collector, or without the set's switch, nothing is written:
NixOS drops the file it wrote, and each nix-darwin switch removes the
set's own document and nothing else in the folder. The host's own
`managed-settings.json` stays its own, and a document of the host's own
named after the set's in Claude Code's order, such as
`20-telemetry.json`, sets a key over the set's. Two things are beyond
the document: a Claude Desktop session's launch environment, which wins
for the variables it sets, and `workspace.host_paths`, which Claude Code
adds only where that launch environment names the Desktop app's
workspaces. A Claude Code that reads no `managed-settings.d` reads no
document, and its sessions export nothing.

Wherever Flume is on, with the set's switch or without, every Claude
Code session on the host keeps its transcript a year, whatever its
account and its configuration home, so a stage Flume hibernated can be
resumed from its own conversation:

```nix
services.boomdrive.claude-code.cleanupPeriodDays = 365;
```

`services.boomdrive.claude-code.cleanupPeriodDays`, named as Claude
Code names its key, is a whole number of days, 365 by default, and a
span below one day fails evaluation. Each switch writes
`10-boomdrive-transcripts.json` beside the telemetry document, into
`/Library/Application Support/ClaudeCode/managed-settings.d` on
nix-darwin, as root, and `/etc/claude-code/managed-settings.d` on
NixOS, whether or not a collector is named. The document holds
`cleanupPeriodDays` alone. Its key wins over every home's settings and
the host's own `managed-settings.json`, and a document of the host's
own named after the set's in Claude Code's order, such as
`20-transcripts.json`, sets the key over it. Where Flume is off,
nothing is written: NixOS drops the file it wrote, and each nix-darwin
switch removes the set's own document and nothing else in the folder.

At each session's start, Claude Code deletes every transcript older
than the span then in force, thirty days where nothing sets one. So a
shorter span, or turning Flume off, deletes every older transcript at
the next session's start, and a stage hibernated that long starts
afresh. A year of transcripts takes about twelve times the room thirty
days do.

With the set's switch and sluice's module on with a package, the modules
keep the host's check caches, so the checks of each place read the moon
cache and the compiler cache that the merge queue writes, and write
neither: the set's switch turns `services.boomdrive.caches.enable` on,
and a host's `services.boomdrive.caches.enable = false` wins, keeping
both caches the host's own. Without the set's switch, or without
sluice's module or its package, it is off.

The caches are kept under `services.boomdrive.caches.dir`, an absolute
path, by default under the set's user's home: `~/Library/Caches/boomdrive`
on nix-darwin and `~/.cache/boomdrive` on NixOS. It holds the compiler
cache, `<dir>/sccache`, and beside it the sockets of its two servers,
`<dir>/sccache-queue.sock` and `<dir>/sccache-places.sock`, and the
places' lock, `<dir>/sccache-places.lock`. A socket's
path holds at most 103 bytes, macOS's own bound, so a folder whose
sockets' paths are longer, or a folder that is not absolute, fails
evaluation, naming `services.boomdrive.caches.dir`.

The host's service manager runs two sccache servers over the compiler
cache, as the set's user, each in the foreground of its own job, kept
alive and never stopping for idling: launchd user agents on nix-darwin,
each logging to `~/Library/Logs/<job>.log`, and systemd user services on
NixOS, wanted by `default.target`. `boomdrive-sccache-queue`, the merge
queue's, on `sccache-queue.sock`, reads and writes the compiler cache,
and keeps it to `services.boomdrive.caches.sccache.size`, `20G` by
default. `boomdrive-sccache-places`, the places', on
`sccache-places.sock`, only reads it, and writes nothing. Its size is
twice the queue's, since sccache's listing of its folder removes the
oldest entries past a server's size, so the places' listing removes none
of the entries that the queue's server keeps. Both run
`services.boomdrive.caches.sccache.package`, the system's `pkgs.sccache`
by default. Each job makes the compiler cache's folder where it is
missing and removes a socket left at its path, so no client starts a
server of its own.

sccache lists its folder once, at a server's first lookup, and later
finds only what that server wrote itself. So a third job,
`boomdrive-sccache-places-refresh`, starts the places' server again
every five minutes, once no compile runs through it, and the new server
lists the folder again: the places find what the merge queue wrote
within ten minutes. On nix-darwin it is a launchd user agent that
launchd starts every five minutes, logging to
`~/Library/Logs/boomdrive-sccache-places-refresh.log`, and on NixOS a
systemd user service that a user timer of its own starts every five
minutes. Each compile through the places' server holds the places' lock
shared, through rustc's wrapper of the login lines below. The refresh
waits for the lock exclusive, for as long as any compile holds it, stops
the places' server with sccache's own `--stop-server`, and lets the lock
go once the service manager has started the server again and it answers
on its socket. A compile that starts meanwhile waits for the lock, a
second or so on nix-darwin and five on NixOS. The refresh never stops
the queue's server. Where compiles hold the lock for 120 seconds, the
refresh gives its wait up, stops nothing, and waits again at the next
interval. A run of it that passes 240 seconds is ended, as below, but
from the lock on it ignores TERM, so the ending never cuts its stop and
start again short.

Each interval job of the set, the refresh and millpond's tick, ends a
run that passes its bound, so a run that hangs never holds the job: the
next interval starts a fresh run
(`each-interval-job-of-the-set-ends-a-run-at-its-bound`). The refresh's
bound is 240 seconds and the tick's 600. On NixOS, systemd's own limit
on the service's run ends it, its `TimeoutStartSec`, and systemd writes
that the start timed out in the job's journal. On nix-darwin, launchd
keeps no such limit, so the job's program in its plist is a few lines
of macOS's `/bin/sh` that run the job's line: at the bound, they write
`<time> boomdrive: <job> ran past its bound of <seconds> seconds, so it
is ended` in the job's log. Either way, every process of the run is
asked to end with TERM, then killed after a grace, 90 seconds for the
refresh and 10 for the tick. The lines run only macOS's own programs, so
a hang of a program from the Nix store, such as macOS's scan holding
one before it runs, never holds them.

With the caches on, the modules add three entries to sluice's
`[[caches]]`, through `services.sluice.settings.caches`, and every run of
sluice, a candidate's or a session's through `sluice exec`, takes each
entry's `env` exactly as written, so it reads and writes the three
caches: the compiler cache, `<dir>/sccache`, through the queue's server,
with `RUSTC_WRAPPER` the package's `sccache`, `SCCACHE_DIR`,
`SCCACHE_SERVER_UDS` the queue's socket and
`SCCACHE_LOCAL_RW_MODE=READ_WRITE`; moon's shared worktree cache,
`~/.moon/cache/shared`, with `MOON_CACHE_SHARED_WORKTREE_CACHE=true` and
`MOON_CACHE=read-write`; and Nix's cache, `~/.cache/nix`, with the nix
daemon's socket, `/nix/var/nix/daemon-socket/socket`, and no variable.
Beyond its checkout and scratch, sluice's sandbox lets a run write only
the caches' folders and reach only their sockets, so with Nix's entry a
check that runs nix, `nix build` among them, writes Nix's fetcher and
evaluation caches and builds through the daemon. Nix's cache holds no
check's result, and only the daemon writes the store. A host's own
entries merge beside the set's. A
host that keeps a larger compiler cache, and keeps one cache of its own
beside the set's:

```nix
{
  services.boomdrive.caches.sccache.size = "50G";
  # cargo's registry, which every run of sluice may then write.
  services.sluice.settings.caches = [ { dir = "~/.cargo/registry"; } ];
}
```

With the caches on, an entry of the host's own whose `env` sets
`RUSTC_WRAPPER`, `SCCACHE_DIR`, `SCCACHE_SERVER_UDS`,
`SCCACHE_LOCAL_RW_MODE`, `MOON_CACHE` or
`MOON_CACHE_SHARED_WORKTREE_CACHE` fails evaluation, naming the variable
and `services.boomdrive.caches.enable`, since the set's entries set each
of them.

With the caches on, the modules put lines in `environment.extraInit`, so
every login of the set's user, each agent's among them, since Flume reads
an agent's environment from a login shell, reads both caches and writes
neither. The lines export `MOON_CACHE_SHARED_WORKTREE_CACHE=true` and
moon's cache mode `MOON_CACHE=read`, and, only where the places' server
answers on its socket, `RUSTC_WRAPPER` rustc's wrapper
`boomdrive-sccache-places`, which runs the package's `sccache` while it
holds the places' lock shared, `SCCACHE_DIR`, `SCCACHE_SERVER_UDS` the
places' socket and `SCCACHE_LOCAL_RW_MODE=READ_ONLY`. So a check that an agent runs in its
place outside sluice, `devenv shell -- moon run` or `cargo`, takes each
result whose key the merge queue already made, writes no entry of either
cache, and keeps its own builds in the place's own build folder. A shell
started while the places' server is down compiles with rustc alone, and
a shell of another `HOME` keeps its environment. A check run through
`sluice exec` is sluice's run: sluice's entries set each of those
variables again, so it reads and writes both caches. A person's own
shells are logins of the set's user too, and a person who wants
otherwise sets the variables again in their own shell's files, which run
after `environment.extraInit`.

A host whose own configuration declared sluice's compiler cache or
moon's cache moves by hand. It drops those entries from
`services.sluice.settings.caches`, or sets
`services.boomdrive.caches.enable = false` to keep them its own. After
the switch, it stops the compiler cache server that its clients started,
`SCCACHE_SERVER_UDS=<its old socket> sccache --stop-server`, and its old
folder can go. The set's folder starts empty: the first runs of sluice
fill it, and the places read it from then on.

Wherever sluice's module is on, the modules name to sluice the folders in
which each tool of the set keeps its stores, its keys and its sockets, in
`services.sluice.settings.credentials.deny`, so no check of a merge
reaches them (`a-check-never-reaches-a-credential-of-its-host`). A tool
that is off is named too, since its folder can stand from before, and so
is each key that your settings of millpond and timber name by its path.
Your own entries of `deny` stay beside the set's. The folders that a
check needs are not named: the places in `~/.local/share/flume`, the
host's clones, timber's `~/.local/share/timber/layout` and each cache.
`nix/tool-folders.nix` holds the list and each reason.

The modules give the list only to a sluice whose own module declares
`credentials.deny`, since an older one refuses the key. Flume's socket
lies in a folder that your user's id names, so set
`users.users.<name>.uid` to what `id -u` prints. Where you don't, the list
takes 501 on nix-darwin and 1000 on NixOS, and a warning says so.

`install.sh` writes no settings of sluice's, since only a tool's own
module, the tool itself or a person writes its file
(`a-tools-file-is-written-only-by-its-own-module-by-hand-or-by-a-local-layer`).
So on a Mac set up by it
alone, you name the folders in `[credentials] deny` of
`~/.config/sluice/config.toml` yourself, once its sluice knows the key.

The flake also gives a shell, its `PATH` the set's Flume, sluice,
timber, boom, herdr, Rex and worktrunk, and no runner, that starts herdr
on entering and leaves you in the shell when herdr ends:

    nix develop github:boomdrivedev/boomdrive

A command run through it, `nix develop github:boomdrivedev/boomdrive
--command <command>`, starts no herdr, and neither does a shell entered
from inside herdr. The shell links no plugin, boom's among them: the
modules do. This repository's own development shell is devenv's.

The set gives each tool's herdr plugin, `flume-herdr-plugin`,
`sluice-herdr-plugin` and `timber-herdr-plugin`, at its tool's tag,
which the modules link. A host without them links one with herdr's own
command. Build it to a link of your own, which keeps nix's garbage
collector from it, and link that:

    nix build github:boomdrivedev/boomdrive#flume-herdr-plugin --out-link ~/.local/state/herdr-plugins/flume
    herdr plugin link ~/.local/state/herdr-plugins/flume

A tool's version moves by its input, and an override is the host's
own: its paths are not the cache's, so the host builds them, and the
tools' own floors judge it, not this repository's tests. On the command
line:

    nix profile add github:boomdrivedev/boomdrive#flume --override-input flume github:boomdrivedev/flume/v0.22.0

In a host's flake it is `inputs.boomdrive.inputs.flume.url`. Flume's
version and its git crates' hashes are Flume's own flake's, and
sluice's version its own flake's, each at the tag it names.

## Setting up a drive on a Mac Nix does not manage

On a Mac whose programs come from `nix profile add`, one command sets
up a drive of an account under crew, and an agent can run it for you.
Each answer is a flag:

    boomdrive setup --account own --drive home --state-repository example/state \
      --repository boomdrivedev/flume --repository boomdrivedev/sluice \
      --blueprints boomdrivedev/flume --runs ops standing --review 5 4 \
      --releases self-hosted --cloud https://timber.example.com --code ABCD-1234 --json

`--account` and `--drive` name the account and its drive, `--repository`
each repository the drive keeps, and `--state-repository` the account's
crew state repository. `--releases` says where the drive's release
history is kept: `cloud`, in timber's cloud at `https://app.timber.dev`,
under an account on any of its plans, or `self-hosted`, in a timber
that you run, on this machine or, with `--cloud <address>`, at the
address of one you host. `--code` gives the attach code that the cloud's page shows,
where the host is not attached there yet. `--blueprints` names the
drive's blueprints repository, its first repository where none is
given. `--runs <role> <how>` runs one of crew's roles `standing` or
`on-demand`, each role `standing` where none is given, and `--review
<after_changes> <after_hours>` sets when a review's batch is due, `5 4`
where none is given. `--json` answers in one object, `{"set_up": …}`, or
`{"refused":{"refusal":{"reason":…}}}`. Setup exits 0 when the drive is
set up, 1 when a tool refused or the host is Nix's, and 2 for a usage
error or a host to fix.

Where standard input is a terminal, setup asks on standard error for the
account, the drive, the state repository, the repositories and where the
drive's release history is kept, in that order, the repositories one a
line until an empty one, each only where no flag gives it and setup's
own file on the host does not. After the repositories, it asks:

    Releases: timber versions, signs and promotes what this drive lands.
    Where should its history be kept?
      1. timber Cloud: an account at app.timber.dev, on the plan you choose
      2. Your own timber: on this machine, or one you host

`1` keeps it in timber's cloud, and `2` asks for the address of your
timber, an empty line keeping it on this machine. Where the answer is a
cloud the host is not attached to and no `--code` is given, setup opens
its address with `open`, once every other answer is read and checked,
for you to sign up or sign in, then asks for the attach code its page
shows. With no terminal, a missing answer is a usage error naming each
missing flag, `--releases` and, for a cloud, `--code` among them, so an
agent learns every flag it must give from one run.

Setup checks before it makes or writes anything: that the host is macOS;
that `gh`, `herdr`, `launchctl`, `hostname` and `crew` are on its `PATH`,
and `flume` where the answer attaches the host; that `hostname -s` gives
a name crew takes; each answer's form; and GitHub's sign-in, `gh auth
status`, which the state repository needs. It names Claude Code's
sign-in, `claude auth login`, and Pending You's, `npx -y
pendingyou@latest init`, where either is missing, and goes on, since
only crew's agents need them. Then, in order, it:

1. attaches the host by flume's own command, `flume host attach --cloud
   <address> <code> --json`, where the answer is a cloud and no
   attachment of the host, `~/.config/flume/accounts/<account>/host.toml`,
   is at its address. flume makes the host's key and writes that file;
   setup writes neither. flume's refusal, a lapsed code among them,
   refuses setup before anything is made. A host already attached there
   is left as it is, and no code is spent;
2. makes the state repository private with `gh repo create`, where `gh
   repo view` finds none;
3. names the drive in crew's file, `~/.config/crew/teams.json`, by `crew
   drive set <drive>`, with each role's `--runs`, the drive's `--review`
   and `--unit-kind change`, the kind crew launches each new unit of the
   drive as, never `--flume`, and the Mac's own values: this host, a
   session named for the drive, the repository root as its folder, the
   account for each role, and the runner's clone and view of each
   repository;
4. writes the runner's file, `~/.config/boomdrive/config.toml`, by the
   keys Nix's module writes for the same account, its first line saying
   setup wrote it, only where it changed. A file of your own there is
   moved once to `config.toml.before-setup`, and named; `config.local.toml`
   is left as it is;
5. links the set's herdr plugins from `share/herdr/plugins` of
   `~/.nix-profile`, else `~/.local/state/nix/profile`, by `herdr plugin
   link`, each one herdr already lists left as it is. Where the profile
   holds none, it names `github:boomdrivedev/boomdrive#herdr-plugins`;
6. writes `~/Library/LaunchAgents/io.github.agentplot.sluice.plist`,
   sluice's nix-darwin agent under setup's own label, which runs `sluice
   daemon` from your profile once the Nix store is mounted and logs to
   `~/Library/Logs/sluice-daemon.log`, so sluice's host answers each of
   Flume's reads, and loads it into your login with `launchctl
   bootstrap`, booting it out first only where the plist changed. It
   writes no file of sluice's;
7. writes `~/Library/LaunchAgents/io.github.agentplot.boomdrive.plist`,
   nix-darwin's agent under setup's own label, which runs `boomdrive run`
   from your profile once the Nix store is mounted and logs to
   `~/Library/Logs/boomdrive.log`, and loads it the same way.

Last, setup names the host as flume left it: a host whose attachments
name no account is Boomdrive Local, `host: Boomdrive Local, attached to
no account`, and an attached host has a line for each account and its
cloud. Its answer holds them as `host` and `accounts`, and where the
history is kept as `releases`.

Run again with the same answers, setup changes nothing. A later change
to the drive's repositories is setup's too, every other answer taken
from what the host holds, and asks nothing of where its history is
kept:

    boomdrive setup --add-repository boomdrivedev/crew
    boomdrive setup --remove-repository boomdrivedev/sluice

A repository removed is let go by the runner by its own rules. A second
drive is set up by a run naming it, and the runner's file keeps both.

Setup starts no agent of crew's. Once it is done, `crew main up <drive>`
starts the drive's main level, whose standing agents you talk to.

On a host Nix manages, where `~/.config/boomdrive/config.toml` is a link
the modules made, setup refuses, writes nothing and runs nothing: a drive
of that host is set in `services.boomdrive.accounts` of crew's flake's
module, `boomdrive-crew`, which runs the runner, since the set's modules
run none (`a-host-that-runs-crew-takes-the-boomdrive-crew-flake`).

After `nix profile upgrade`, the agent keeps running the runner it
started with until it restarts. Restart it with:

    launchctl kickstart -k gui/$(id -u)/io.github.agentplot.boomdrive

sluice's daemon needs no restart: the first command of the newer sluice
has it start afresh as that sluice, keeping its runs.

Setup writes none of Flume's files, and Flume has no command that writes
them yet. Flume with no file of its own runs no multiplexer, so the
runner's launches into Flume print their commands rather than open an
agent, and a role run `on-demand` has no stream to run in. Until Flume
has that command, a drive set up here has crew's standing agents to talk
to, which is why every role runs `standing` unless you say otherwise.

## Carrying the control plane's work

Each account names the control plane that serves it, and the runner
carries the work of every plane its accounts name into Flume, side by
side, crew's for some accounts and a hosted one's for others:

```toml
# The account `own` is served by the control plane crew, whose table follows.
[accounts.own]
control_plane = "crew"

[control_plane]
poll_interval = "1m"

[control_plane.crew]
host = "host-a"

[[control_plane.crew.partitions]]
label = "home"
state_repository = "example/home-state"
```

An account's `control_plane` names the implementation that serves it.
This binary carries `crew` and `hosted`; any other word, or one whose
table `[control_plane]` does not hold, is refused, naming it. An account
that names none is served by no control plane: its repositories are
kept, and no work comes for them. `[control_plane]` holds the table of
each plane an account names, `[control_plane.crew]` and
`[control_plane.hosted]`, each handed whole to its implementation, whose
keys are its own, and a table no account names is refused.
`poll_interval` is how often each part makes a control pass, written as
`fetch_interval` is; `1m` where none is named. A part's label is given
once on the host, across every plane. The table is read when the runner
starts, so a change to it takes effect when the runner starts again.

Each part is told of every place Flume runs in its repositories,
whoever started it: a place it leased goes with its lease, and any
other, one a person started by hand or another part leased, goes with no
lease, its status as Flume's listing printed it. A plane acts on none of
the places it did not lease.

A control pass runs after the first keeping pass, then each
`poll_interval` after the start of the last that no change of Flume's
status made, sooner, after a pass that reported, where a lease not yet
lapsed would lapse first, at once when the control plane wakes the
runner, and when Flume's status changes, once the part's floor has
passed since its last pass began: a crew part's is 15 seconds, so a
burst of changes makes one of its passes, which reads the last change,
and a hosted part's is none. A pass that a change makes leaves the timer as it stands: the timer's
next pass still comes `poll_interval` after the last pass that no
change made, and where that is sooner than the part's floor after a
pass a change made, it waits out the floor. The runner says once that
its control plane could not be read, and once that it is read again.

While it carries a control plane's parts, the runner holds one
subscription to flume host, Flume's resident, on its socket,
`host-<key>.sock` in `$FLUME_USER_SCRATCH` or `/tmp/flume-<uid>`,
speaking with it the protocol of flume host at Flume 0.46.0, number 4,
and takes its answer only where it names that protocol; it keeps the
latest status flume host sends; it runs no `flume --json status` of its
own. Each status that differs from the one held tells every part a
change was heard. `--once` asks flume host for the status once for each
read.
Where no flume host answers, Flume's status cannot be read, and a pass
launches nothing; the runner tries again after a second, doubling up to
a minute, and says `boomdrive: flume host does not answer: <why>` once
and `boomdrive: flume host answers again` once it does.

Each keeping pass, after it reads the registered repositories and
before it keeps the repositories, gives flume host on that socket the
repositories that the configuration gives each drive with a `cloud_id`
or that takes a cloud drive, by that drive's id, whole in one ask,
`{"ask":"repositories","drives":{"<id>":["<owner>/<name>", …]}}`: each
id once, its repositories in the configuration's order, each once,
those whose clone is not made among them. A runner that carries no part
gives them too, and connects to flume host for nothing else. Where no
drive names a cloud drive, the pass asks nothing, but the first such
pass after one of the same run that gave drives gives one ask naming no
drive, so flume host holds none of the runner's. flume host keeps them
and sends each drive's to the cloud on the socket of each account whose
`host.toml` names the drive; the runner writes no file of flume's. The
give holds the configuration's own repositories alone: never one that
only `host.toml` registers, and no drive of the attachments' own, since
what the host gives is its registration, and a repository given back
would stay on its drive after a member removed it on the page. Where
flume host does not take them, the pass goes on with its keeping, and
the runner says
`boomdrive: flume host did not take the drives' repositories: <why>`
once while that why stands, and
`boomdrive: flume host takes the drives' repositories again` once it
takes them.

Each control pass ends with the ticks of each inbox, on its part's
thread, and the first, which follows the first keeping pass at once,
ticks for both. A control pass:

- reads Flume's status from flume host, and hands the control plane the
  host's tools' versions, the repositories kept with their clones made,
  apart from them those it drains, Flume's host part as Flume printed
  it, the leases the runner holds, and each drive of the configuration
  with the drive that its launches go to, a drive none of whose clones
  is made among them: read as a launch reads it, below, over the
  attachments read once at the pull, a cloud drive's id or `local`: the
  drive's `cloud_id`, else the cloud drive it takes. The hello says no
  line of a `cloud_id` that no attachment names, which a launch alone
  says;
- takes each launch offered under a lease, for a repository the runner
  keeps, and none in one it drains but a launch found by its mark, once
  each launch it comes after has landed and while its stream has room
  as Flume's status gives it. Each becomes one `flume launch`, naming its kind, stream, priority and intent only as
  the launch gives them, its recipients as the launch gives them with
  the runner one more after them, `--recipient boomdrive`, where it
  names any, marked `boomdrive:<id>`. Each names its drive,
  `--drive <id>`: the `cloud_id` of the configured drive that keeps its
  repository, else the cloud drive it takes, both read from the pass's
  configuration, where an attachment of the host names it, each account's
  `host.toml` in `$XDG_CONFIG_HOME/flume/accounts`, else
  `~/.config/flume/accounts`, read at the launch's turn; else `local`. A
  launch never names a drive in the cloud that its own drive does not
  name, so a drive with no `cloud_id` that takes no cloud drive keeps
  its places on the host whatever the host is attached to. Where the
  cloud drive a drive names or takes is one no attachment names, each
  of its launches names `local`, and the runner says
  `boomdrive: <label>: the drive <drive> names the cloud drive <id>,
  which no attachment of the host names, so each place of it goes to
  the drive local` once while it stands, and again once an attachment
  has named it and then names it no more, or once the drive names
  another. A bolt is a launch
  like any other, of a kind that lands with no stages, whose branch
  sluice makes at Flume's asking, and its units are launches on that
  branch, each launched once its bolt's launch has returned. The
  launches take the stream's room in the control plane's order, and
  each runs at once on a thread of its own, so no launch waits on
  another's readying;
- carries out each retry, land, confirm, hold, drop, priority or done
  as Flume's own command on the launch's place, on a thread of its own,
  once the launch is made and every act before it on the same launch is
  answered, so no act waits on a launch or on an act of another launch.
  A place Flume's
  listing does not hold is first asked of
  `flume --json status <place>`, which settles nothing, and Flume's
  refusal of it is the act's answer. A land is
  `flume retry <place> --submission`, whatever the launch's kind, and
  a bolt is landed on a land, whose answer is Flume's. A confirm is
  `flume confirm --recipient=<recipient> -- <key>…`, of exactly the
  keys its control plane names, each the delivery of an end of the
  launch's place, as the reader it names and never as `boomdrive`; the
  runner confirms no end for another reader of its own accord. A hold is
  `flume hold <place> --waiting --for=<n>s -- <words>`, holding the move
  the place waits on its caller for, with exactly the words and the bound,
  in whole seconds, its control plane names, and a hold with no words is
  refused; the runner judges nothing of the wait, and renews and ends no
  hold of its own accord;
- refuses every command, naming its tool, `this binary does not carry
  <tool>'s commands`, a branch command's being sluice, and runs nothing
  for it;
- brings up each preview the control plane asks for, of a branch at a
  revision, in a repository it keeps, as
  `sluice preview <branch> <revision>`, on a thread of its own once
  every launch the pull offers is under way. It waits at
  sluice's bound no longer than 20 seconds, then interrupts sluice,
  which ends its wait and nothing else, and asks again at the next
  pass. It carries sluice's listing of the preview, `sluice previews`,
  until sluice lists it no more. On the control plane's done, it puts
  away only a preview it asked sluice for, as `sluice release <name>`,
  and refuses a done of any other, running nothing. It carries no
  output of the preview's command;
- carries back Flume's status of each place, sluice's entry of each
  submission, sluice's word of each preview and each inbox the control
  plane names, each as the tool gave it, and never a log; and relays a terminal on a launch's agent
  through herdr, keeping nothing of it. A place is followed through its
  repository's clone, as `flume --json status --repository <container>
  <place>`, to its end, over or tidied, the clone of a repository the
  configuration dropped among them while the runner drains it; where no
  clone stands, Flume is asked nothing of it. No rename is followed: a
  repository is renamed by removing it and adding it back under its new
  name once it is drained. Where the pass ran a launch or an
  act, Flume's status is read again before the places' are carried, so
  a place tidied meanwhile is carried from Flume's record of it,
  `<location>@<at>`.

A control pass waits on none of the commands it starts, and sends its
report to its control plane at its end. Each command's answer comes
back to its part over a channel as soon as the command returns, and the
part takes it, starts what waited on it and sends its report between
its passes, so no answer waits on another command or on the next pass;
under crew each send is a commit to the runner's branch. A want whose
command is in flight is not taken again from a later pull, and an
answer for a lease the control plane let go or refused while its
command ran is not reported. Stopped, the runner waits for each command
in flight to end and sends its answer. `boomdrive run --once` waits for
every command its one pass started before it sends.

No pane holds the name `boomdrive`, so Flume sends it no notice and
wakes nothing for it, and owes it each end of the place, a live place's
and a tidied one's alike, each owed until the runner confirms it. Once
the place is tidied, whatever tidied it, a landing, a drop or a done,
Flume keeps its record, `<location>@<at>`, while an end of it is owed.
The runner carries the place's status, that record among them, so its
control plane reads every end of the place from its report. Only once
its control plane has taken a report holding that status, and its report
file holds the answer, may the runner confirm the ends the status gives
pending for it, by `flume --json confirm --recipient=boomdrive -- <key>…`,
keeping nothing of the answer. An end owed to it on a place no launch it
carries holds, such as Flume's own fix of a place it launched, it may
confirm at once. Flume keeps the runner's position in the host's feed,
and a confirm of a key delivers each earlier end owed to it, so the
runner confirms in the order of each end's number in the feed, as
`flume status` gives it, and stops at the first end it may not confirm:
an end not yet taken holds back every end after it, another part's
among them. Until then each end stays owed in Flume, so losing the
runner's report loses no end. A confirmation Flume refuses, or could not
run, is said in one line, ends the pass's confirms, and is made again at
a later pass. A dropped repository's clone stays while a place's record is
pending for the runner. A launch that names no recipient is given none
of the runner's, so Flume's default is its recipient, and Flume owes the
runner nothing of it.

The runner runs with Flume 0.46.0 or later, the first that numbers each
end in the host's feed, its flume host's socket speaking protocol number
4. It reads Flume's version from flume host's answer to its hello, which
names the version Flume's package installed
(`a-tool-reads-its-version-from-the-package-that-installed-it`), and
not from `flume --version`, which names none from Flume 0.56.0. Where
flume host's answer names an older version, or none, no offer is
launched and nothing is confirmed, and the runner says so once until
what flume host names changes; acts and statuses go on. Where no flume
host answers, a launch is tried.

Each launch, act and preview is carried out once, and each command
answered once, across a restart: the runner's report is kept at
`<data>/control/report.json`, and a launch whose answer was lost is
found by its mark. An offer, an act, a command or a preview whose
lease has lapsed by the runner's clock waits until a pull gives it under
a live lease.

crew's table names `host`, this host as crew's hosts file names it, and
each partition served: its `label`, and its `state_repository` as
`owner/name`, reached over https through the host's own git credential
helper. crew's implementation reads `requests.rec`, `roles.rec`,
`asks.rec` and `plan.rec` at `<label>/main`, and every runner's branch,
`<label>/runner/*`, from a copy of its own for each partition, a bare
cache under `<data>/control/crew/`. At each pass that the part's timer
makes, one fetch brings `<label>/main` and the runner branches into the
copy. A pass that a change of Flume's status makes fetches nothing: it
reads the copy, and pushes the runner's branch only where its report
changed, so a request crew writes is taken at the timer's next pass.
weir-branch, which makes the fetch and writes the runner's branch, stops
each try of its fetch and push still going at thirty seconds, with
everything it started, and at the runner's stop, after which none begins.
A fetch that fails, or is so stopped or halted, leaves the partition
unread until the timer's next pass, and a write its report unsent. It
answers on the runner's branch, `<label>/runner/<host>`, in crew's formats:
`runner.rec`, `answers.rec`, `places.rec` and `repositories.rec`, and,
once a preview is answered there, `previews.rec`,
under the descriptor this repository proposes for crew to hold. At
every write of the branch, `repositories.rec` names each repository of
the partition's drive the runner keeps, the drive named by the
partition's label, by its address with its clone's folder, where Flume
cuts its places, and none of another drive's; where no drive of the
configuration has the label, it names none, and one line says so. At
every write too, `drive.rec` names the partition's drive with the drive
its launches go to, as the latest hello names it, under the descriptor
this repository proposes for crew to hold:

```
%rec: Drive
%doc: The drive of the runner's configuration that the branch's label names, and the drive its launches go to: a cloud drive's id where an attachment of the host names it, else local.
%key: Drive
%mandatory: Drive Target
%allowed: Drive Target

Drive: home
Target: drv-a
```

one `Drive`, the partition's label as `Drive` with its target as
`Target`, and the descriptor alone where no drive of the configuration
has the label. A write's commit names `drive <label>` where it adds,
changes or removes the record. Another tool reads where a partition's
launches go from `drive.rec` and chooses no drive of its own. A
preview leaves the runner's branch once its done is answered, with what
the done put away; or once its work has left crew's plan and it is no
longer up, a bolt's work leaving with its `Bolt` record. A preview
request names the host that brings it up, and one naming no host is
given nothing. It pushes no other ref, and never with force. A
kit's launch that names no host is claimed on that branch at one pass
of the timer, and taken at the timer's next, whose fetch shows whether
another runner's branch answers it: where one does, the claim is
withdrawn. A launch a drop names no
longer stands, as crew reads it: crew's implementation offers and
claims no such launch unless the runner launched it, and lets go one
the runner holds unlaunched. A drop is given to the runner that holds
its launch, though its work has left the plan, so the runner answers
it, dropping a launched place by Flume's own command.

Kinds and streams are Flume's host configuration. The runner passes a
launch's kind to `--kind` as the control plane gave it, a name or an
identity `<source>/<name>@<version>`, and names no kinds file, kind
source or lock. It names a stream only where the launch does. The
host's Flume configuration declares its streams, the stream each
repository's launches run in, and where its kinds come from.

## Dialing the hosted control plane

An account that names `hosted` is served by a hosted control plane,
which the runner dials:

```toml
# The account `own` is served by the control plane at `url`, whose table follows.
[accounts.own]
control_plane = "hosted"

[control_plane]
poll_interval = "1m"

[control_plane.hosted]
url = "https://control.example"

[[control_plane.hosted.partitions]]
label = "home"
repositories = ["boomdrivedev/flume"]

[[control_plane.hosted.partitions]]
label = "work"
repositories = ["example/crew", "boomdrivedev/flume"]
```

`url` is the control plane's address: `https://`, or `http://` to a
loopback address alone, with no user, query or fragment. It may hold a
path, under which the runner enrolls at `runner/enroll` and connects at
`runner/connect`. Each partition is one enrollment, with a key of its
own. Its `label` is the host's own name for it, 1 to 32 lowercase
letters, digits and `-`, starting with a letter. Its
`repositories` are those it is served, which may be none: only those the
host keeps go in its hello, and two partitions may name one repository,
which the host keeps in its one clone. The table holds no token and no
key, and one that names either is refused, saying the key is made by
`boomdrive enroll`.

Each partition is enrolled once, by the one whole command the control
plane's page gives, the token piped to it:

    echo <token> | boomdrive enroll --control-plane <url> --drive <drive> --repository <owner/name>... [--config <file>] [--json]

The drive's name is the partition's label and its account's name, so no
one picks a label. `enroll` reads the configuration as `run` does and
takes one of three ways, each checked before the token is read, so a
host it cannot set up spends no token:

- Where both layers name the enrollment already, the hosted `url`, the
  partition and the drive under a hosted account, each serving every
  repository given, as Nix's module writes them, it writes nothing and
  enrolls.
- Where the runner's file is missing, or its first line is setup's, on
  macOS, it enrolls, then writes the account, the drive and the
  partition into the file, keeping every other account and table, and
  loads setup's launchd agent, or restarts it with `launchctl kickstart
  -k` where it is loaded, since the runner reads `[control_plane]` when
  it starts.
- Where the file is a link, as Nix's activation makes it, or one a
  person wrote, or the host is not macOS, it changes nothing and names
  the keys to add, as `services.boomdrive` options or as TOML; the same
  command, run again after the change, enrolls the host.

It reads the partition's one-time token from standard input, asking for
it without echo where that is a terminal, and never from an argument or
the environment. It makes the partition's Ed25519 key on the host, and
registers its public key with the control plane by one request bearing
the token. The key is kept only once the control plane has enrolled it,
and only in the host's credential store: the login keychain on a Mac, or
on Linux a user's credential encrypted by `systemd-creds` of systemd 256
or later. It never leaves the host, and no file holds it in the clear.
On a Mac the runner reads and writes the key through macOS's own
`/usr/bin/security`, so a new build of the runner reads it with no ask.
A key that a runner before 0.32.2 kept asks one more time, for
`security`: click "Always Allow" once.
`enroll` writes nothing in the data directory, and takes no lock, so a
running runner dials a partition enrolled beside it at its next try. It
answers `<label>: enrolled as host <host>`, with a line for the file and
one for the agent, or with `--json`
`{"enrolled":{"partition":"<label>","host":"<host>","config":{"file":…,"outcome":…},"service":{"file":…,"outcome":…}}}`,
`service` only where it wrote the file, and exits 0. A refusal is its words on standard error, or with `--json`
`{"refused":{"refusal":{"reason":"<words>"}}}`, and exits 1 where the
control plane refused the enrollment or could not be reached, and 2
where the host must be fixed first: its configuration, its credential
store or the token.

Each partition keeps one outgoing WebSocket, its key proved at every
connection by a statement it signs afresh. The socket is kept by the
WebSocket protocol's own pings, and one lost is tried again after a
wait drawn at random, up to a cap that doubles from one second to
`poll_interval`. Its first message is the partition's whole hello,
naming only that partition's repositories and leases, and each id its
control plane gives is the runner's as `<label>/<id>`, so a launch's
mark is `boomdrive:<label>/<id>`. A pull gives each reached partition's
work, and the control plane's work wakes the runner when it comes. A
report goes to each partition as its own part, answered by its id, and
one unanswered is sent again under that id after a reconnect. Of each
tool's answer only the copy the protocol's version names goes up,
checked against it before it goes: a place's status or entry that fails
goes up as `null`, and the host part as `missing`, with a line naming
the schema's path, never a value. Every message the
control plane sends is checked before it is read. A partition says one
line when its control plane becomes unreachable, `<label>: the control
plane is unreachable: <why>`, and one when it is reached again. A
terminal the control plane opens is closed at once, since this host's
Flume relays none.

The runner speaks version 5 of the protocol, `boomdrive.v5`, its schema
under `crates/boomdrive-hosted/protocol/v5/`. Each upgrade asks for
`boomdrive.v5` alone, and a control plane that answers without it is
said once, naming `boomdrive.v5`, and tried again at the backoff's cap.
Version 5 is version 4 but that a report names `unleased`, each place in
the partition's repositories it did not lease, by its path, with its
repository and its status as its copy and no lease, and that it holds no
observing form. A forge token's ask and its answers go by one request
of their own to `runner/forge-token` and never on a partition's socket
(*Giving every tool its forge token*).
Each end of a place goes up with its delivery: its key, its delivery's
key and expiry, the readers it is owed to and those that confirmed it,
and each hand-over, the end of the place's work by a drop or a done
among them. An end version 5 does not name goes up as its delivery
alone, or is left out where even that fails, the rest of its status
going up, with one line naming the launch and each end's path. Only a
status that went up with every end in a form version 5 names is one the
runner takes its control plane to hold, so it confirms none of the ends
of a place whose status went up with an end by its delivery alone. A
control plane's confirm of a reader's ends is an act, given to the
runner under the partition's prefix and carried out as crew's is,
by Flume's confirm of exactly its keys. A control plane's land and
preview, with its done, are given to the runner as crew's are, and what
the runner answered of each preview goes up with sluice's answer and
listing as their copies. A control plane's hold of the move a launch's
place waits on it for is an act, given to the runner under the
partition's prefix with its words and bound as given, and carried out as
crew's is, by Flume's hold of that waiting move.

## Rules and checks

The rules and decisions every change keeps are claims in Boom, which
`boom query --repository boomdrive` gives. The checks are moon tasks, run
in the devenv shell: `devenv shell -- moon run :#check-static`. The gate,
`.config/sluice.toml`, asks what the preset Prototype asks, which
`.config/policy.toml` extends. It requires of a bolt the tasks tagged
`check-static`: each project's format, lint and type check, the
policy library's among them, a crate's lint, Clippy, being its type
check too,
`root:licenses`, which reads the license of each crate the workspace's
build resolves with cargo-deny against `deny.toml`,
`root:openspec`, which runs plugin-openspec's `check-openspec` over the
specs and each open change, `site:build`, and `nix:set-lists`, which
evaluates the flake, writes each system's list of its store paths and
builds nothing. It requires of `main` those and the tests tagged
`check-unit` and `check-subcutaneous`, `boomdrive:count`, the count of a
crew part's passes on a paused clock, among them. No merge requires the
tests tagged `check-contract` or `check-e2e` alone. Beside
them it requires, all five or none, `site:archive`, which makes the
site's file, and the four tasks that make the files of the flake and of the pool's template,
`root:release-install`, `nix:release-versions`, `aws-codebuild:release-pool`
and `aws-codebuild:release-run-machine`. Each crate
is a moon project of its own, `boomdrive`, `boomdrive-control`,
`boomdrive-crew`, `boomdrive-hosted` and `boomdrive-program`, the program,
which alone holds its tree id, and `boomdrive-answers`, the check that each
tool of the set reads what the others print, whose page
[`crates/boomdrive-answers/README.md`](crates/boomdrive-answers/README.md)
holds the recipe and the list of who reads what, beside
`nix`, which holds the flake, its modules and the cache's workflow,
`policies`, which holds the policy library, `policies/`,
`aws-codebuild`, which holds the pool's template,
`templates/aws-codebuild/`,
`site`, which holds the site, `site/`, its Worker and the workflow that
publishes it, `site-address`, which holds its address, and `root`, which
holds what spans the tree. The site's working rules are `site/CLAUDE.md`.

## License

Boomdrive is licensed under either of

- the Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE)), or
- the MIT license ([LICENSE-MIT](LICENSE-MIT)),

at your option. Copyright (c) 2026 MadSwan LLC.

A contribution comes in under the same two licenses, with a Developer
Certificate of Origin sign-off on each of its commits
([CONTRIBUTING.md](CONTRIBUTING.md)).
