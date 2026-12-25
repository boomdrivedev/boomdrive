# control-plane-interface Specification

## Purpose
The one interface through which the runner reaches its control plane, by a pull and a report. It covers what passes over it: the host's hello, launches offered under leases, acts on a launch, commands, inboxes to carry, terminals, and the runner's report. It also covers how the configuration chooses the implementation, and the cases every implementation passes. crew's implementation is built now. A hosted control plane's is named and left unbuilt, and the interface carries the cloud's runner contract so that it can take crew's place. Nothing that passes over it names a kinds file or a kind's source: a launch names its kind, and where the host's kinds come from is its Flume configuration (core.2, core.5, core.12; record 0002; boomdrive-cloud records 0005, 0009, 0017 and 0022).

## Requirements

### Requirement: The control plane is reached through one interface

The runner SHALL reach its control plane only through `boomdrive-control`'s `ControlPlane` interface, served as parts: a pull, which takes the runner's hello and the part's share of its report, a report, which takes that share, and `owns`. No code outside an implementation SHALL name crew, its records or a hosted control plane's protocol. The one list of implementations, `crates/boomdrive/src/planes.rs`, SHALL name each by its word and its opener alone (core.2).

#### Scenario: Only crew's crate names crew

- **WHEN** the sources of `crates/boomdrive` and `crates/boomdrive-control` are read
- **THEN** no file names `boomdrive_crew` but `crates/boomdrive/src/planes.rs`, and `boomdrive-control` depends on no implementation

### Requirement: A pull gives what the control plane wants, in its order

A pull SHALL give the control plane's wants of the host in the control plane's order, each an offer of a launch under a lease, an act on a launch, a command, an inbox to carry or a preview. With them it SHALL give the terminals to open, and the runner's report as the control plane last held it, or none. A pull that cannot be read SHALL give `Unread` with words saying why, and the runner SHALL then act on nothing that pass.

#### Scenario: Wants in order

- **WHEN** the fake control plane holds an offer of launch `a`, then a priority of `a`, then a command `c`
- **THEN** a pull gives the offer, the act and the command in that order

#### Scenario: A pull that cannot be read

- **WHEN** the fake control plane refuses a pull with the words `no network`
- **THEN** the control pass names `no network`, reads Flume's status for the hello, runs no `flume` command but `flume --version`, and reports nothing

### Requirement: Work carries the control plane's ids and leases

Every want SHALL carry an id the control plane gave, which the runner SHALL never read into. An offer, a command and a preview SHALL carry a lease: its number, and its expiry or no expiry where the control plane never moves the work. An act SHALL name its launch and that launch's lease number. The report's leases SHALL name each launch's, command's and preview's id with its lease number.

#### Scenario: An offer's lease kept with its answer

- **WHEN** the fake control plane offers launch `a` under lease number 3, and the runner launches it
- **THEN** the runner's report holds `a` under lease 3, and its next report names 3 with `a`

#### Scenario: A preview's lease among the report's leases

- **WHEN** a report holds launch `a` under lease 3 and preview `p` under lease 5
- **THEN** its leases are `a` with 3 and `p` with 5

### Requirement: A launch names what Flume is to be given

An offer's launch SHALL hold its repository, kind and name. It MAY hold its base, brief, stream, priority, intent, recipients, held stages with their words, a held submission, the launches it comes after and its agent settings. Its kind SHALL be the kind as the control plane gave it, a name or an identity `<source>/<name>@<version>`, and the launch SHALL hold no kinds file and no kind's source apart from it (core.5).

#### Scenario: An offer with every field

- **WHEN** the fake control plane holds an offer giving every field of a launch, its kind `crew/crew-planner`
- **THEN** a pull gives each field as the fake holds it, its kind `crew/crew-planner`, and the runner's report holding the offer round-trips through JSON unchanged

### Requirement: The runner's report is reported whole

