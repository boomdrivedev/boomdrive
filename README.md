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

    devenv shell -- cargo run -p boomdrive -- --version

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
drive in the cloud only by a link that the runner makes, once, by its
name: to the one drive that the host's attachments name whose name in
`host.toml` matches the drive's key, compared in lower case with each
space and each `_` read as `-`, so the drive `afterthought` is linked
to the cloud drive `Afterthought`, and `swan-cloud` to `Swan Cloud`.
The runner says `boomdrive: the drive <drive> is linked to the cloud
drive <id>, which host.toml names <name>` when it links, and keeps the
link by the cloud drive's id in its own state, never in this file, so a
rename in the cloud keeps the link (see
[Running on a host](#running-on-a-host)). A `cloud_id` wins over a
link. Where two or more attached drives match one drive, it is linked
to none, and the runner says `boomdrive: the drive <drive> matches the
cloud drives <id> (<name>), <id> (<name>), so it is linked to none: name
one as its cloud_id` once while those matches stand. Each launch in a
drive's repository goes to the cloud drive its `cloud_id`, else its
link, names where an attachment of the host names it, and to the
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
  there, and moves it only while it stands where the runner last put
  it and holds no uncommitted change, so a view you moved or work in is
  left as it is. A view it leaves away from `origin/<default>` is named
  in one line, `<owner>/<name>: view left at <path>, at <commit>, <n>
  commits behind origin/<default>`, once while it stays at one commit,
  however far origin moves, and again where it comes to stand at
  another. The runner keeps its status of the views it leaves at
  `<data>/status.json` in its data directory, each with the commit it
  stands at and how far behind origin it is as of the last pass;
- lets go of each repository the configuration no longer names. It is
  never fetched again, and its clone and view are removed once neither
  holds work the forge lacks and no place the runner launched there is
  left to end; until then they are left, and named at every pass. While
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

`boomdrive status` prints the runner's status, one line for each view
the runner leaves, in the pass's words, with the count as of its last
pass; `boomdrive status --json` prints it as one JSON object,
`{"left":[{"address":…,"view":…,"at":…,"behind":…,"default":…}]}`. It
reads the status alone, never git or the forge, takes no lock and writes
nothing, so it answers while the runner runs. It exits 0 where it
printed the status, 1 where the runner has written no status it can
read, naming the file and why, and 2 where `HOME` is unset or for a
usage error.

The runner says each thing it does or names as one line on standard
error, `<owner>/<name>: <words>`. A pass in which nothing changed says
nothing. Told of a landing, it keeps that one repository at once,
between passes or between two repositories of a pass. Sent SIGTERM or
SIGINT, it ends each call to a remote it has in flight, a fetch, crew's
listing, or weir-branch's read or write of a state repository, as the
call's limit would, asking it to end and killing it two seconds later
with everything it started, and begins none after. The repository is
named not fetched, or not cloned with nothing left, or the partition
unread or its report unsent, with the words `<call> with <remote> was
stopped as its caller asked`, and the next start fetches or pulls it
again. The runner then stops before the next repository it would keep
or pack, lets each part of its control plane end the pass it has in
hand, and exits 0. It opens no listening socket: every connection it
makes is outgoing.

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
and one when millpond ticks it again, and no tick stops a pass. On a
host on the set, the module installs millpond with the runner and names
each inbox once, in `services.boomdrive.millpond.settings.inbox`: it
writes millpond's own host configuration, linked at
`~/.config/millpond/config.toml`, and the runner's `inboxes` from it.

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

Each keeping pass, before it keeps a repository, links each drive that
names no `cloud_id` and has no link to the one drive in the cloud whose
name matches it (see [The configuration](#the-configuration)), so a
drive is linked once a `host.toml` names its match, with no launch. The
runner keeps each link in `<data>/drive-links.json`, its own file in
its data directory: `{"links":{"<drive>":"<id>"}}`, each drive by its
name with the id of the drive in the cloud it is linked to, written
whole at each new link, and read once at the runner's start. It writes
no file of the configuration and none of flume's for a link. A link
holds across starts whatever name `host.toml` later gives its id, and a
link of a drive the configuration no longer names is kept, and taken
again if a drive of that name comes back. To move a drive to another
drive in the cloud, set its `cloud_id`, which wins over the link; to
have it linked again by name, stop the runner, remove the drive from
`drive-links.json`, and start it. Where `drive-links.json` is there and
does not read as links, the runner says `boomdrive: the links in <file>
cannot be read (<why>), so no drive is linked` once at its start, links
no drive in that run, and writes nothing to the file, so it can be
mended; each drive with a `cloud_id` goes on as before. A data
directory with no `drive-links.json` has no links, and the file is
written only at the first link.

Either form refuses to start, exiting 2 and touching nothing, when
`HOME` is unset, the configuration cannot be read, git is missing or
older than 2.48, or another runner holds the data directory: one runner
keeps a data directory at a time.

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

## Installing on a Mac in one command

Each release attaches `install.sh`, which GitHub serves at
`https://github.com/boomdrivedev/boomdrive/releases/latest/download/install.sh`
and at `releases/download/v<version>/install.sh` for one release. The
cloud's page shows its command, with the cloud's address and a one-time
code:

    sh -c "$(curl -fsSL https://github.com/boomdrivedev/boomdrive/releases/latest/download/install.sh)" install --yes --cloud <address> --code <code>

It runs on macOS on Apple silicon. Where the host has no Nix, it
installs Nix with Nix's own installer, at the release and digest it
pins, and sets Nix to use the family's cache; where Nix does not use the
cache, it adds the cache's two lines to Nix's configuration and restarts
Nix's daemon. It says first what it adds, asks before each, and `--yes`
answers yes. It then adds the set at the release's tag to the person's
Nix profile with one `nix profile add`: the runner, crew, flume, sluice,
herdr with its plugins, and git. Given `--cloud` and `--code`, which it
takes together or not at all, its last command is
`flume host attach --cloud <address> <code>`, from the set it added, and
its exit is the attach's; no other program it runs has the code. Given
neither, it attaches nothing, and names `flume host attach` for the
cloud and `boomdrive setup` for a drive of crew's. It stops, installing
nothing and spending no code, on Linux, where `services.boomdrive` sets
up the set, where the runner's file links into the Nix store, and where
another version of `boomdrive` is on the `PATH`.

`install.sh --uninstall` takes out what the install added, and nothing
else:

    sh -c "$(curl -fsSL https://github.com/boomdrivedev/boomdrive/releases/latest/download/install.sh)" install --uninstall

It takes out of the person's Nix profile, with one `nix profile remove`,
each element of `github:boomdrivedev/boomdrive/v<version>`, of any
release, that is one of the set's six packages, and the git whose
nixpkgs is the one that the set's flake locks; a git or a crew from any
other source stays. Before any element, it boots out each launch agent
that `boomdrive setup` loaded, the runner's and sluice's daemon's, and
removes its plist. It names each element and agent first, and asks, as
the install does, `--yes` answering yes. It keeps Nix, the cache's
lines in Nix's configuration, each tool's data and settings, and the
person's repositories, and says so. A host that an earlier release's
install set up takes a new release by the new release's
`install.sh --uninstall`, then its install.

## Installing with nix

The quick start, <https://boomdrivedev.github.io/boomdrive/start/>, is
one line a person gives their coding agent on an Apple silicon Mac. The
line names crew's setup skill, `setting-up-crew`, which the site
publishes from crew's tree: the agent installs the set, writes the Mac's
own flake and starts a drive of crew's, and asks the person only to sign
in, pay or choose.

The flake at this repository's root, `github:boomdrivedev/boomdrive`,
gives the family's host tools pinned together, for `aarch64-darwin`,
`aarch64-linux` and `x86_64-linux`:

- the runner, from this tree;
- Flume, sluice and crew, each at a release tag through its own flake,
  and Flume's and sluice's herdr plugins from their tags;
- herdr, through its own flake at the release Flume's tag pins, which
  Flume's terminal profile was checked against;
- Rex, the other terminal Flume drives, through its own flake by the
  URL its release keeps for good, the one Flume's tag locks, which
  Flume's Rex profile was checked against. Rex publishes no source, so
  its flake packages Rex's release binary, and the set's Rex moves only
  with the set's Flume;
- worktrunk, through its own flake at the release sluice's tag pins,
  which sluice's worktree driver was checked against;
- timber, through its own flake at its release tag, which delivers what
  the merge queue lands, with its herdr plugin, `timber-herdr-plugin`,
  from the same tag;
- boom, the ledger of the claims a project makes about itself, through
  its own flake at its release tag, with its Claude Code plugin,
  `boom-claude-plugin`, from the same tag at boom's version;
- Ghostty, from the flake's nixpkgs at the release Flume's window
  profile was checked against: built from source on Linux, and on
  macOS, where nothing builds its app from source, Ghostty's own
  release as nixpkgs' `ghostty-bin` gives it;
- the Boomdrive launcher, `boomdrive-launcher`, of this tree: a
  menu-bar app, `Boomdrive`, on macOS and a desktop entry on Linux,
  which runs `flume open` to show the host's agents;
- portless, from its source at its release tag, built by this flake's
  recipe, as portless publishes no flake, and run on the flake's
  Node.js 24. It gives each worktree's dev server a `.localhost`
  address, and crew's board reads its routes;
- crew's companions: Pending You, which posts the cards a session waits
  on a person for and wakes the session when one is answered, as
  Pending You publishes it on npm, since its source tags no release, and
  run on the flake's Node.js 24; Plannotator, which reviews a plan in
  the browser, and plannotator-tui, which reviews a document in a herdr
  pane beside the agent's, each through numtide/llm-agents.nix's flake,
  which builds it from its source at its release tag;
- their herdr plugins, Pending You for Herdr, `pendingyou-herdr-plugin`,
  and Annotate, `plannotator-herdr-plugin`, at the commits the lock
  names: Annotate's `bin` holds its runtime, built from its own source,
  and the set's plannotator-tui, so herdr's link fetches nothing;
- the set's marketplace of Claude Code plugins,
  `boomdrive-claude-plugins`: a marketplace named `boomdrive` holding
  every Claude Code plugin the set's tools ship but boom's, each from
  its tool's tag and at its version: Flume's `flume`, sluice's `sluice` and
  `sluice-board`, crew's `crew`, worktrunk's `worktrunk`, timber's
  `timber`, which keeps a session in a timber repository publishing only
  through `timber publish`, and the companions', Pending You's hooks and
  skill and Plannotator's own plugin.

Each tool reports its release's version, and the set is the one the
runner's tests pass with. nixpkgs builds nothing for an Intel Mac, so
the flake gives it nothing. git alone is the host's own.

To put the runner, Flume, sluice, herdr and the set's herdr plugins in
your profile, and crew where the host runs crew:

    nix profile add github:boomdrivedev/boomdrive github:boomdrivedev/boomdrive#flume github:boomdrivedev/boomdrive#sluice github:boomdrivedev/boomdrive#herdr github:boomdrivedev/boomdrive#herdr-plugins github:boomdrivedev/boomdrive#crew

`herdr-plugins` holds Flume's and sluice's herdr plugins in one package,
at `share/herdr/plugins/flume` and `share/herdr/plugins/sluice`. Each
plugin's own package has `bin/open.sh` at its top, so one profile cannot
hold the two side by side; `boomdrive setup` links each from the
profile. The same line may add `github:boomdrivedev/boomdrive#ghostty`,
`github:boomdrivedev/boomdrive#rex`,
`github:boomdrivedev/boomdrive#portless`,
`github:boomdrivedev/boomdrive#worktrunk`,
`github:boomdrivedev/boomdrive#timber`,
`github:boomdrivedev/boomdrive#boom`, and crew's companions,
`github:boomdrivedev/boomdrive#pendingyou`,
`github:boomdrivedev/boomdrive#plannotator` and
`github:boomdrivedev/boomdrive#plannotator-tui`.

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
Distrust costs only the time to build. Rex, which publishes no source,
is the one exception: such a host downloads Rex's release binary from
where Rex's flake names.

The flake at `main` moves with each change that lands. Each landing
that git-cliff finds a new version in, from its Conventional Commits, is
released as a tag `v<version>` on a release commit, cut from that commit
of `main`, which writes the version into the tree, so the runner at the
tag says it; `main`'s runner says `0.0.0`. The release has its notes,
and the cache is built once for it, at its tag; no push of `main` builds
it. To stay on one set, pin a tag, `github:boomdrivedev/boomdrive/<tag>`,
whose `cache` run passed:

    gh run list --repo boomdrivedev/boomdrive --workflow cache.yml --event workflow_dispatch --status success --limit 1 --json headBranch --jq '.[0].headBranch'

That run's job `boot (aarch64-linux)` boots a NixOS system with the
module on `aarch64-linux`, its guest emulated on GitHub's arm runner:
the service's user lingers, the runner's unit starts with no login, and
each tool of the set answers its version. The boot also starts one
place with the set's Flume, on a repository of the box's own: its agent
is Flume's stand-in for Claude Code, under an account that names it as
a host's account names Claude Code, a Nix wrapper first on the
account's `PATH`, while the user's own `PATH` finds another `claude`
first, and the user logs in by zsh under NixOS's own startup files. The
boot passes only once the place's one stage ends delivered at its first
start (`the-boot-starts-a-place-before-a-set-reaches-a-box`). A NixOS
host pins a tag whose boot passed.

A release's notes name, after git-cliff's groups of its commits, each
step that a host takes by hand to move to it, under **Moving a host**,
and each tool of the set, its version and its least version, under
**Tools**. A step comes from its commit's footer `Host-move`, one footer
for each step, whatever the commit's type, and the notes give it with a
link to its commit:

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
a link to another disk, and deletes the `refs/sluice/*` refs. It keeps the runner's
own record, `<data>/control/report.json`, from which it writes
`answers.rec` and `places.rec` on each `<label>/runner/<host>` branch:
a runner without it launches every earlier request again, and crew
reads every earlier fix of main as waiting to land. A tool's version is the one the
set's package reports, from the flake's `lib.versions.<system>`, and its
least version is the oldest release of the tool that the set runs with,
from `nix/least-versions.nix`, which the change that moves the tool's
tag sets.

A host's configuration imports its platform's module,
`darwinModules.default` for nix-darwin or `nixosModules.default` for
NixOS, names its accounts in `services.boomdrive.accounts`, and writes
the rest of the runner's file as `services.boomdrive.settings`, each key
as the file names it. The module brings Flume's, sluice's, crew's,
timber's and boom's own modules, `services.flume`, `services.sluice`,
`services.crew`, `services.timber` and `services.boom`, each from its
tool's flake at the tag this flake names, and the flake gives each again
as `darwinModules.<tool>` and `nixosModules.<tool>`. A host that also
imports timber's or boom's module from that tool's own flake takes it
once. Each but boom's writes its own tool's file from its `settings`, each key as that file
names it, and links it at the tool's own path,
`~/.config/flume/config.toml`, `~/.config/sluice/config.toml`,
`~/.config/crew/teams.json` and `~/.config/timber/config.toml`. timber's
file is written from `services.timber.settings`, and holds its header
alone where the host sets none, which binds as no file does. A file of
your own there is moved once to `config.toml.before-nix`, and crew's to
`teams.json.before-nix`, so move its values into the tool's `settings`
in the switch that takes this flake. `services.boomdrive.enable` turns
on Flume's, sluice's and timber's modules, and sluice's daemon,
`services.sluice.daemon.enable`, so sluice's own module keeps `sluice
daemon` running for the user who runs sluice: a launchd agent on
nix-darwin, a systemd user unit on NixOS. Flume reads each submission
from that daemon, and a read of sluice's starts no host process. A
host's own `false` wins. A host that runs crew turns on crew's module,
with its `host`, its drives' own keys and the hosts crew reaches, each
written by crew's own names. Without the runner, the module turns on
none of the four, nor sluice's daemon: a host turns on each it wants by
that tool's own `enable`, its package the set's.

boom's switch, `services.boom.enable`, is the host's alone, with the
runner or without: the runner's switch does not turn it on. With it on,
boom's own module puts boom in the system profile, links its Claude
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
With crew's module on, the module declares crew's source of kinds to
Flume, `services.flume.sources.crew`, naming the roles file crew writes,
`~/.local/state/crew/flume/roles.toml`, and crew's kinds folder,
`~/.local/share/flume/kinds/crew`. Flume's module writes the source at
`~/.config/flume/sources/crew.toml`, so a host writes no file for it,
and a key the host sets there wins.

An account names its crew state repository once,
`services.boomdrive.accounts.<account>.state_repository`, an address
`<owner>/<name>`, which the runner's file does not hold, where it holds
a drive crew runs. With crew's module on, whether or not the runner is,
each drive crew's settings set up,
`services.crew.settings.drives.<drive>`, under an account that names its
`state_repository`, is given its `machine`, `services.crew.host` where
the drive names none, and its account's `state_repository` as its
`state`, whichever machine it runs on. A drive crew's settings do not
set up is given nothing: crew has no drive of its name, and the drive's
repositories are kept, and its stream given where it runs, as any
drive's. A host writes neither in `services.crew.settings`: one that
does fails evaluation, crew's failure naming
`services.boomdrive.accounts` among the places that write it. Where an
account names `control_plane = "crew"` and no `control_plane.crew` is
written, the module writes the runner's `[control_plane.crew]` from the
accounts: its `host` is `services.crew.host`, and it holds each drive of
this host, naming no `machine` or that host, that crew's settings set
up, under an account that names crew and its `state_repository`, in the
accounts'
order and each account's drives in the order of their names, by its name
as `label`, with its account's `state_repository`. A table written out
wins, whole. Under crew, an account with a drive crew's settings set up
and no `state_repository`, or a drive of crew's that no account names,
fails evaluation, and an account none of whose drives crew runs needs no
`state_repository`. The module writes none of crew's `hosts`, `runs`,
`review` or other keys of a drive: each host crew reaches, and each
drive's own keys, how its roles run and batch among them, are the host's
own, written in `services.crew.settings`:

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
            services.boomdrive = {
              enable = true;
              accounts.own = {
                control_plane = "crew";
                state_repository = "example/state";
                drives.home.repositories.boomdrivedev = [ "flume" "sluice" ];
              };
              settings = {
                repository_root = "~/Code";
                code_workspaces = true;
              };
            };
            services.crew = {
              enable = true;
              host = "host-a";
              settings = {
                drives.home = {
                  blueprints = [ "example/blueprints" ];
                  session = "home";
                  folder = "/Users/alice/Code/boomdrivedev";
                  repos = [ "boomdrivedev/flume" "boomdrivedev/sluice" ];
                  accounts = { design = "home"; planner = "home"; reviewer = "home"; ops = "home"; operator = "home"; };
                  # Each main-level role "standing", its agent kept running in its pane,
                  # or "on-demand", run by Flume in the drive's stream while work waits for it.
                  runs = { design = "standing"; planner = "standing"; reviewer = "on-demand"; ops = "on-demand"; operator = "standing"; };
                  # A batch of changes is due for your read once 5 wait, or 4 hours after the last.
                  review = { after_changes = 5; after_hours = 4; };
                };
                hosts.host-a = { ssh = "host-a"; kind = "darwin"; };
              };
            };
          }
        ];
      };
    };
}
```

Each drive names its repositories by owner,
`services.boomdrive.accounts.<account>.drives.<drive>.repositories.<owner>`,
the names of the owner's repositories it keeps, and the module writes
them into the runner's file as their addresses, `<owner>/<name>`, owner
by owner in the order of the owners' names, each owner's names in the
order given. A repository is named once on the host, and a drive's name
once across the host's accounts, or evaluation fails. Each drive has its
stream in Flume, and the module gives Flume's module the drive's
`stream`, and each of the drive's repositories that stream, by its
address:

```nix
services.boomdrive.accounts.own.drives.home = {
  stream = {
    name = "home";                  # the drive's name where unset
    agents = 4;                     # 4 where unset
    priority = 11;                  # Flume's own where unset
    labels.review.owed = 1;         # beside operation 1 and planning 2
  };
  repositories.boomdrivedev = [ "flume" "sluice" ];
  cloud_id = "01937c3e-0000-7000-8000-000000000001"; # none where unset
};
```

A stream's `agents`, from 1, `priority` and the agents each label is
`owed` are the drive's, and a label the drive does not set keeps the
module's share, `operation` 1 and `planning` 2. What a drive's labels
are owed together is within its room: Flume refuses a stream whose
labels are owed more than its `agents`, naming it. A label's `reserve`,
Flume's word before `owed`, fails evaluation, naming `owed`. Any other
key of a stream, the agents a label holds `reserved` among them, is
Flume's own, set in `services.flume.settings.streams.<stream>`, beside
the drive's; and a value the host sets there, or in a repository's
`services.flume.settings.repos."<owner>/<name>"`, wins over the
drive's. Two drives of this host that give one stream fail evaluation. A
drive whose work runs on another computer names it, `machine = "host-b"`,
as `hostname -s` names it, and the module compares it with
`services.crew.host`, which the host sets whether or not crew runs
there: a drive of another machine gives Flume nothing, and the runner
still keeps its repositories, to read. A drive that names a `machine`
where `services.crew.host` is not set fails evaluation. With crew's
module on, the module gives the drive's `machine` to crew's drive of
that name too, where crew's settings set the drive up, under an account
that names its `state_repository`.

A drive names its drive in the cloud by
`services.boomdrive.accounts.<account>.drives.<drive>.cloud_id`, the id
`host.toml` names that drive by, and the module writes it into the
drive's table of the runner's file as its `cloud_id` where it is set,
and leaves it out where it is not. Each launch in one of the drive's
repositories goes to that drive in the cloud where an attachment of the
host names it, and each place of a drive that sets none stays on the
host. A `cloud_id` that is empty fails evaluation. A host that names a
drive's cloud drive with no rebuild writes it in `config.local.toml`
instead (see [The configuration](#the-configuration)).

On nix-darwin the runner is a launchd agent of `system.primaryUser`'s
login, `org.nixos.boomdrive`, writing to `services.boomdrive.logFile`,
`~/Library/Logs/boomdrive.log` where none is named. It waits for
`/nix/store` before it starts the runner, so a runner loaded at boot
before macOS mounts the store's volume still starts. Each switch signs a
copy of the runner at `/Library/Application Support/Boomdrive/boomdrive`
with a code-signing identity the host makes once, `Boomdrive runner`,
kept in its System keychain, and the agent runs that copy. So macOS asks
once for what the runner reads, and a later build asks nothing again.
Where the copy could not be signed, the agent runs the package's own
runner and the switch says why. On NixOS it is the
systemd user unit `boomdrive.service` of `services.boomdrive.user`, who
lingers, so it runs from boot. The file is written into the store, the
service runs `boomdrive run --config <that file>`, and each switch
links `~/.config/boomdrive/config.toml` to it, so a command run by hand
reads it too. A file of your own there is moved once to
`config.toml.before-nix`, and the local layer, `config.local.toml`
beside it, is left as it is. A host pins a key through
`services.boomdrive.settings.pin`. A switch that changes the file or the
runner restarts it. `accounts` is always written, each account's
`drives` and each drive's `repositories` with it, and a key in an
account or a drive that the module does not declare fails evaluation.
The accounts are named in `services.boomdrive.accounts` alone: accounts
written in `settings` fail evaluation, as a flat `settings.repositories`
of before does. A key of `settings` named
for a credential, `token`, `key`, `secret` or `password`, or one ending
in `_token`, `_key`, `_secret` or `_password`, fails evaluation, since
every user reads the store.

The runner keeps its clones, its lock and its report in its data
folder, which each module names as `services.boomdrive.dataDir`:
`~/.local/share/boomdrive` under the home of the runner's user, or
`$XDG_DATA_HOME/boomdrive` where the runner's job is given an absolute
`XDG_DATA_HOME`, in the agent's `EnvironmentVariables` on nix-darwin
and in the unit's `environment` on NixOS. The option is read-only: read
it wherever the host names the folder, a clone's folder in it being
`services.boomdrive.cloneDirs`'s, and set it nowhere, since evaluation
fails where a host sets it. An `XDG_DATA_HOME` the job takes from
elsewhere, launchd's user domain or the user manager's own environment,
is not seen, so a host that moves the runner's data gives the job its
own:

```nix
launchd.user.agents.boomdrive.serviceConfig.EnvironmentVariables.XDG_DATA_HOME = "/srv/data";  # nix-darwin
systemd.user.services.boomdrive.environment.XDG_DATA_HOME = "/srv/data";                       # NixOS
```

Each module states each kept repository's clone folder as
`services.boomdrive.cloneDirs`: one entry for each address of
`services.boomdrive.accounts`, every drive's of every account, another
machine's drives among them, keyed by the address, `<owner>/<name>`,
its folder `<dataDir>/repositories/<owner>/<name>`, the folder
`flume launch --repository` names. It holds only the repositories
`services.boomdrive.accounts` names, and none the runner's local layer
alone adds. The option is read-only: read it wherever the host names a
clone's folder, and set it nowhere, since evaluation fails where a host
sets it or an entry of it. git run in the folder finds the bare
repository by the folder's own `.git` file:

```nix
config.services.boomdrive.cloneDirs."boomdrivedev/flume"  # ~/.local/share/boomdrive/repositories/boomdrivedev/flume
```

With `services.boomdrive.enable` and crew's module on, each module
gives crew's kept repositories, `services.crew.settings.repositories`,
one entry for each address of `services.boomdrive.cloneDirs`: its `dir`
the clone's folder, `cloneDirs`'s, and its `checkout` the runner's view,
`<repository_root>/<owner>/<name>`, its root `~/Code` where
`settings.repository_root` is unset and `~` the home of the runner's
user. A host writes none of them: an entry the host gives a kept
repository with another `dir` or `checkout` fails evaluation. A
repository of the host's own that the runner does not keep stays the
host's to name in crew's `repositories`, beside the module's entries.

The runner's module puts the runner in the system profile, and each
tool's module puts its tool there, the set's unless the host gives its
own. The runner's `PATH` is the user's profiles, then the system's, so
the runner, the agents Flume launches and your shell run one copy of
each tool. A host that installs its own Flume, sluice and timber says so
in each tool's `package`, `null` for none:

```nix
services.flume.package = null;
services.sluice.package = null;
services.timber.package = null;
```

Each tool's `package`, `services.crew.package` among them, may name the
host's own package instead, and `services.boomdrive.package` replaces
the runner. A host that keeps a tool's file its own sets that tool's
`enable = false`, and installs the tool itself: a host that keeps its
own `~/.config/timber/config.toml` sets `services.timber.enable = false`.

Each of the other tools of the set has a switch of its own, which the
runner's turns on: `services.boomdrive.herdr.enable`,
`services.boomdrive.ghostty.enable`, `services.boomdrive.launcher.enable`,
`services.boomdrive.portless.enable` and
`services.boomdrive.worktrunk.enable` are each on by default where
`services.boomdrive.enable` is, and a host's own value wins, with the
runner or without. Where a switch is on, its tool's `package` is
installed; where it is off, none of it is. So a host with the runner
gets every one of them, and gives the host a way to see its agents:

- It installs herdr, Ghostty and the Boomdrive launcher, made for
  each drive of the host, `Boomdrive` in `/Applications/Nix Apps` on
  macOS or in the desktop's applications on Linux. On macOS a click
  puts `Boomdrive` in the menu bar, and its menu holds an entry for
  each drive, then `Default stream` and `Quit Boomdrive`. On Linux the
  desktop entry has an action for each drive, and a click on the entry
  itself is `Default stream`. A drive's entry runs `flume open` with
  its stream's own session, the stream's `session` in Flume's settings
  or else its name, and `Default stream` runs it with none, which shows
  the default stream's own session. Each shows Flume's words where
  Flume refuses. A drive of another machine has no entry. The menu
  stays in the menu bar until you quit it: after a switch that changes
  the drives, quit it and open it again.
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
  there where that tool's module is on with the set's package, then
  Pending You for Herdr where Pending You is on with the set's, and
  Annotate where plannotator-tui is on with the set's. A host that runs
  its own build of a tool, or turns that tool's module off, gets no
  plugin of the set's for it: where it wants that tool's pane, it lists
  its own build's plugin in `services.boomdrive.herdr.plugins`, and a
  list given is linked as given.
- It sets Flume's `host.multiplexer` to `herdr` where herdr is on, and
  `host.terminal_app` to `ghostty` where Ghostty is on, with the runner
  or without, unless the host names its own in
  `services.flume.settings.host`. Where the host writes Flume's older
  `host.terminal`, it sets no `multiplexer`.
- It installs portless, `services.boomdrive.portless.package`, where a
  dev server's `portless run` and crew's board find it.
- It installs worktrunk's `wt`, `services.boomdrive.worktrunk.package`,
  which crew and sluice's worktree driver call.
- It installs Rex, `services.boomdrive.rex.package`, the other terminal
  Flume drives from the `PATH`. It names Rex in no setting of Flume's,
  so Flume opens herdr until the host names Rex in
  `services.flume.settings`, and it starts no Rex server: Flume's Rex
  profile starts its own.
- It turns on timber's module, which installs timber,
  `services.timber.package`, and links timber's file, and timber's herdr
  plugin is linked with Flume's and sluice's.

Each of the six apps it installs by its own options, herdr, Rex,
Ghostty, the launcher, portless and worktrunk, is the set's by default,
and each may name the host's own package instead, or `null` for none, or
turn its switch off, `services.boomdrive.ghostty.enable = false`, which
also leaves Flume's `host.terminal_app` the host's:

```nix
services.boomdrive.herdr.package = null;
services.boomdrive.rex.package = null;
services.boomdrive.ghostty.package = null;
services.boomdrive.launcher.package = null;
services.boomdrive.portless.package = null;
services.boomdrive.worktrunk.package = null;
```

A host's own launcher is installed as given, and gets no entries.

portless's proxy, which serves each dev server at its `.localhost`
name, is portless's own: the modules start none and trust no
certificate authority of it. The first `portless run` at a terminal
starts it, asking for `sudo` to serve port 443 and to trust its
certificate authority. `portless service install` instead makes it a
service of the host's own that starts at boot; it runs the portless it
was run with, by its store path, so run it again after a switch that
moves portless. An agent's `portless run` in a place has no terminal to
ask for `sudo` in, so it starts no proxy and says how to start one:
start the proxy once on a host before its agents' dev servers answer at
their names. `portless trust` trusts its certificate authority, and is
yours to run. On NixOS, whose trust store the host's configuration
writes, `portless trust` fails: add portless's certificate authority to
`security.pki` yourself, or run portless with `--no-tls`.

timber's serving process, `timber serve`, which serves the host's
registries at one fixed address, is timber's own. timber's herdr pane,
or a timber command, starts it where nothing answers at
`127.0.0.1:7420`, and a host may run it as a service of its own. The
modules start none. A host with a `timber` of its own, in a user's
profile, sets `services.timber.package` to `null` or to its own, so one
`timber` runs: a user's own comes ahead of the system
profile's on `PATH`, and the set's goes unused.

crew's companions each have a switch of their own too,
`services.boomdrive.pendingyou.enable`,
`services.boomdrive.plannotator.enable` and
`services.boomdrive.plannotator-tui.enable`, each on by default where
`services.boomdrive.enable` and crew's module, `services.crew.enable`,
both are, and a host's own value wins, with the runner or without. With
the runner and crew, the module so installs crew's companions:

- It installs Pending You, Plannotator and plannotator-tui,
  `services.boomdrive.pendingyou.package`,
  `services.boomdrive.plannotator.package` and
  `services.boomdrive.plannotator-tui.package`, and adds their herdr
  plugins, Pending You for Herdr and Annotate, to the plugins' default
  after Flume's, sluice's and timber's.
- At each switch, as the set's user, it writes Pending You's folder,
  `~/.config/pendingyou`, before it links the plugins: the launcher
  Pending You's hooks run, `bin/pendingyou-hook`, and its MCP server's
  headers helper, `bin/pendingyou-mcp-headers`, each running the
  Pending You it installs; the manifest, `claude-code.json`; the
  sign-in's Claude folder, `signin/.claude.json`; and Pending You's wake
  mod, `mod`, as Pending You's own `init` copies it there, which wakes a
  session when you answer one of its cards. Each is a regular file,
  written whole and only where it differs, and a missing folder is made
  for you alone. Pending You's sign-ins, the computer's key, its cards
  and its state stay the command line's own, and the switch touches none
  of them. In a session crew started, the launcher runs Pending You's
  Stop check and throws its verdict away, since an agent's last words
  are for its conductor.
- It installs `pendingyou-signin`, the one command you run, once for the
  computer, to sign Pending You in: Claude Code's connection, with the
  folder's own Claude folder, then herdr's popup. Each approval is
  yours, in the browser or by a code on your phone, and no switch runs
  it.

Each of the three is the set's by default, and each may name the host's
own package instead, or `null` for none. With Pending You `null`, no
folder is written and no `pendingyou-signin` installed. The runner's
switch turns each on by default where crew's module is on; without the
runner or without crew, each is off until the host turns it on:

```nix
services.boomdrive.pendingyou.package = null;
services.boomdrive.plannotator.package = null;
services.boomdrive.plannotator-tui.package = null;
```

With the runner and Flume, each switch installs the set's marketplace,
`boomdrive-claude-plugins`, and the Claude Code plugins of the tools it
installs into every Claude Code home your Flume accounts use, as
`flume status` gives each account's home, and into Claude Code's default
home, where your own sessions start (record 0044, point 3). It runs, as
the set's user, Claude Code's own commands alone, finding `claude` on
the service's `PATH` or in `~/.local/bin`:

- `claude plugin marketplace add`, which adds the marketplace `boomdrive`
  or points it at the switch's build, and `claude plugin list`;
- `claude plugin install` for each plugin of a tool the switch installs
  that the home lacks, `claude plugin update` for each whose version is
  not the marketplace's, and `claude plugin uninstall` for each of the
  marketplace's plugins whose tool the switch no longer installs: with
  the runner and crew, that is every plugin the marketplace lists;
- `claude mcp add-json --scope user pendingyou`, Pending You's MCP
  server with the folder's headers helper, where Pending You's folder is
  written and the home names no server `pendingyou`.

Each switch changes nothing else in a Claude Code home: no other
marketplace, plugin, server or setting, and it never removes a server.
A home that installed one of these plugins from another marketplace, as
`plannotator@plannotator`, keeps both until you uninstall your own. A
command Claude Code refuses is said in one line, and stops nothing. A
session already running loads the plugins at its next start, or after
`/reload-plugins`.

Where Pending You's folder is written, each login shell's environment
puts its wake mod, `~/.config/pendingyou/mod`, on
`CLAUDE_CODE_PLUGIN_DIRS`, once and ahead of any paths of yours, so every
session, an agent Flume starts or your own, loads it; a user with no
folder keeps the environment as it was.

With no herdr package, or no plugin, nothing is linked. A host with a
herdr of its own may give it as `services.boomdrive.herdr.package`, and
the plugins are linked with it. A host with no display sets Ghostty and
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

A host without the runner imports the same module and takes only the
tools it turns on, each already built: Flume's, sluice's, crew's and
timber's by their own modules' `enable`, and the others by their
switches. Each tool's own module writes and links its file as it does
with the runner. herdr's plugins follow the tools turned on, and are
linked wherever herdr is on, with Pending You's folder written wherever
Pending You is. Both are the set's user's: on nix-darwin
`system.primaryUser`, under their home, and on NixOS
`services.boomdrive.user`, which is also Flume's, sluice's, crew's and
timber's `user` by default wherever the host names it, with the runner
or without. Without the runner, nothing else runs as that user: no
runner's file, agent or unit, and on NixOS the user does not linger. A
step that would run as the set's user where none is named fails
evaluation, naming the option to set. The launcher holds no drive
without the runner, since a drive gives Flume its stream only with the
runner: it is the set's own, `Default stream` alone. A NixOS host
without the runner that wants Flume, sluice, herdr with their panes,
worktrunk and plannotator-tui:

```nix
{
  imports = [ boomdrive.nixosModules.default ];
  services.flume.enable = true;
  services.sluice.enable = true;
  services.boomdrive = {
    user = "alice";
    herdr.enable = true;
    worktrunk.enable = true;
    plannotator-tui.enable = true;
  };
}
```

It installs the set's Flume, sluice, herdr, worktrunk and
plannotator-tui, links Flume's and sluice's herdr plugins and Annotate
into alice's herdr, and tells Flume herdr is its multiplexer. A host
that imports the module and turns nothing on gets nothing of the set's.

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

With the runner on and a collector named, each switch writes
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

With the runner on and a collector named, the same collector is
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

Without a collector, or without the runner, nothing is written: NixOS
drops the file it wrote, and each nix-darwin switch removes the set's
own document and nothing else in the folder. The host's own
`managed-settings.json` stays its own, and a document of the host's own
named after the set's in Claude Code's order, such as
`20-telemetry.json`, sets a key over the set's. Two things are beyond
the document: a Claude Desktop session's launch environment, which wins
for the variables it sets, and `workspace.host_paths`, which Claude Code
adds only where that launch environment names the Desktop app's
workspaces. A Claude Code that reads no `managed-settings.d` reads no
document, and its sessions export nothing.

Wherever Flume is on, with the runner or without, every Claude Code
session on the host keeps its transcript a year, whatever its account
and its configuration home, so a stage Flume hibernated can be resumed
from its own conversation:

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

With the runner and sluice's module on with a package, the modules keep
the host's check caches, so the checks of each place read the moon cache
and the compiler cache that the merge queue writes, and write neither:
the runner's switch turns `services.boomdrive.caches.enable` on, and a
host's `services.boomdrive.caches.enable = false` wins, keeping both
caches the host's own. Without the runner, or without sluice's module or
its package, it is off.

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
the queue's server.

With the caches on, the modules add two entries to sluice's
`[[caches]]`, through `services.sluice.settings.caches`, and every run of
sluice, a candidate's or a session's through `sluice exec`, takes each
entry's `env` exactly as written, so it reads and writes both caches:
the compiler cache, `<dir>/sccache`, through the queue's server, with
`RUSTC_WRAPPER` the package's `sccache`, `SCCACHE_DIR`,
`SCCACHE_SERVER_UDS` the queue's socket and
`SCCACHE_LOCAL_RW_MODE=READ_WRITE`; and moon's shared worktree cache,
`~/.moon/cache/shared`, with `MOON_CACHE_SHARED_WORKTREE_CACHE=true` and
`MOON_CACHE=read-write`. A host's own entries merge beside the set's. A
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

The flake also gives a shell, its `PATH` the set's runner, Flume,
sluice, crew, timber, boom, herdr, Rex, portless, worktrunk, Pending You,
Plannotator and plannotator-tui, that starts herdr on entering and
leaves you in the shell when herdr ends:

    nix develop github:boomdrivedev/boomdrive

A command run through it, `nix develop github:boomdrivedev/boomdrive
--command <command>`, starts no herdr, and neither does a shell entered
from inside herdr. The shell links no plugin, boom's among them, and
writes no folder of Pending You's: the modules do. It starts no proxy of portless's. This repository's own development shell is
devenv's.

Under a hosted control plane, enroll each partition after the switch,
on the host, as the service's user, by the command the control plane's
page gives, the token on standard input:

    echo <token> | boomdrive enroll --control-plane https://control.example --drive home --repository example/app

No option holds a token or a key. On NixOS, a hosted control plane
needs systemd 256, whose `systemd-creds` keeps the key, and evaluation
fails on an older one.

The runner refuses to start below git 2.48, and says so in its log. A
Mac whose only git is Apple's, where that is older, puts a newer one in
a profile, as `environment.systemPackages = [ pkgs.git ];` does.

The set gives each tool's herdr plugin, `flume-herdr-plugin`,
`sluice-herdr-plugin` and `timber-herdr-plugin`, at its tool's tag, and
crew's companions',
`pendingyou-herdr-plugin` and `plannotator-herdr-plugin`, at the
commits the lock names, which the modules link. A host
without them links one with herdr's own command. Build it to a link of
your own, which keeps nix's garbage collector from it, and link that:

    nix build github:boomdrivedev/boomdrive#flume-herdr-plugin --out-link ~/.local/state/herdr-plugins/flume
    herdr plugin link ~/.local/state/herdr-plugins/flume

A tool's version moves by its input, and an override is the host's
own: its paths are not the cache's, so the host builds them, and the
runner's floors judge it, not this repository's tests. On the command
line:

    nix profile add github:boomdrivedev/boomdrive#flume --override-input flume github:boomdrivedev/flume/v0.22.0

In a host's flake it is `inputs.boomdrive.inputs.flume.url`. Flume's
version and its git crates' hashes are Flume's own flake's, and
sluice's and crew's versions their own flakes', each at the tag it
names.

## Setting up a drive on a Mac Nix does not manage

On a Mac whose programs come from `nix profile add`, one command sets
up a drive of an account under crew, and an agent can run it for you.
Each answer is a flag:

    boomdrive setup --account own --drive home --state-repository example/state \
      --repository boomdrivedev/flume --repository boomdrivedev/sluice \
      --blueprints boomdrivedev/flume --runs ops standing --review 5 4 --json

`--account` and `--drive` name the account and its drive, `--repository`
each repository the drive keeps, and `--state-repository` the account's
crew state repository. `--blueprints` names the drive's blueprints
repository, its first repository where none is given. `--runs <role>
<how>` runs one of crew's roles `standing` or `on-demand`, each role
`standing` where none is given, and `--review <after_changes>
<after_hours>` sets when a review's batch is due, `5 4` where none is
given. `--json` answers in one object, `{"set_up": …}`, or
`{"refused":{"refusal":{"reason":…}}}`. Setup exits 0 when the drive is
set up, 1 when a tool refused or the host is Nix's, and 2 for a usage
error or a host to fix.

Where standard input is a terminal, setup asks on standard error for the
account, the drive, the state repository and the repositories, in that
order, the repositories one a line until an empty one, each only where
no flag gives it and setup's own file on the host does not. With no
terminal, a missing answer is a usage error naming each missing flag,
so an agent learns every flag it must give from one run.

Setup checks before it makes or writes anything: that the host is macOS;
that `gh`, `herdr`, `launchctl`, `hostname` and `crew` are on its `PATH`;
that `hostname -s` gives a name crew takes; each answer's form; and
GitHub's sign-in, `gh auth status`, which the state repository needs. It
names Claude Code's sign-in, `claude auth login`, and Pending You's,
`npx -y pendingyou@latest init`, where either is missing, and goes on,
since only crew's agents need them. Then, in order, it:

1. makes the state repository private with `gh repo create`, where `gh
   repo view` finds none;
2. names the drive in crew's file, `~/.config/crew/teams.json`, by `crew
   drive set <drive>`, with each role's `--runs` and the drive's
   `--review`, never `--flume`, and the Mac's own values: this host, a
   session named for the drive, the repository root as its folder, the
   account for each role, and the runner's clone and view of each
   repository;
3. writes the runner's file, `~/.config/boomdrive/config.toml`, by the
   keys Nix's module writes for the same account, its first line saying
   setup wrote it, only where it changed. A file of your own there is
   moved once to `config.toml.before-setup`, and named; `config.local.toml`
   is left as it is;
4. links the set's herdr plugins from `share/herdr/plugins` of
   `~/.nix-profile`, else `~/.local/state/nix/profile`, by `herdr plugin
   link`, each one herdr already lists left as it is. Where the profile
   holds none, it names `github:boomdrivedev/boomdrive#herdr-plugins`;
5. writes `~/Library/LaunchAgents/io.github.agentplot.sluice.plist`,
   sluice's nix-darwin agent under setup's own label, which runs `sluice
   daemon` from your profile once the Nix store is mounted and logs to
   `~/Library/Logs/sluice-daemon.log`, so sluice's host answers each of
   Flume's reads, and loads it into your login with `launchctl
   bootstrap`, booting it out first only where the plist changed. It
   writes no file of sluice's;
6. writes `~/Library/LaunchAgents/io.github.agentplot.boomdrive.plist`,
   nix-darwin's agent under setup's own label, which runs `boomdrive run`
   from your profile once the Nix store is mounted and logs to
   `~/Library/Logs/boomdrive.log`, and loads it the same way.

Run again with the same answers, setup changes nothing. A later change
to the drive's repositories is setup's too, every other answer taken
from what the host holds:

    boomdrive setup --add-repository boomdrivedev/crew
    boomdrive setup --remove-repository boomdrivedev/sluice

A repository removed is let go by the runner by its own rules. A second
drive is set up by a run naming it, and the runner's file keeps both.

Setup starts no agent of crew's. Once it is done, `crew main up <drive>`
starts the drive's main level, whose standing agents you talk to.

On a host Nix manages, where `~/.config/boomdrive/config.toml` is a link
the modules made, setup refuses, writes nothing and runs nothing: a drive
of that host is set in `services.boomdrive.accounts`.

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
`poll_interval` after the start of the one before, sooner, after a pass
that reported, where a lease not yet lapsed would lapse first, at
once when the control plane wakes the runner, and at once when Flume's
status changes. The runner says once that its control plane could not
be read, and once that it is read again.

While it carries a control plane's parts, the runner holds one
subscription to flume host, Flume's resident, on its socket,
`host-<key>.sock` in `$FLUME_USER_SCRATCH` or `/tmp/flume-<uid>`,
speaking with it the protocol of flume host at Flume 0.45.0, number 4,
and takes its answer only where it names that protocol; it keeps the
latest status flume host sends; it runs no `flume --json status` of its
own. Each status that differs from the one held wakes
every part. `--once` asks flume host for the status once for each read.
Where no flume host answers, Flume's status cannot be read, and a pass
launches nothing; the runner tries again after a second, doubling up to
a minute, and says `boomdrive: flume host does not answer: <why>` once
and `boomdrive: flume host answers again` once it does.

Each keeping pass, after it links the drives and before it keeps the
repositories, gives flume host on that socket the repositories that the
configuration gives each drive with a `cloud_id` or a link, by that
drive's id, whole in one ask,
`{"ask":"repositories","drives":{"<id>":["<owner>/<name>", …]}}`: each
id once, its repositories in the configuration's order, each once,
those whose clone is not made among them. A runner that carries no part
gives them too, and connects to flume host for nothing else. Where no
drive names a cloud drive, the pass asks nothing, but the first such
pass after one of the same run that gave drives gives one ask naming no
drive, so flume host holds none of the runner's. flume host keeps them
and sends each drive's to the cloud on the socket of each account whose
`host.toml` names the drive; the runner writes no file of flume's. Where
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
  it, and the leases the runner holds;
- takes each launch offered under a lease, for a repository the runner
  keeps, and none in one it drains but a launch found by its mark, once
  each launch it comes after has landed and while its stream has room
  as Flume's status gives it. Each becomes one `flume launch`, naming its kind, stream, priority and intent only as
  the launch gives them, its recipients as the launch gives them with
  the runner one more after them, `--recipient boomdrive`, where it
  names any, marked `boomdrive:<id>`. Each names its drive,
  `--drive <id>`: the `cloud_id` of the configured drive that keeps its
  repository, read from the pass's configuration, else its link, made
  at the launch's turn where it has none and one attached drive matches
  its name, where an attachment of the host names it, each account's
  `host.toml` in `$XDG_CONFIG_HOME/flume/accounts`, else
  `~/.config/flume/accounts`, read at the launch's turn; else `local`. A
  launch never names a drive in the cloud that its own drive does not
  name, so a drive with no `cloud_id` and no link keeps its places on
  the host whatever the host is attached to. Where a drive's `cloud_id`
  or link is one no attachment names, each of its launches names
  `local`, the link is kept, and the runner says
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
file holds the answer, does the runner confirm the ends the status gives
pending for it, by `flume --json confirm --recipient=boomdrive -- <key>…`,
one call for each launch naming each end's delivery key, keeping nothing
of the answer. Until then each end stays owed in Flume, so losing the
runner's report loses no end. A confirmation Flume refuses, or could not
run, is said in one line and made again at a later pass whose report is
taken. A dropped repository's clone stays while a place's record is
pending for the runner. A launch that names no recipient is given none
of the runner's, so Flume's default is its recipient, and Flume owes the
runner nothing of it.

The runner runs with Flume 0.45.0 or later, the first whose flume host
takes the drives' repositories, its socket's protocol number 4. Where
`flume --version` names an older version, or none, no offer is launched
and nothing is confirmed, and the runner says so once until Flume's
version changes; acts and statuses go on.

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
`asks.rec` and `plan.rec` at `<label>/main`, keeping its caches under
`<data>/control/crew/`, and lists the runner branches,
`<label>/runner/*`, by `git ls-remote`. A listing still going at thirty
seconds is stopped with everything it started, as a fetch is, and the
partition is named unread and pulled again at the next pull. weir-branch,
which reads each branch and writes the runner's, stops each try of its
fetch, listing and push at the same limit: a stopped read leaves the
partition unread, and a stopped write its report unsent, as any read or
write that fails. The listing, and each try of weir-branch's, also ends
at the runner's stop as at its limit, and none begins after it: a
listing or a read so ended leaves the partition unread, and a write its
report unsent. It answers
on the runner's branch, `<label>/runner/<host>`, in crew's formats:
`runner.rec`, `answers.rec`, `places.rec` and `repositories.rec`, and,
once a preview is answered there, `previews.rec`,
under the descriptor this repository proposes for crew to hold. At
every write of the branch, `repositories.rec` names each repository of
the partition's drive the runner keeps, the drive named by the
partition's label, by its address with its clone's folder, where Flume
cuts its places, and none of another drive's; where no drive of the
configuration has the label, it names none, and one line says so. A
preview leaves the runner's branch once its done is answered, with what
the done put away; or once its work has left crew's plan and it is no
longer up, a bolt's work leaving with its `Bolt` record. A preview
request names the host that brings it up, and one naming no host is
given nothing. It pushes no other ref, and never with force. A
kit's launch that names no host is claimed on that branch, and taken
once no other runner's branch answers it. A launch a drop names no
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
in the devenv shell: `devenv shell -- moon run :#check-fast`. The gate,
`.config/sluice.toml`, requires of every branch the tasks tagged
`check-static` alone, each project's format, lint and type check, so no
test and no build runs in it. Each crate
is a moon project of its own, `boomdrive`, `boomdrive-control`,
`boomdrive-crew` and `boomdrive-hosted`, beside
`nix`, which holds the flake, its modules and the cache's workflow,
`site`, which holds the site, `site/`, and the workflow that publishes
it, and `root`, which holds what spans the tree. The site's working rules
are `site/CLAUDE.md`.