A report SHALL take the runner's whole report: each launch with its lease number, the repository it was answered in where the runner recorded one, its answer and carried statuses, and each act, command, inbox and preview, by id. A report file or a message that names no repository for a launch SHALL read as recording none, and one that names no previews SHALL read as holding none. A second report of the same report SHALL change nothing the control plane holds.

#### Scenario: A report sent twice

- **WHEN** the runner reports the same report twice to the fake control plane
- **THEN** the fake control plane's last report is the same after the second report as after the first

#### Scenario: A report from before

- **WHEN** a report's JSON names no repository for launch `a` and no previews, and a hello's JSON names no drained repository
- **THEN** each reads, `a` recording no repository, the report holding no preview and the hello naming none drained, and each round-trips through JSON unchanged, the report written with no `previews`

### Requirement: A report's answer names what is let go and what is refused

A report's answer SHALL name the ids the control plane carries no more, which the runner SHALL drop from its report, and the ids whose reports it refused because their leases are no longer the runner's, with its words. A report that cannot be sent SHALL give `Unsent`, and the runner SHALL keep its report to send at the next pass.

#### Scenario: A report not sent

- **WHEN** the fake control plane refuses a report
- **THEN** the runner's report file holds every answer of the pass, and the next pass reports them

#### Scenario: A launch let go

- **WHEN** the fake control plane answers a report naming launch `a` as carried no more
- **THEN** `a` leaves the runner's report, and later reports do not carry it

#### Scenario: A preview let go

- **WHEN** the runner has brought up the preview `home/30`, and the fake control plane answers a report naming `home/30` as carried no more
- **THEN** a line reads `home/30: let go by the control plane`; `home/30` leaves the runner's report, and later reports do not carry it; and no `sluice release` is run

### Requirement: The configuration chooses the implementation

The runner SHALL open each implementation an account of the configuration names, from the list in `planes.rs`, in the list's order, handing each the table of its name, the `poll_interval`, and, for each part it opens, a say and a wake of that part's own, which it calls to wake that part when its control plane pushes the part's work. This binary SHALL carry `crew` and `hosted`. Any other word SHALL be refused, naming the words this binary carries (record 0054).

#### Scenario: The hosted control plane named

- **WHEN** the account `own` says `control_plane = "hosted"`, and the configuration holds a `[control_plane.hosted]` table naming a partition
- **THEN** the runner opens the hosted implementation with that table, and names no word as one this binary does not carry

#### Scenario: A word not carried

- **WHEN** the account `own` says `control_plane = "elsewhere"`
- **THEN** the configuration is refused, naming `elsewhere` as a control plane this binary does not carry and naming `crew` and `hosted`

### Requirement: Every implementation passes the shared cases

`boomdrive-control` SHALL hold the cases every implementation passes, each over a harness that makes a control plane holding given wants: the wants given in order; a reported answer and status coming back in the next pull's report; a second report changing nothing; a settled want still given, which the runner answers from its report; and each want's id owned by its giver. The fake control plane, crew's implementation and the hosted implementation SHALL each run them.

#### Scenario: The fake control plane passes

- **WHEN** `boomdrive-control`'s tests run the shared cases over the fake control plane
- **THEN** every case passes

#### Scenario: crew's implementation passes

- **WHEN** `boomdrive-crew`'s tests run the shared cases over a bare state repository holding crew's records
- **THEN** every case passes

#### Scenario: The hosted implementation passes

- **WHEN** `boomdrive-hosted`'s tests run the shared cases over a fake hosted control plane on the loopback address, holding the wants of one partition
- **THEN** every case passes

### Requirement: The protocol is held in the hosted implementation's crate alone

The runner protocol's files and types SHALL be held in `crates/boomdrive-hosted` alone, which SHALL depend on no crate of the tree's but `boomdrive-control`. Only the binary's crate SHALL depend on it, and of the binary's sources only `planes.rs` SHALL name it, as it names crew's (core.2, core.42).

#### Scenario: Only the hosted implementation's crate holds the protocol

- **WHEN** the sources of `crates/boomdrive` but `planes.rs`, and every file of `crates/boomdrive-control` and `crates/boomdrive-crew`, are read, and every file under `crates/` outside `crates/boomdrive-hosted` is listed
- **THEN** none names `boomdrive_hosted` or `boomdrive-hosted`, none's name ends `.schema.json`, `planes.rs` opens `boomdrive_hosted`, only `boomdrive` depends on `boomdrive-hosted`, and `boomdrive-hosted` depends on `boomdrive-control` alone of the tree's crates

### Requirement: An act asks one thing of its launch's place

An act SHALL ask one of these of its launch's place:

- a retry, with its stage and its words where it names them, and whether it names the submission;
- a land, which asks for the landing of its launch's work, and holds nothing but its launch;
- a confirm, which asks ends of the place taken as delivered to one recipient;
- a hold, which asks that the move the place waits on its caller for be held under its words for its bound;
- a drop;
- a priority, with its number;
- a done.

#### Scenario: An act of each sort

- **WHEN** an act of each sort, a land, a confirm and a hold among them, is written by `boomdrive-control`'s types and read back
- **THEN** each reads back equal, and the land's `what` is written as `"land"`, holding nothing more

### Requirement: A preview names a repository, a branch and a revision, under a lease of its own

A preview SHALL hold its id, a lease, its repository's address, a branch, a revision and whether it is done. Not done, it asks the host to bring up the preview of the branch at the revision; done, it asks the host to put away the preview of that repository and revision it brought up. It SHALL name no word of sluice's, and SHALL be written as `{"preview": {"id", "lease", "repository", "branch", "revision", "done"}}` (core.55).

#### Scenario: A preview of each kind

- **WHEN** a preview not done and a preview done are written by `boomdrive-control`'s types and read back
- **THEN** each reads back equal, the first written as `{"preview": {…}}` holding `"done": false`

### Requirement: The report holds what the runner answered of each preview

The report's `previews` SHALL hold, by id, what the runner answered of each preview: its lease, the repository and revision it named, whether it was done, its outcome, `held`, `done` or `refused`, the tool's text and the words where it has them, the tool's listing of it where carried, and its time (core.55). A report holding no preview SHALL be written with no `previews`.

#### Scenario: A report holding a preview

- **WHEN** a report holding a preview answered `held`, with a carried status, is written by `boomdrive-control`'s types and read back
- **THEN** it reads back equal, the preview written under `"previews"`

### Requirement: An implementation serves its control plane as parts

An implementation SHALL serve its control plane as one or more parts, in its table's order, each a `Part` holding a label, given once among its parts, and a `ControlPlane` of its own. crew's implementation SHALL give a part for each partition of its table, a drive, and the hosted implementation a part for each partition of its table, an account's enrollment (record 0026; record 0028; core.49).

#### Scenario: crew's partitions as parts

- **WHEN** crew's table names the partitions `home` and `work`
- **THEN** crew's implementation opens two parts, `home` then `work`

#### Scenario: The hosted partitions as parts

- **WHEN** the hosted table names the partitions `home` and `work`
- **THEN** the hosted implementation opens two parts, `home` then `work`

### Requirement: A part says which ids are its own

`ControlPlane` SHALL say, by `owns`, whether an id is one it gives. Every want a part gives SHALL carry an id that part owns and no other part of its implementation owns. The runner SHALL keep each part's share of its report by `owns`, and SHALL read no id itself.

#### Scenario: crew's ids by partition

- **WHEN** crew's parts `home` and `work` each give a launch numbered 1
- **THEN** `home` owns `home/1` and not `work/1`, and `work` owns `work/1` and not `home/1`

#### Scenario: The hosted ids by partition

- **WHEN** the hosted parts `home` and `work` each give a launch `l-1`
- **THEN** `home` owns `home/l-1` and not `work/l-1`, and `work` owns `work/l-1` and not `home/l-1`

### Requirement: A confirm holds the one recipient it confirms as and each delivery key

A confirm SHALL ask that each end of its launch's place it names by its delivery's key be taken as delivered to the one recipient it names. It SHALL hold its `recipient` and its `deliveries`, each a delivery's key as Flume gave it, in the control plane's order, and nothing else, and SHALL be written as `{"confirm": {"recipient": …, "deliveries": […]}}` (core.56).

#### Scenario: A confirm's form

- **WHEN** a confirm of two keys as `scratch/planner` is written by `boomdrive-control`'s types and read back
- **THEN** it reads back equal, and its `what` is written as `{"confirm": {"recipient": "scratch/planner", "deliveries": ["change--a/0a1b2c3d/stage/code/1/delivered", "change--a/0a1b2c3d/submission/1/landed"]}}`, its keys in the order it was given them

### Requirement: A report's answer names which statuses were taken

A report's answer SHALL name each launch whose carried status the control plane took with the report it answers, and no other, so the runner confirms an end only once its control plane has it (core.2, core.54; record 0030 as amended on 2026-11-09). An answer that names no statuses taken SHALL read as naming none.

#### Scenario: A status taken and one left

- **WHEN** the fake control plane is reported launches `a` and `b`, each with a carried status, and launch `c` with none, and the test leaves `b`'s status
- **THEN** its answer names `a`'s status taken, and neither `b`'s nor `c`'s

#### Scenario: An answer from before

- **WHEN** a report's answer is written by `boomdrive-control`'s types naming a status taken, and an answer's JSON names no statuses taken
- **THEN** the first round-trips unchanged; and the second reads as naming none, and is written back with no `statuses_taken`

### Requirement: A hello names each drive's repositories, and reads with none where it names none

A hello SHALL carry each drive the runner names, with each repository's address and its clone's container, and SHALL round-trip through JSON unchanged. A hello's JSON that names no drives SHALL read as naming no drive.

#### Scenario: A hello naming its drives

- **WHEN** a hello names the drive `home` with `example/crew` at `/data/repositories/example/crew`, and the drive `work` with none
- **THEN** it round-trips through JSON unchanged

#### Scenario: A hello from before its drives

- **WHEN** a hello's JSON names no drained repository and no drives
- **THEN** it reads naming none drained and no drive

### Requirement: A land is written as the word land

A land SHALL name no stage, no words and no other word of Flume's, and SHALL be written as the word `land` (core.53).

#### Scenario: A land's form

- **WHEN** a land is written by `boomdrive-control`'s types and read back
- **THEN** it reads back equal, and its `what` is written as `"land"`, holding nothing more

### Requirement: A hold holds its words and its bound

A hold SHALL ask that the move its launch's place waits on its caller for be held under its words until its bound passes. It SHALL hold its `words`, as the control plane gave them, and its `bound_interval`, how long the hold holds in whole seconds, and nothing else, and SHALL be written as `{"hold": {"words": …, "bound_interval": …}}` (core.59; Flume's 130).

#### Scenario: A hold's form

- **WHEN** a hold under the words `the user sends it on the landings card, row 3` for 28800 seconds is written by `boomdrive-control`'s types and read back
- **THEN** it reads back equal, and its `what` is written as `{"hold": {"words": "the user sends it on the landings card, row 3", "bound_interval": 28800}}`

### Requirement: A part's share names each place it did not launch, with no lease

`Report` SHALL hold `unleased`: each place by its path as Flume printed it, with the address of its repository and its status as Flume printed it, carried. It SHALL never be written to the report file, and SHALL read as none where a report lacks it. A part SHALL let go of nothing, refuse nothing and confirm no end of what `unleased` holds, and no want SHALL name it (record 0054; core.10, core.35, core.54).

#### Scenario: A report written with unleased places

- **WHEN** a report holding one launch and one unleased place is written by `boomdrive-control`'s types and read back
- **THEN** it reads back with the launch and no unleased place

#### Scenario: The fake holds what it is handed

- **WHEN** the fake control plane is reported a share holding the unleased place `/p/places/note--by-hand`
- **THEN** the report it holds names that place, and its answer lets go of nothing

### Requirement: A control plane says whether the runner alone reads it

`ControlPlane` SHALL say, by `read_through_the_runner`, whether the readers of its places reach the host only through the runner. Each implementation SHALL say it. The hosted implementation SHALL say true. Crew's implementation SHALL say false. See core.54 and record 0030 as amended on 2026-11-26.

#### Scenario: A hosted control plane is read through the runner

- **WHEN** the hosted parts `home` and `work` are open
- **THEN** each part says true

#### Scenario: Crew's control plane is read on the host

- **WHEN** crew's part is open
- **THEN** it says false

### Requirement: A hello names each kept repository's status, and reads with none where it names none

A hello SHALL carry each kept repository's status by its address, printed as Flume printed it or missing with words. It SHALL round-trip through JSON unchanged. A hello's JSON that names no statuses SHALL read as naming none.

#### Scenario: A hello naming a repository's status

- **WHEN** a hello names `example/crew`'s status as Flume printed it
- **THEN** it round-trips through JSON unchanged, as a missing status does

### Requirement: A hello names the drive each drive's launches go to, and reads with none where it names none

A hello SHALL carry, for each drive the runner names, the drive that its launches go to: a cloud drive's id, or `local`. It SHALL round-trip through JSON unchanged. A hello's JSON that names no such drive SHALL read as naming none (`a-launch-goes-to-the-cloud-drive-its-repositorys-drive-names`).

#### Scenario: A hello naming each drive's target

- **WHEN** a hello names the drive `home` with its launches going to `drv-a`, and the drive `work` with its launches going to `local`
- **THEN** it round-trips through JSON unchanged

#### Scenario: A hello from before its targets

- **WHEN** a hello's JSON names no drained repository, no drives and no drive's target
- **THEN** it reads naming none drained, no drive and no drive's target

### Requirement: A control plane names the floor of a pass that a change of Flume's status wakes

`ControlPlane` SHALL name, by `status_wake_floor`, the least time from the start of one of a part's passes to the start of a pass that a change of Flume's status heard makes due. Each implementation SHALL name it. Crew's implementation SHALL name 15 seconds. The hosted implementation SHALL name zero. The fake control plane SHALL name zero unless a test gives it one (sluice-host-alone-fetches-and-only-when-an-act-asks).

#### Scenario: A hosted part's floor

- **WHEN** the hosted parts `home` and `work` are open
- **THEN** each part names zero

#### Scenario: Crew's part's floor

- **WHEN** crew's part is open
- **THEN** it names 15 seconds

### Requirement: A pull is told whether a change of Flume's status alone made its pass due

Each pull SHALL be told what made its pass due: a change of Flume's status heard, or anything else, which is the part's first pass, its timer, a lease, its implementation's wake or `boomdrive run --once`. A pass that a change and any of the others made due SHALL be told as the others. An implementation MAY read its copy of its control plane's state at a pass a change alone made due. The hosted implementation and the fake control plane SHALL answer both alike.

#### Scenario: What each pass's pull is told

- **WHEN** the runner carries `home`, whose floor is 15 seconds, with `poll_interval` one minute: its first pass runs, a change is heard, and once the change's pass has run its implementation wakes it
- **THEN** the first pull is told of no change, the second, 15 seconds in, of a change, and the third of no change

#### Scenario: A change heard as the timer comes due

- **WHEN** a change was heard and the part's timer is due at the same instant
- **THEN** one pass runs, and its pull is told of no change

#### Scenario: One pass

- **WHEN** `boomdrive run --once` makes its control pass
- **THEN** its pull is told of no change
