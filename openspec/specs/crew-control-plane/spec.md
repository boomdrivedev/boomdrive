# crew-control-plane Specification

## Purpose
crew's implementation of the control-plane interface, the one crate that names crew. It reads crew's records at one tip of each partition's drive branch, `<label>/main`: the requests crew writes, its roles that run as Flume kinds, its asks and its plan. It gives them to the runner as offers and acts under the lease number 1 with no expiry, since crew never moves work once a host's runner holds it. A request naming a host is that host's runner's. A launch naming none, a kit's work, is taken by a runner whose configuration keeps its repository, which claims it on its own branch and gives it only once no other runner's branch answers it. It writes the runner's answers, and Flume's status of each place, on the runner's own branch, `<label>/runner/<host>`, in crew's formats field for field, and pushes no other branch. It names no kinds file: a role's kind is given as its identity, which the host's Flume resolves (core.2, core.5, core.10; crew record 0052; crew's `teams-cross-to-flume-as-their-bolts-land` Decision 4 and `roles-run-as-flume-kinds` R1 to R4, as built at crew `9913f249`; crew's `the-team-machinery-leaves` Decision 4).

## Requirements

### Requirement: crew's table names the host and the partitions

crew's implementation SHALL open from `[control_plane.crew]`:

- `host`, crew's name for this host, required, with no default;
- `partitions`, at least one, each a `label` given once and a `state_repository` as `owner/name`.

A missing or malformed key SHALL be refused, naming the key and the file. Any other key SHALL be refused as one crew's implementation does not read; a refusal of `kinds` SHALL say kinds are Flume's host configuration (core.5).

#### Scenario: The table read

- **WHEN** the table says `host = "host-a"` and one partition `home` with `state_repository = "example/home-state"`
- **THEN** crew's implementation opens for host `host-a`, serving `home` from `example/home-state`

#### Scenario: No host

- **WHEN** the table names no `host`
- **THEN** it is refused, naming `host` and the configuration file

#### Scenario: A label twice

- **WHEN** two partitions say `label = "home"`
- **THEN** it is refused, naming `home`

#### Scenario: A kinds file named

- **WHEN** the table holds `kinds = { crew = "/k/kinds.toml" }`
- **THEN** it is refused, naming `kinds` as a key crew's implementation does not read and saying kinds are Flume's host configuration

### Requirement: A state repository is reached through the host's own credential helper

A state repository SHALL be reached at `https://github.com/<owner>/<name>.git` by the runner's git calls, through the host's git credential helper. crew's table SHALL hold no credential (core.4).

#### Scenario: A token in crew's table

- **WHEN** `[control_plane.crew]` says `token = "..."`
- **THEN** it is refused, naming `token` as a key crew's implementation does not read, and the value appears in no output

### Requirement: crew's records are read at one tip of each partition's drive branch

At each pull, for each partition, crew's implementation SHALL read `requests.rec`, `roles.rec`, `asks.rec` and `plan.rec` at one tip of `<label>/main`, from the partition's copy of crew's state, a bare cache of its own, `<data>/control/crew/<owner>/<name>/<label>.git`. A file missing at the tip SHALL hold nothing. It SHALL read every `<label>/runner/*` branch the copy holds, taking its own host's answers and places from the report the runner hands the pull (record 0026).

#### Scenario: A file missing at the tip

- **WHEN** `home/main`'s tip holds `requests.rec` and no `roles.rec`
- **THEN** the pull gives the requests for this host, and offers no role's run

#### Scenario: Two partitions of one state repository

- **WHEN** crew's table names the partitions `home` and `work`, both at `example/state`
- **THEN** `home`'s part reads through `<data>/control/crew/example/state/home.git`, `work`'s through `<data>/control/crew/example/state/work.git`, and neither writes in the other's

### Requirement: A partition that cannot be read hides only its own work

Each partition SHALL be a part of its own. A part whose `<label>/main` cannot be read SHALL give `Unread`, with its words, while every other part pulls on its own. A part's report SHALL write its partition's runner branch, with its let-go, and SHALL give `Unsent`, naming the branch, where it could not write it.

#### Scenario: One partition missing

- **WHEN** partition `work`'s state repository has no `work/main` and `home`'s holds requests for this host
- **THEN** `home`'s part gives `home`'s requests, and `work`'s part is unread, naming `work/main`

#### Scenario: No partition read

- **WHEN** no partition's state repository can be read
- **THEN** every part is unread, each naming its own

#### Scenario: One partition missing at a report

- **WHEN** this host is `host-a`, partition `work`'s state repository has no `work/main`, and `home`'s unit `u` is tidied and gone from its plan
- **THEN** `home`'s part writes `home/runner/host-a`, its let-go names `u`'s launch, and `work`'s part's report is unsent, naming `work/runner/host-a`

### Requirement: Each request for this host is a want under the lease number 1

crew's implementation SHALL give each request for this host, in `Request` order, as a want with the id `<label>/<Request>` and the lease number 1, with no expiry. A request naming a `Host` SHALL be for the host it names, and for no other. A launch naming no `Host`, and an act on one, SHALL be for this host as the requirements below give them. A request whose work has left crew's plan, a dropped launch and a moot priority SHALL be given only as the requirements below give them.

#### Scenario: Only this host's requests

- **WHEN** `requests.rec` holds launches naming `Host: host-a` and launches naming `Host: host-b`, and the host is `host-a`
- **THEN** the pull gives `host-a`'s alone, in `Request` order, each under lease 1

### Requirement: A launch naming no host is given only where this runner keeps its repository

A launch naming no `Host` that no runner answers SHALL be for this host only where its `Repo` is a repository the runner keeps: an address among the hello's repositories, or a name alone that exactly one of them has as its name. Where the runner keeps no such repository, crew's implementation SHALL give nothing for the launch and write nothing of it, so that another host's runner may take it. Where two addresses the hello names share the name, it SHALL give nothing and name both in its log.

#### Scenario: A kit named by its name alone

- **WHEN** a launch naming no `Host` says `Repo: crew`, and the hello names `example/crew` and `agentplot/flume`
- **THEN** the launch is for this host, its repository `example/crew`

#### Scenario: A repository not kept

- **WHEN** a launch naming no `Host` says `Repo: agentplot/sluice`, and the hello does not name it
- **THEN** the pull gives nothing for it, and the runner's branch holds no answer to it

### Requirement: A launch naming no host is claimed before it is given

A launch naming no `Host` that no runner's branch answers and no drop names SHALL be claimed at a pass the part's timer makes: crew's implementation SHALL write its branch with the launch's `Answer` `held`, its words saying this host's runner claims it, one write for every claim of the pull, and SHALL give nothing for it at that pass.

#### Scenario: Claimed alone

- **WHEN** `host-a` and `host-b` both keep `example/crew`, launch 20 names no `Host` and says `Repo: example/crew`, no runner's branch answers it, and `host-a`'s host has room
- **THEN** `host-a`'s pull writes `home/runner/host-a` with request 20's `Answer` `held`, and gives nothing for 20
- **AND** its timer's next pass fetches, reads `home/runner/host-b` holding no answer to 20, and gives an offer `home/20`

#### Scenario: Another's claim seen

- **WHEN** after `host-a`'s claim of launch 20, `home/runner/host-b` holds an answer to 20
- **THEN** the next pass of `host-a`'s timer writes its branch without the answer to 20 and gives nothing for it

#### Scenario: Taken elsewhere

- **WHEN** `home/runner/host-b` answers launch 20 before `host-a`'s pull
- **THEN** `host-a`'s pull writes nothing of 20 and gives nothing for it

### Requirement: A launch naming no host is claimed only while the host has room

crew's implementation SHALL claim a launch only while the hello's capacity gives the host room, its `room` `null` or above zero, so that a host with none leaves the launch for a host that has.

#### Scenario: No room on the host

- **WHEN** no runner's branch answers launch 20, and the hello's capacity gives `room` 0
- **THEN** the pull claims nothing and gives nothing for 20

### Requirement: A claim stands until the runner answers its launch

A claim SHALL stand on the runner's branch until the runner's report answers its launch, or a drop names its launch, when it SHALL leave at the branch's next write. At every later pull, a launch the runner's report answers SHALL be given, save a dropped launch the runner has not launched. One only its own claim answers SHALL be given once the claim is checked, while no drop names it. One another branch answers too SHALL be withdrawn at the timer's pass.

#### Scenario: A claim waiting for its stream's room

- **WHEN** `host-a` holds the checked claim of launch 20 and the runner leaves the offer unanswered for want of room in its stream
- **THEN** the report's write keeps request 20's claim on `home/runner/host-a`, and the next pull gives the offer again, a pull that a change made due among them

#### Scenario: A claim found again after a stop

- **WHEN** `host-a`'s runner stopped between its claim of launch 20 and its check, and starts again with `home/runner/host-b` answering 20 as well
- **THEN** `host-a`'s first pull withdraws its claim of 20 and gives nothing for it

#### Scenario: A claimed launch dropped

- **WHEN** `home/runner/host-a` holds `host-a`'s claim of launch 20, the runner left the offer unanswered for want of room, and request 21, naming no `Host`, drops 20
- **THEN** `host-a`'s pull gives nothing for 20 or 21, and its next report's write leaves `home/runner/host-a` holding no answer to 20

### Requirement: A withdrawn launch is claimed again in the name order of its claimants

A launch crew's implementation withdrew SHALL be claimed again only while no other branch answers it, and no sooner than as many pulls later as its host's place, counting from 1, in the name order of the hosts whose claims it saw. Only the pulls of passes the part's timer makes SHALL count.

#### Scenario: Claimed again in name order

- **WHEN** `host-a` and `host-b` each withdrew launch 20, each having seen the other's claim
- **THEN** `host-a` claims 20 again at its timer's next pass, and `host-b` not before the second pass of its timer after its withdrawal

### Requirement: An act naming no host is given to the runner that holds its launch

A retry, land, confirm, hold, drop or priority naming no `Host` SHALL be for this host only where the runner's report, or its own branch, answers the launch its `Of` names, a claim answering it only once it is checked. Otherwise crew's implementation SHALL give nothing for it and write nothing of it.

#### Scenario: An act on another host's launch

- **WHEN** request 22 retries `Of: 20` naming no `Host`, and `home/runner/host-b` answers 20 while `host-a`'s report does not
- **THEN** `host-a`'s pull gives nothing for 22

#### Scenario: A land naming no host, of a launch this runner holds

- **WHEN** `host-a` holds the checked claim of launch 21, which names no `Host`, and request 24 says `Act: land` and `Of: 21`, naming no `Host`, while `home/runner/host-b` answers launch 20 and request 25 lands `Of: 20`, naming no `Host`
- **THEN** `host-a`'s pull gives `home/24`, landing `home/21`, and nothing for 25

#### Scenario: A confirm naming no host, of a launch this runner holds

- **WHEN** `host-a` holds the checked claim of launch 21, which names no `Host`, and request 26 confirms ends of `Of: 21` as `scratch/planner`, naming no `Host`, while `home/runner/host-b` answers launch 20 and request 27 confirms ends of `Of: 20`, naming no `Host`
- **THEN** `host-a`'s pull gives `home/26`, confirming ends of `home/21`, and nothing for 27

#### Scenario: A hold naming no host, of a launch this runner holds

- **WHEN** `host-a` holds the checked claim of launch 21, which names no `Host`, and request 26 holds `Of: 21` under `Words: the user sends it` with `Bound: 28800`, naming no `Host`, while `home/runner/host-b` answers launch 20 and request 27 holds `Of: 20` the same way, naming no `Host`
- **THEN** `host-a`'s pull gives `home/26`, holding `home/21` under `the user sends it` for 28800 seconds, and nothing for 27

### Requirement: A launch request is an offer of what it names

A `launch` SHALL be given as an offer whose launch holds its repository, its `Kind`, `Name`, `Base`, `Stream` where it names one, `Priority`, `Intent`, each `Recipient` and `Brief`, each `After` as the launch `<label>/<n>`, and `Hold: submission` as a held submission. Its kind SHALL be `Kind` as crew wrote it.

#### Scenario: A launch's every field

- **WHEN** request 12 is a launch for this host naming every field, with a `Brief` over three `+` lines and `After` 10 and 11
- **THEN** the pull gives an offer `home/12`, its brief the three lines joined by newlines, coming after `home/10` and `home/11`

#### Scenario: A kit's launch naming no stream

- **WHEN** request 20 is a launch naming no `Host` and no `Stream`, claimed by this host
- **THEN** the offer `home/20` names no stream, so the launch runs in the stream the host's Flume configuration maps its repository to

### Requirement: A retry, a land, a drop and a priority are acts on the launch they name

A `retry` SHALL be given as an act on the launch `<label>/<Of>` with its `Stage` and `Words`, asking for the submission where it holds a `Submission` field. A `land` SHALL be given as an act landing `<label>/<Of>`, and crew's implementation SHALL read no other field of it. A `drop` SHALL be an act dropping `<label>/<Of>`. A `priority` SHALL be an act setting `<label>/<Of>`'s priority to `Priority` (core.53; crew record 0056).

#### Scenario: A retry of the submission

- **WHEN** request 14 retries `Of: 12` with `Submission: yes`
- **THEN** the pull gives an act `home/14` on `home/12` asking for the submission

#### Scenario: A land

- **WHEN** request 17 says `Act: land` and `Of: 12`, naming this host
- **THEN** the pull gives an act `home/17` landing `home/12` under lease 1

### Requirement: A request crew's implementation cannot read is refused by its host's runner

A request naming this host with a number that is not whole, an `Act` crew's implementation does not know, or a `Hold` other than `submission` SHALL be given as one the runner refuses, with words naming the field. Such a request naming no `Host` SHALL be given nothing and named in the log, since no one runner's answer to it is the one. A record with no `Request` number SHALL be left out and named, since it can be given no id.

#### Scenario: An act crew does not write

- **WHEN** request 15 names this host and says `Act: pause`
- **THEN** the pull gives it as one the runner answers `refused`, with words naming `Act` and `pause`

### Requirement: The runner's branch is written by weir's write, and only it is pushed

At each report, and at a pull that claims or withdraws, for each partition, crew's implementation SHALL write `<label>/runner/<host>` by weir-branch's write: formed against the branch's tip, each `.rec` file checked by `recfix --check`, one commit, and the branch moved only from that tip by a leased push, never forced. It SHALL write nothing when the files' text equals the tip's. It SHALL push no ref but `<label>/runner/<host>`.

#### Scenario: Nothing changed

- **WHEN** the runner reports the same report twice
- **THEN** the second report makes no commit

#### Scenario: Only the runner's branch

- **WHEN** a report has been written
- **THEN** the state repository's refs are those it held before, with `home/runner/host-a` beside them, and every file written passes `recfix --check`

### Requirement: The runner's branch holds crew's three files in crew's formats

crew's implementation SHALL write `runner.rec`, one `Runner` with `Host`, `Version` and `Since`, the first write's time, kept after. It SHALL write `answers.rec`, one `Answer` per request the report answers or a claim stands for. It SHALL write `places.rec`, one `Place` per launched request, then one `Run` per role, by `Address`, each `Status` the place's own status as the report carries it. Each file SHALL open with crew's own descriptor, byte for byte as crew's `runner.py` holds it.

#### Scenario: The first report

- **WHEN** the runner first reports for `home` on host `host-a`
- **THEN** the state repository gains `home/runner/host-a`, holding `runner.rec` with `Host: host-a`, the runner's version and the time, and `home/main`'s tip is unchanged

#### Scenario: A place's status as Flume gave it

- **WHEN** the report carries a place's own status, `{"status":{"places":…}}` holding a fixture's `status.places` as Flume printed it
- **THEN** `places.rec`'s `Status` for its request is that text, byte for byte, with no host part, and crew's descriptors open each file byte for byte

### Requirement: A role is wanted while anything is pending for it

For each `Role` of `roles.rec` whose `Host` is this host, crew's implementation SHALL read what is pending for it as crew's `asks.py` does: each `Ask` of the role, and each place that waits on the role's `Address`, that no `Turn` of the role with `Ended` took. A superseded or open turn SHALL answer nothing.

#### Scenario: Nothing pending

- **WHEN** every ask of `planner` was taken by an ended turn, and no place waits on it
- **THEN** the pull gives no offer for `planner`

#### Scenario: A superseded turn answers nothing

- **WHEN** the only turn that took an ask of `planner` is superseded
- **THEN** the ask is pending, and the pull gives an offer of `planner`'s run

### Requirement: A place waits on a role as crew reads it

A place of any host's `places.rec` SHALL wait on a role where its launch request names the role's `Address` as `Recipient`, and its status waits on its caller with `why` `answer`, `lost` or `past_bound`, with `on_hold` naming no stage, or `stalled`. A `role/…` launch's place that has landed SHALL wait on the role too.

#### Scenario: Another host's place asks the planner

- **WHEN** `home/runner/host-b`'s `places.rec` holds a place whose launch names `home/planner` as `Recipient` and whose status waits with `why` `answer`
- **THEN** the pull gives an offer of `planner`'s run

#### Scenario: A role's work landed

- **WHEN** a `role/planner/x` launch's place reads landed, and no ended turn took it
- **THEN** the pull gives an offer of `planner`'s run

### Requirement: A role's run is offered while it is wanted and none stands

crew's implementation SHALL offer a run of a wanted role whose latest run has no place reading `live` or `making`, as the launch `<label>/<role>/<k+1>`, where `k` is the highest the report holds of the role. Its launch SHALL be the role's `Repository`, its kind the identity `<Kinds>/<Kind>`, its `Name`, `Stream`, `Priority` and `Intent`, and the agent setting `model=<Model>`, with no base, brief or recipient, and no kinds file.

#### Scenario: A burst of asks

- **WHEN** `asks.rec` holds three asks of `planner` that no ended turn took, and no run of `planner` stands
- **THEN** the pull gives one offer, `home/planner/1`, of kind `crew/crew-planner` named `home`, its stream the role's, priority 0, intent `home-planner` and the agent setting `model=<the role's Model>`

#### Scenario: A run standing

- **WHEN** asks of `planner` are pending and its latest run, `home/planner/1`, reads `live` in its carried status
- **THEN** the pull gives `home/planner/1` again, the run the report holds, and offers no new run of `planner`

#### Scenario: A run waiting for room keeps its id

- **WHEN** an offer of `home/planner/3` is left untaken for want of room
- **THEN** the next pull offers `home/planner/3` again; and once the runner records it refused, the pull after offers `home/planner/4`

### Requirement: A role's run is declared done once its turn has delivered

Where a role's latest run's carried status waits on its caller with `why` `delivered`, crew's implementation SHALL give one act, `<label>/<role>/<k>/done`, declaring that launch done. A refusal of it SHALL be written as the run's `Words`.

#### Scenario: A turn delivered

- **WHEN** `home/planner/2`'s carried status waits on its caller with `why` `delivered`
- **THEN** the pull gives a done of `home/planner/2`, with the id `home/planner/2/done`

### Requirement: A launch is let go once its work has left crew's plan

A launch SHALL leave the runner's files, and be named in the report's let-go, once Flume no longer lists its place and its work has left `plan.rec` at `<label>/main`'s tip. `unit/<u>` and `chore/<c>` SHALL leave with the plan's `Unit` record of that name, and `bolt/<bolt>` and `fix/<bolt>/<name>` with its `Bolt` record. `fix/main/…` and `role/…` work SHALL keep its last record. A role's earlier run SHALL go once a later run is recorded and the earlier place is over.

#### Scenario: A unit landed and gone from the plan

- **WHEN** unit `u`'s place is tidied, and `plan.rec` no longer holds `Unit: u`
- **THEN** its `Place` and `Answer` leave the runner's branch, and the report's let-go names its launch

#### Scenario: A unit still in the plan

- **WHEN** unit `u`'s place is tidied, and `plan.rec` still holds `Unit: u`
- **THEN** its `Place` stays, with its last status

#### Scenario: A bolt landed and gone from the plan

- **WHEN** bolt `b`'s base place, a launch of `bolt/b`, is tidied, and `plan.rec` no longer holds `Bolt: b`
- **THEN** its `Place` and `Answer` leave the runner's branch, and the report's let-go names its launch and its act

#### Scenario: A fix of main

- **WHEN** a `fix/main/crew/x` launch's place is tidied
- **THEN** its `Place` stays

### Requirement: A repository draining gives no launch no runner answered

A launch naming no `Host` that no runner answers SHALL not be for this host where its `Repo` names a repository the hello names only as drained, and crew's implementation SHALL give nothing for it and write nothing of it.

#### Scenario: A repository draining

- **WHEN** a launch naming no `Host` says `Repo: example/kit`, no runner answers it, and the hello names `example/kit` only as drained
- **THEN** the pull gives nothing for it, and the runner's branch holds no answer to it

### Requirement: A launch the runner answered is given while the runner keeps or drains its repository

A launch naming no `Host` that the runner's report or this host's branch answers, a claim apart, save a dropped launch the runner has not launched, SHALL be given at every pull while its `Repo` names a repository the hello names: one among its repositories, else one among those it drains, each read as an unanswered launch's `Repo` is read. Its repository SHALL be that address, and it SHALL be neither claimed nor named in the log.

#### Scenario: A launch answered in a repository draining

- **WHEN** `home/runner/host-a` answers launch 20 `launched`, launch 20 names no `Host` and says `Repo: kit`, and the hello names `example/other` among its repositories and `example/kit` as drained
- **THEN** the pull gives the offer `home/20`, its repository `example/kit`, writes nothing, and says nothing

### Requirement: No old name of a repository is matched to a new one

Where neither the hello's repositories nor those it drains name the `Repo` of a launch the runner answered, crew's implementation SHALL give nothing for the launch, write nothing of it and say nothing. It SHALL match no name a `Repo` once had to another.

#### Scenario: A launch answered before its repository was renamed

- **WHEN** the runner's report answers launch 20 `launched`, launch 20 names no `Host` and says `Repo: example/old-kit`, and the hello names `example/new-kit` alone
- **THEN** the pull gives nothing for launch 20, writes nothing, and says nothing

### Requirement: A launch naming this host takes its repository from those kept, then those drained

A launch naming this host SHALL take as its repository the address its `Repo` names among the hello's repositories, else among those it drains, else its `Repo` as written.

#### Scenario: A launch naming this host in a repository draining

- **WHEN** request 12 is a launch naming `Host: host-a` and saying `Repo: kit`, and the hello names `example/kit` as drained
- **THEN** the pull gives the offer `home/12`, its repository `example/kit`

### Requirement: A request whose work has left crew's plan is given only while the runner holds it

A request whose `Work` has left `plan.rec` at `<label>/main`'s tip SHALL be given only where the runner's report or this host's branch answers it, a claim apart, or as the drop's requirement below, or a done's, gives it. `unit/<u>` and `chore/<u>` work SHALL have left the plan once it holds no `Unit` record of that name, and `bolt/<bolt>` and `fix/<bolt>/<name>` once it holds no `Bolt` record of `<bolt>`. `fix/main/…`, `role/…` and any other work SHALL never have left it.

#### Scenario: Work gone that the runner does not hold

- **WHEN** request 12 launches `unit/u` naming this host, no runner answers it, and `plan.rec` holds no `Unit: u`
- **THEN** the pull gives nothing for 12

#### Scenario: A preview of a bolt gone that the runner does not hold

- **WHEN** request 30 asks for a preview of `bolt/y`, naming this host, no runner answers it, and `plan.rec` holds no `Bolt: y`
- **THEN** the pull gives nothing for 30

### Requirement: A drop is given to the runner that holds its launch whatever the plan holds

A drop naming this host or none SHALL be given, whatever `plan.rec` holds, where the runner's report or this host's branch answers the launch its `Of` names, a claim apart. It SHALL then be given by the rules of a request naming this host, or of an act naming no `Host`.

#### Scenario: A drop written as its work leaves the plan

- **WHEN** the runner's report answers launch 12 of `unit/u` `launched` at place `P`, and request 14, naming this host, drops 12 at a tip whose `plan.rec` holds no `Unit: u`
- **THEN** the pull gives the offer `home/12`, then the act `home/14` dropping it

#### Scenario: A kit's drop goes to the runner holding its launch

- **WHEN** launch 20 of `unit/u` names no `Host`, `home/runner/host-a` answers it `launched`, and request 21, naming no `Host`, drops 20 at a tip whose `plan.rec` holds no `Unit: u`
- **THEN** `host-a`'s pull gives the offer `home/20` and the act `home/21`, and `host-b`'s pull gives nothing for 20 or 21

### Requirement: A launch is dropped as crew reads it

A launch SHALL be dropped where a request of `requests.rec` at `<label>/main`'s tip says `Act: drop` and names the launch's number as its `Of`, whatever that request's `Host`, its `Work` or its place in the file, as crew's own `standing` reads it.

#### Scenario: A drop naming another host

- **WHEN** launch 12 names this host, the runner's report answers it `held` on its After, and request 14, naming `Host: host-b`, drops 12
- **THEN** the pull gives no offer of `home/12`, and nothing for 14

### Requirement: A launch a drop names is offered only where the runner launched it

crew's implementation SHALL give a dropped launch as an offer only where the runner's report answers it `launched`, or, where the report holds no answer to it, this host's branch does. Otherwise it SHALL give no offer for it and claim it not, whatever `Host` it names and whatever `plan.rec` holds. An act naming no `Host` on a dropped launch that only this host's claim answers SHALL be given nothing.

#### Scenario: A held launch dropped

- **WHEN** launch 12 names this host, the runner's report answers it `held` on its After, and request 14, naming this host, drops 12
- **THEN** the pull gives the act `home/14` and no offer of `home/12`

#### Scenario: A kit's launch dropped before it is claimed

- **WHEN** launch 20 names no `Host` and says `Repo: example/crew`, which the hello names, request 21, naming no `Host`, drops 20, no runner's branch answers 20, and the host has room
- **THEN** the pull claims nothing, writes no branch, and gives nothing for 20 or 21

#### Scenario: A dropped launch the runner launched

- **WHEN** the runner's report answers launch 12 `launched` at place `P`, its place listed, and request 14, naming this host, drops 12 at a tip whose `plan.rec` still holds the launch's unit
- **THEN** the pull gives the offer `home/12` and the act `home/14`

### Requirement: A dropped launch the runner holds unlaunched is let go

At each report, a launch the runner's report holds that a drop names, answered `held`, `refused` or `done`, SHALL leave the runner's files and be named in the report's let-go, whatever `plan.rec` holds. A dropped launch answered `launched` SHALL leave only once Flume no longer lists its place and its work has left the plan, as any launch does. An act on a dropped launch SHALL leave once its launch has left and its own work has left the plan.

#### Scenario: A held launch dropped is let go

- **WHEN** the runner's report answers launch 12 of `unit/u` `held`, request 14 drops 12, and `plan.rec` still holds `Unit: u`
- **THEN** the report's let-go names `home/12`, and `home/runner/host-a` holds no answer to 12

#### Scenario: A drop answered from the report, its work gone

- **WHEN** the runner's report answers launch 12 of `unit/u` `done` with words naming its drop, and act 14, which drops 12, `done`, and `plan.rec` holds no `Unit: u`
- **THEN** the report's let-go names `home/12` and `home/14`

#### Scenario: A dropped launch the runner launched stays until its place is over

- **WHEN** the runner's report answers launch 12 of `unit/u` `launched` at place `P`, and act 14, which drops 12, `done`, and `plan.rec` holds no `Unit: u`
- **THEN** while Flume lists `P`, the report's let-go names neither `home/12` nor `home/14`; and once Flume no longer lists `P`, it names both

### Requirement: The shared cache of a release before is removed

At open, crew's implementation SHALL remove the shared cache a release before kept for a state repository, `<data>/control/crew/<owner>/<name>.git`, where it is there, saying one line naming it. A cache is made again from the control plane (core.35).

#### Scenario: The shared cache of a release before

- **WHEN** crew's implementation opens with `<data>/control/crew/example/state.git` there
- **THEN** that cache is removed, one line names it, and each partition's pull fetches into its own cache

### Requirement: A preview request is a preview of what it names

A `preview` request naming this host SHALL be given as a preview with the id `<label>/<Request>` and the lease number 1, with no expiry: its repository its `Repo`, resolved as a launch naming this host resolves it, its `Branch` and its `Revision`. It SHALL be done where its `Done` reads `yes`, `true` or `1`, and not done where it reads `no`, `false` or `0`, or where it has none (core.55; crew record 0056).

#### Scenario: A preview

- **WHEN** request 30 says `Act: preview`, naming this host, `Repo: crew`, `Branch: main` and `Revision: R1`, and the hello names `example/crew`
- **THEN** the pull gives a preview `home/30` of `main` at `R1` in `example/crew`, not done, under lease 1

#### Scenario: A preview marked done

- **WHEN** request 31 says `Act: preview`, naming this host, with the same `Repo`, `Branch` and `Revision` as request 30, and `Done: yes`, and the runner's report holds request 30 answered `done`
- **THEN** the pull gives a preview `home/31` of `main` at `R1` in `example/crew`, done

### Requirement: A preview request crew's implementation cannot read is refused by its host's runner

A `preview` request naming this host that lacks its `Branch` or its `Revision`, or whose `Done` reads anything but `yes`, `true`, `1`, `no`, `false` or `0`, SHALL be given as one the runner refuses, with words naming the field.

#### Scenario: A preview with no revision

- **WHEN** request 32 says `Act: preview`, naming this host, with no `Revision`
- **THEN** the pull gives it as one the runner answers `refused`, with words naming `Revision`

### Requirement: A preview naming no host is given nothing

A `preview` request naming no `Host` SHALL be given nothing, written nothing of, and named in the log, since a preview is brought up only on the host its control plane names and two runners keeping its repository would each bring it up.

#### Scenario: A preview naming no host

- **WHEN** request 33 says `Act: preview`, naming no `Host`, of a repository the hello names
- **THEN** the pull gives nothing for it, the runner's branch holds no answer to it, and a line names request 33 as a preview that names no Host

### Requirement: A preview the runner answered is the runner's

A preview the runner's report holds, or this host's `previews.rec` answers, SHALL be the runner's, and SHALL be given while its work has left crew's plan, as any request the runner answered is.

#### Scenario: A preview whose work has left the plan

- **WHEN** the runner's report holds preview `home/30` of `unit/u`, answered `done`, and `plan.rec` holds no `Unit: u`
- **THEN** the pull gives the preview `home/30`

### Requirement: A preview's answer is written in previews.rec

crew's implementation SHALL write `previews.rec` on the runner's branch, under crew's descriptor of a `Preview`, one `Preview` per preview request the report answers. Each SHALL hold its `Request` and `Outcome`; sluice's answer as carried as its `Text`; its `Words`; sluice's listing of it as carried as its `Status`, with `Listed` `yes` or `no`; and its `At`, the status's time where a status is carried, else the answer's. The file SHALL pass `recfix --check`.

#### Scenario: A preview brought up

- **WHEN** the runner reports preview `home/30` answered `done`, its text and its status carried listed
- **THEN** `home/runner/host-a`'s `previews.rec` opens with crew's descriptor of a `Preview`, byte for byte, and holds one `Preview` with `Request: 30`, `Outcome: done`, `Text` and `Status` as carried, byte for byte, `Listed: yes` and the status's time as its `At`, and the file passes `recfix --check`

### Requirement: previews.rec is written only where a preview is or was

crew's implementation SHALL write `previews.rec` where the partition's report holds a preview, and as the descriptor alone where the tip holds one and the report none. Otherwise the runner's branch SHALL hold no `previews.rec`.

#### Scenario: A branch with no preview

- **WHEN** the runner first reports for `home`, its report holding a launch and no preview
- **THEN** `home/runner/host-a` holds no `previews.rec`

### Requirement: A preview is read back from previews.rec

`previews.rec` SHALL be read with the runner's other files at each pull, and checked as they are: no record before its `%rec`, and no request twice. Where the runner hands the pull no report of its own, the report the pull gives back SHALL hold each `Preview` of this host's branch as the preview its request names, under lease 1. Its repository SHALL be resolved as at a pull, its outcome, text and words as written, and its status the `Status`, at its `At`, listed as `Listed` says.

#### Scenario: A preview read back

- **WHEN** preview `home/30` has been reported `done`, its status listed, and a pull is handed no report
- **THEN** the pull's report holds `home/30` answered `done`, its text, its status listed and its repository as reported

### Requirement: A preview is let go once its work has left crew's plan and it holds no preview up

At each report, a bring-up the report holds SHALL leave the runner's files, and be named in the report's let-go, once its work has left `plan.rec` at `<label>/main`'s tip and it holds no preview up: a bring-up refused, or one brought up or held whose status sluice's listing no longer holds. A bring-up whose status sluice still lists SHALL stay, whatever the plan holds, until a done puts it away. A done SHALL go as the requirement of a done answered gives it.

#### Scenario: A preview put away, its work gone

- **WHEN** the runner's report holds preview `home/30` of `unit/u` answered `done`, its status not listed, and its done `home/31` answered `done`, and `plan.rec` holds no `Unit: u`
- **THEN** the report's let-go names `home/30` and `home/31`, and `home/runner/host-a`'s `previews.rec` holds neither

#### Scenario: A preview sluice no longer lists, its work gone

- **WHEN** the runner's report holds preview `home/30` of `unit/u` answered `done`, its status not listed, and `plan.rec` holds no `Unit: u`
- **THEN** the report's let-go names `home/30`, and `home/runner/host-a`'s `previews.rec` does not hold it

#### Scenario: A preview still up, its work gone

- **WHEN** the runner's report holds preview `home/30` of `unit/u` answered `done`, its status listed, and `plan.rec` holds no `Unit: u`
- **THEN** the report's let-go does not name `home/30`, and `previews.rec` still holds it

#### Scenario: A refused preview, its bolt landed

- **WHEN** the runner's report holds preview `home/30` of `bolt/y` answered `refused`, and `plan.rec` holds no `Bolt: y`
- **THEN** the report's let-go names `home/30`

#### Scenario: A refused preview, its bolt still in the plan

- **WHEN** the runner's report holds preview `home/30` of `bolt/y` answered `refused`, and `plan.rec` holds `Bolt: y`
- **THEN** the report's let-go does not name `home/30`

### Requirement: A preview request the runner does not hold is given only while it is crew's newest of its host, repository and revision

A `preview` request naming this host that crew's implementation reads, and that neither the runner's report nor this host's `previews.rec` answers, SHALL be given only while it is the newest such request naming this host, its `Repo` and its `Revision`, as crew keys its asks. One not marked done, a bring-up, SHALL then be given only while its work is in crew's plan (core.55; crew record 0056; record 0031 as amended on 2026-11-09).

#### Scenario: A preview and its done the runner does not hold

- **WHEN** request 30 asks for a preview of `main` at `R1` of `unit/u`, naming this host, request 31 is its done, `plan.rec` holds `Unit: u`, and neither the runner's report nor this host's branch answers either
- **THEN** the pull gives nothing for 30 or 31

#### Scenario: A done written before a later bring-up

- **WHEN** the runner's report holds request 30, a preview of `main` at `R1` of `unit/u`, answered `done`, request 31 is its done, which no runner answers, request 32 asks for the preview of `main` at `R1` again, and `plan.rec` holds `Unit: u`
- **THEN** the pull gives `home/30` and `home/32`, and nothing for 31

### Requirement: A done is given while the runner holds a bring-up of it, whatever the plan holds

A done that the runner does not hold, and that is crew's newest of its host, repository and revision, SHALL be given whatever `plan.rec` holds, but only while the runner's report or this host's `previews.rec` answers a bring-up naming this host, its `Repo` and its `Revision` (record 0031 as amended on 2026-11-09).

#### Scenario: A done of a landed bolt's preview

- **WHEN** the runner's report holds request 30, a preview of `main` at `R1` of `bolt/y`, answered `done` with its status listed, request 31 is its done, and `plan.rec` holds no `Bolt: y`
- **THEN** the pull gives `home/30`, and `home/31` done

### Requirement: A done answered is let go with the previews it put away

At each report, a done the runner's report holds SHALL leave the runner's files, and be named in the report's let-go, whatever `plan.rec` holds. With it SHALL go each bring-up the report holds whose request names this host and the done's `Repo` and `Revision`, and was written before the done (record 0031 as amended on 2026-11-09).

#### Scenario: A preview put away, its work still in the plan

- **WHEN** the runner's report holds preview `home/30` of `unit/u` answered `done`, and its done `home/31` answered `done`, and `plan.rec` holds `Unit: u`
- **THEN** the report's let-go names `home/30` and `home/31`, and `home/runner/host-a`'s `previews.rec` holds neither

#### Scenario: A bring-up written after the done stays

- **WHEN** the runner's report holds preview `home/30` of `unit/u` answered `done`, its done `home/31` answered `done`, and `home/32`, a later bring-up of the same `Repo` and `Revision`, answered `done`, and `plan.rec` holds `Unit: u`
- **THEN** the report's let-go names `home/30` and `home/31` and not `home/32`, and `previews.rec` still holds request 32

### Requirement: A confirm request is an act confirming the deliveries it names, as the recipient it names

A `confirm` SHALL be given as an act on the launch `<label>/<Of>` confirming each `Delivery` it holds, in the order written, as its one `Recipient`, each as crew wrote it, and crew's implementation SHALL read no other field of it (core.56; crew's change `crews-role-runs-confirm-what-they-collect`).

#### Scenario: A confirm

- **WHEN** request 17 says `Act: confirm`, `Of: 12`, `Recipient: scratch/planner` and two `Delivery` lines, naming this host
- **THEN** the pull gives an act `home/17` on `home/12` under lease 1, confirming the two keys, in the order written, as `scratch/planner`

### Requirement: A confirm naming no recipient, two, or no delivery cannot be read

A confirm that names no `Recipient`, names two, or names no `Delivery` SHALL be one crew's implementation cannot read. Where it names this host, it SHALL be given as one the runner refuses, with words naming the field. Where it names no `Host`, it SHALL be given nothing and named in the log.

#### Scenario: A confirm naming no recipient, two, or no delivery

- **WHEN** request 18 confirms `Of: 12` with a `Delivery` and no `Recipient`, request 19 confirms it as `scratch/planner` with no `Delivery`, and request 20 names two `Recipient` lines, each naming this host
- **THEN** the pull gives each as one the runner refuses, 18's and 20's words naming `Recipient` and 19's naming `Delivery`

### Requirement: A report's answer names taken each status places.rec holds

Once the runner's branch is written, or holds crew's files already, the answer to the report SHALL name taken each launch whose status `places.rec` holds, and no other (record 0030 as amended on 2026-11-09).

#### Scenario: A status places.rec holds is taken

- **WHEN** the report carries a place's status as a fixture's text, beside a request answered `held` with no status
- **THEN** `places.rec`'s `Status` for its request is that text, and the report's answer names that launch's status taken and not the held request's

### Requirement: repositories.rec names exactly the repositories the partition's drive keeps

`repositories.rec` SHALL open with crew's descriptor of a `Repository`, byte for byte as crew's `runner.py` holds it. It SHALL hold one `Repository` per repository the hello names under the drive whose name is the partition's label, in the hello's order: its address as `Repository`, and the clone's container named with it as `Folder`. It SHALL name no repository of another drive, and none the runner drains (record 0028; record 0032; core.5, core.26).

#### Scenario: A drive's repositories and their folders

- **WHEN** the hello names the drive `home` with `example/crew` at `/data/repositories/example/crew` and `example/kit` at `/data/repositories/example/kit`, and the drive `work` with `example/app` at `/data/repositories/example/app`, and the runner reports for `home` on host `host-a`
- **THEN** `home/runner/host-a`'s `repositories.rec` opens with crew's descriptor of a `Repository`, byte for byte, holds `example/crew` then `example/kit`, each with its folder as its `Folder`, names no `example/app`, and passes `recfix --check`

#### Scenario: A launch in a repository another drive keeps

- **WHEN** the hello names the drive `home` with `example/crew` and the drive `work` with `example/app`, launch 20 of `home` names no `Host` and says `Repo: example/app`, no runner's branch answers it, and the host has room
- **THEN** `home`'s pull claims 20, the next pull of its timer gives the offer `home/20`, its repository `example/app`, and `home/runner/host-a`'s `repositories.rec` names `example/crew` alone

### Requirement: repositories.rec is written at every write of the runner's branch

crew's implementation SHALL write `repositories.rec` at every write of `<label>/runner/<host>`: at a report, from the drives of the partition's latest pull, and at a pull that claims or withdraws, from the drives of the hello it was handed. A write's commit SHALL name each address whose record it adds, changes or removes.

#### Scenario: A repository the drive comes to keep

- **WHEN** `home/runner/host-a`'s `repositories.rec` names `example/crew` alone, and the next pull's hello names the drive `home` with `example/crew` and `example/kit`
- **THEN** the next report's commit names `repositories example/kit`, and the file holds both

#### Scenario: A repository the drive no longer names

- **WHEN** `home/runner/host-a`'s `repositories.rec` names `example/crew` and `example/kit`, and the next pull's hello names the drive `home` with `example/crew` alone and `example/kit` as drained
- **THEN** the next report's commit names `repositories example/kit`, and the file holds `example/crew` alone

#### Scenario: A claim names the drive's repositories

- **WHEN** `host-a` has no branch of `home`, and its pull claims launch 20, the hello naming the drive `home` with `example/crew`
- **THEN** the claim's write makes `home/runner/host-a` holding request 20's claim and a `repositories.rec` naming `example/crew` with its folder

### Requirement: A partition whose label names no drive names no repository

Where the hello names no drive by the partition's label, crew's implementation SHALL write `repositories.rec` as crew's descriptor alone, and SHALL say one line naming the label and each drive the hello names, once while it stands. It SHALL give and claim launches as it does for any partition.

#### Scenario: A label no drive has

- **WHEN** crew's table serves the partition `home` on host `host-a`, and the hello names the drives `family` and `work` alone
- **THEN** `home/runner/host-a`'s `repositories.rec` is crew's descriptor alone, and one line says this host's configuration names no drive `home`, naming `family` and `work`

### Requirement: No try of weir-branch's call to a state repository outlasts its limit

crew's implementation SHALL fetch crew's state, and write its own branch, by a weir-branch that runs each try of its fetch and push to `weir-bounded`'s limit, thirty seconds, stopped with everything it started. A stopped fetch SHALL leave its partition unread, and a stopped write its report unsent, each with weir-branch's words (weir record 0008; record 0042 as amended on 2026-11-11; core.58).

#### Scenario: A state repository that never answers the read

- **WHEN** crew's implementation fetches the state of `home` from a state repository that takes the connection and never answers
- **THEN** the fetch ends within thirty seconds, its grace and a margin, and fails with words ending `git fetch with <url> was still going after 30s, the most a try may take, and was stopped`, naming the state repository's URL

#### Scenario: A state repository that never answers a write

- **WHEN** crew's implementation writes `home/runner/host-a` to a state repository that takes the connection and never answers
- **THEN** the write ends within thirty seconds, its grace and a margin, and fails with words ending `git push with <url> was still going after 30s, the most a try may take, and was stopped`, naming the state repository's URL

### Requirement: A hold request is an act holding the move its launch's place waits on

A `hold` SHALL be given as an act on the launch `<label>/<Of>` holding the move its place waits on under its `Words`, as crew wrote them, for its `Bound` in whole seconds, and crew's implementation SHALL read no other field of it (core.59; crew's record 0067 as amended on 2026-11-14).

#### Scenario: A hold

- **WHEN** request 17 says `Act: hold`, `Of: 12`, `Words: the user sends it on the landings card, row 3` and `Bound: 28800`, naming this host
- **THEN** the pull gives an act `home/17` on `home/12` under lease 1, holding the move under those words for 28800 seconds

### Requirement: A hold naming no words, no bound, or a bound of no whole seconds cannot be read

A hold that names no `Words`, names no `Bound`, or names a `Bound` that is no whole number of seconds SHALL be one crew's implementation cannot read. Where it names this host, it SHALL be given as one the runner refuses, with words naming the field. Where it names no `Host`, it SHALL be given nothing and named in the log.

#### Scenario: A hold naming no words, no bound, or a bound of no whole seconds

- **WHEN** request 18 holds `Of: 12` with `Bound: 60` and no `Words`, request 19 holds it with `Words` and no `Bound`, and request 20 holds it with `Words` and `Bound: 8h`, each naming this host
- **THEN** the pull gives each as one the runner refuses, 18's words naming `Words`, 19's naming `Bound`, and 20's naming `Bound` and `8h`

### Requirement: crew's implementation takes the runner's halt

crew's implementation SHALL take the runner's halt, `weir-bounded`'s, at its opening, and give it to each part, each part to each partition's store, and each store to its fetch and to every branch it gives weir-branch, so its fetches and its writes carry it (weir record 0008 as amended 2026-11-12; record 0042 as amended on 2026-11-12; core.58).

#### Scenario: A store's branches carry its halt

- **WHEN** a store is made, and its branch `home/main` is asked for
- **THEN** the store's halt is never set, and the branch carries the store's halt

#### Scenario: A pull after the runner's stop

- **WHEN** a part is made by `parts` with the runner's halt already set, over a state repository whose `home/main` holds a launch for this host, and it is pulled
- **THEN** the pull is unread, and `home/runner/host-a` is not written

### Requirement: A read or write ended at the stop leaves its partition unread or its report unsent

A fetch or a write of weir-branch's ended at the runner's stop, or begun after it, SHALL fail with weir-branch's words, ending `<call> with <url> was stopped as its caller asked`, its call `git fetch` or `git push`. A halted fetch SHALL leave its partition unread with those words, and a halted write its report unsent, as any that fails, neither tried again within its pull or report (weir record 0008 as amended 2026-11-12).

#### Scenario: A read's words at the runner's stop

- **WHEN** a fetch of the state of `home` is halted in flight
- **THEN** it fails with words ending `git fetch with <url> was stopped as its caller asked`, naming the state repository's URL and no limit

#### Scenario: A write's words at the runner's stop

- **WHEN** a write of `home/runner/host-a` is halted while it pushes the branch
- **THEN** it fails with words ending `git push with <url> was stopped as its caller asked`

#### Scenario: A pull's words after the runner's stop

- **WHEN** a part made with the runner's halt already set is pulled
- **THEN** its pull is unread with words holding `was stopped as its caller asked`

### Requirement: A priority the runner does not hold is given only while it is its launch's newest

A `priority` request that crew's implementation reads, its `Of` and its `Priority` each a whole number, and that neither the runner's report nor this host's branch answers, SHALL be given only while no later request that reads as a priority names the same `Of`, whatever `Host` either names. A later priority makes each earlier one moot, since each sets its launch's priority whole. A priority the runner holds SHALL be given as before (record 0002 as amended on 2026-11-16).

#### Scenario: Moot priorities the runner does not hold

- **WHEN** the runner's report holds launches 12 and 13 launched, naming this host, and requests 14, 15 and 17 set `Of: 12`'s priority to 3, 5 and 7 while request 16 sets `Of: 13`'s to 2, each naming this host, and the runner holds none of them
- **THEN** the pull gives `home/12`, `home/13`, `home/16` setting 2 and `home/17` setting 7, and nothing for 14 or 15

#### Scenario: A priority the runner holds

- **WHEN** the runner's report holds launch 12 launched, requests 14, 15 and 16 each set `Of: 12`'s priority, naming this host, and the report answers 14 `done`
- **THEN** the pull gives `home/12`, `home/14` and `home/16`, and nothing for 15

#### Scenario: Moot priorities naming no host

- **WHEN** the runner's report holds launch 20, which names no `Host`, launched, and requests 21 and 22 set `Of: 20`'s priority to 3 and 5, naming no `Host`
- **THEN** the pull gives `home/20` and `home/22` setting 5, and nothing for 21

### Requirement: A priority that cannot be read makes no earlier one moot

A request whose `Act` is `priority` but whose `Of` or `Priority` is no whole number SHALL make no earlier priority moot, and SHALL itself be given or left out as a request crew's implementation cannot read (record 0002 as amended on 2026-11-16).

#### Scenario: A later priority that cannot be read

- **WHEN** the runner's report holds launch 12 launched, request 14 sets `Of: 12`'s priority to 3, and request 15 names `Of: 12` with `Priority: high`, each naming this host
- **THEN** the pull gives `home/12`, `home/14` setting 3, and `home/15` as one the runner refuses, its words naming `high`

### Requirement: Each unleased place of the drive's repositories is written in unleased.rec

crew's implementation SHALL write `unleased.rec` on the runner's branch, under the descriptor of an `Unleased` this repository proposes for crew, one `Unleased` per unleased place of the share in a repository the partition's drive keeps, each holding its `Place`, `Repository`, `At` and `Status` as carried. crew's implementation SHALL act on none. The file SHALL pass `recfix --check` (record 0054; core.10, core.26).

#### Scenario: A place started by hand

- **WHEN** the runner reports for `home`, whose drive keeps `agentplot/flume`, a share holding the unleased place `/p/places/note--by-hand` in `agentplot/flume` and one in `agentplot/sluice`, which `home` does not keep
- **THEN** `home/runner/host-a`'s `unleased.rec` opens with the descriptor of an `Unleased`, byte for byte, holds one `Unleased`, with `Place: /p/places/note--by-hand`, `Repository: agentplot/flume`, the status's time as its `At` and its `Status` as carried, byte for byte, and passes `recfix --check`

### Requirement: unleased.rec is written only where an unleased place is or was

crew's implementation SHALL write `unleased.rec` where the partition's share holds an unleased place of its drive's repositories, and as the descriptor alone where the tip holds one and the share none. Otherwise the runner's branch SHALL hold no `unleased.rec` (record 0054).

#### Scenario: A branch with no unleased place

- **WHEN** the runner first reports for `home`, its share holding a launch and no unleased place
- **THEN** `home/runner/host-a` holds no `unleased.rec`

### Requirement: crew's command runs after a report whose places changed

After crew's implementation writes `<label>/runner/<host>` at a report, and the commit adds, changes or removes a `Place` of `places.rec`, it SHALL run `crew _reported <label>`, crew's own command for the drive, with its standard input closed (the-crew-control-plane-runs-crews-command-after-a-report). A report that changes no `Place` SHALL run nothing but a run owed after a start or a failure. A report whose branch cannot be written SHALL run nothing.

#### Scenario: A place's status is reported

- **WHEN** host-a's crew, pulled, reports launch 12 launched at a place with its status, and its commit names `places 12`
- **THEN** `crew _reported home` runs once, with its standard input closed

#### Scenario: A report that changes no place

- **WHEN** crew's command has run and succeeded after a report, and the next report changes only an answer, so its commit names no place
- **THEN** crew's command does not run again

#### Scenario: A report whose branch cannot be written

- **WHEN** host-a's crew, pulled, reports a place's status, and its state repository is gone before the write
- **THEN** the report is unsent and crew's command does not run

### Requirement: The first report of a start runs crew's command

The first report of a crew that writes `<label>/runner/<host>`, or finds it holding the files it would write, SHALL run crew's command, whether or not a place changed: the runner keeps nothing between starts, and a start may follow a commit whose run never ran.

#### Scenario: The first report of a start changes no place

- **WHEN** `home/runner/host-a` holds launch 12's place as a report gives it, and a new crew of host-a, pulled, reports the same
- **THEN** `crew _reported home` runs once

### Requirement: A failed run of crew's command is run again after the next report

A run SHALL fail where crew's command exits other than 0, ends on a signal, cannot start, is stopped at its limit, or is stopped at the runner's stop. After a failed run, the next report whose write succeeds SHALL run crew's command again, whether or not it changed a place, until a run succeeds.

#### Scenario: A report after a failed run changes no place

- **WHEN** crew's command exits 1 after a report, and the next report changes no place
- **THEN** crew's command runs at both reports

### Requirement: A failed run of crew's command is said once for each cause

crew's implementation SHALL say one line for each cause of a failed run, `crew: crew _reported <label> <words>; it runs again after the next report`, its words `exited <code>: <crew's last line on standard error, else on standard output>`, `could not run: <why>`, `was still going after <limit> and was stopped`, or `was stopped as the runner stopped`. It SHALL say no cause again until a run succeeds. A run that succeeds after a failure SHALL say `crew: crew _reported <label> ran, after failing`.

#### Scenario: crew refuses twice in the same words

- **WHEN** crew's command exits 1 saying `crew _reported did not finish: kit's landings card is not raised` after a report, and again after the next report, which changes no place
- **THEN** it runs at both reports, and one line says `crew: crew _reported home exited 1: crew _reported did not finish: kit's landings card is not raised; it runs again after the next report`

#### Scenario: crew refuses in other words

- **WHEN** crew's command fails after a report with one cause, and after the next report with another
- **THEN** a line says each cause, two lines in all

#### Scenario: crew runs after failing

- **WHEN** crew's command fails after a report, and succeeds after the next, and a third report changes no place
- **THEN** one line says `crew: crew _reported home ran, after failing`, and the command does not run at the third report

#### Scenario: crew is not found

- **WHEN** crew's program is not there, and two reports follow
- **THEN** one line says `crew _reported home could not run: `, naming why

### Requirement: crew's command runs beside the partition's pass

crew's implementation SHALL run crew's command on a thread of the partition's own, so no report, pull, launch or act of the partition waits on it, nor any of another partition. A partition SHALL have one run going at most. A report that asks for a run while one goes SHALL be answered at once, and one more run SHALL follow the run in hand, however many reports asked. A dropped crew SHALL still make a run a report asked for, unless the runner's halt is set, begin none after, and wait for each run.

#### Scenario: A report while a run goes

- **WHEN** crew's command runs after home's report and holds until the test lets it go, and home reports a place's new status meanwhile
- **THEN** that report is written and answered while the run goes, and once the run is let go, crew's command runs one more time

#### Scenario: Another partition's run goes meanwhile

- **WHEN** host-a's crew serves `home` and `work`, crew's command for `home` holds until the test lets it go, and `work` reports a place's status
- **THEN** `crew _reported work` runs while `crew _reported home` still holds

#### Scenario: A run asked for when the crew is dropped

- **WHEN** crew's command runs after home's report and holds until the test lets it go, home reports a place's new status meanwhile, and home's crew is dropped before the run is let go
- **THEN** once the run is let go, crew's command runs one more time, and the drop ends once that run has

### Requirement: crew's command is bounded as the runner's calls are

crew's command SHALL run through the runner's child call, in a process group of its own with its record, to its limit, five minutes, or the runner's halt, whichever comes first. At the first of them, its group SHALL be asked to end, given two seconds, then killed, with everything it started. A run begun once the halt is set SHALL run nothing.

#### Scenario: The limit is five minutes

- **WHEN** crew's implementation is opened for the runner
- **THEN** its program is `crew` on the runner's `PATH`, and its limit is five minutes

#### Scenario: A run that never ends

- **WHEN** crew's command, run under a limit of 300 ms that a test gives, starts a process that never ends
- **THEN** the run is stopped, one line says `crew _reported home was still going after 300ms and was stopped`, and no process it started is left

#### Scenario: The runner stops while a run goes

- **WHEN** crew's command holds after home's report, and the runner's halt is set
- **THEN** the run ends, one line says `crew _reported home was stopped as the runner stopped`, and no process it started is left

#### Scenario: The runner runs crew's command after its report

- **WHEN** `boomdrive run --once` carries crew's partition `home` over a scratch state repository holding a launch for this host, with a stand-in `crew` first on its `PATH`
- **THEN** the stand-in is asked `_reported home` once the report is written

#### Scenario: crew's command runs in a group of its own with its record

- **WHEN** crew's command runs after home's report and holds until the test lets it go
- **THEN** it runs as the leader of a process group of its own, its record in `children/` of the runner's data directory names the word `crew`, and once it has ended the record is gone

### Requirement: drive.rec names the drive the partition's launches go to

At every write of `<label>/runner/<host>`, crew's implementation SHALL write `drive.rec` under the descriptor of a `Drive` that this repository proposes for crew: one `Drive` with the drive named by the partition's label as `Drive`, and the drive its launches go to, as the latest hello names it, as `Target`. The file SHALL pass `recfix --check`. A write's commit SHALL name `drive <label>` where it adds, changes or removes the record.

#### Scenario: A drive's target

- **WHEN** the hello names the drive `home` with `example/crew`, going to `drv-a`, and the drive `work` with `example/app`, going to `local`, and the runner reports for `home` on host `host-a`
- **THEN** `home/runner/host-a`'s `drive.rec` opens with the descriptor of a `Drive`, byte for byte, holds one `Drive`, with `Drive: home` and `Target: drv-a`, names no `work`, and passes `recfix --check`

#### Scenario: A target that changes

- **WHEN** `home/runner/host-a`'s `drive.rec` names `home` going to `local`, and the next pull's hello names `home` going to `drv-a`
- **THEN** the next report's commit names `drive home`, and the file holds `Drive: home` with `Target: drv-a`

#### Scenario: A claim names the drive's target

- **WHEN** `host-a` has no branch of `home`, and its pull claims launch 20, the hello naming the drive `home` with `example/crew`, going to `local`
- **THEN** the claim's write makes `home/runner/host-a` holding request 20's claim and a `drive.rec` naming `home` going to `local`

### Requirement: A partition whose label names no drive names no target

Where the hello names no drive by the partition's label, crew's implementation SHALL write `drive.rec` as the descriptor of a `Drive` alone, and SHALL say no line of it beyond the line that names the label and each drive the hello names.

#### Scenario: A label no drive has, and no target

- **WHEN** crew's table serves the partition `home` on host `host-a`, and the hello names the drives `family` and `work` alone
- **THEN** `home/runner/host-a`'s `drive.rec` is the descriptor of a `Drive` alone, and the one line that says this host's configuration names no drive `home` is the only line naming `home`'s drive

### Requirement: A crew part's wake by a change of Flume's status keeps a floor of 15 seconds

Each crew part SHALL name 15 seconds as the floor of a pass that a change of Flume's status wakes, `STATUS_WAKE_FLOOR`, since a pass whose report changed pushes to its partition's state repository. A burst of changes SHALL make one pass of the part in each 15 seconds at most (sluice-host-alone-fetches-and-only-when-an-act-asks).

#### Scenario: Crew's floor

- **WHEN** crew's part is open
- **THEN** its floor is 15 seconds, and equals `STATUS_WAKE_FLOOR`

### Requirement: A crew part fetches crew's state once, at each pass its timer makes

At each pass that a change of Flume's status did not make due, a crew part SHALL bring `<label>/main` and every `<label>/runner/*` into its copy by one fetch, before it reads either, and SHALL list the other runners' branches from that copy. It SHALL ask the state repository for its state at no other time, but in the fetch that a refused push of its own branch makes (`sluice-host-alone-fetches-and-only-when-an-act-asks`).

#### Scenario: One fetch brings every branch

- **WHEN** the state repository holds `home/main`, `home/runner/host-a`, `home/runner/host-b` and `home/runner/host-c`, and `host-a`'s part makes a pass its timer made due
- **THEN** the pass runs one `git fetch` and no `git ls-remote`, and reads each of the four branches at the tip the state repository holds

#### Scenario: A runner's branch deleted

- **WHEN** `home/runner/host-b` answers launch 20, and is deleted from the state repository before the timer's next pass
- **THEN** that pass reads no answer of `host-b`'s

#### Scenario: A minute of wakes makes one fetch

- **WHEN** the runner carries crew's part `home` over a scratch state repository, `poll_interval` is one minute, and 100 changes of Flume's status are heard in the minute from its first pass, one each 600 milliseconds of a paused clock
- **THEN** the part makes four passes at most in that minute, and runs one `git fetch` and no `git ls-remote`

### Requirement: A crew part's pass that a change wakes reads its copy

A crew part's pass that a change of Flume's status made due SHALL read crew's state as the part's copy holds it, with no call to the state repository and no process started to read it. It SHALL give the requests that the timer's last pass read, and this host's answers as the runner's report and its last write hold them. After a write that failed, it SHALL take this host's branch as the tip that write was last formed on holds it.

#### Scenario: A woken pass that changes nothing

- **WHEN** a pass the timer made has reported, and a pass that a change made due pulls and reports the same report
- **THEN** the woken pass starts no `git` and no `recfix`, and gives the wants the pass before gave

#### Scenario: A request written since the last fetch

- **WHEN** crew writes launch 13 for this host after the timer's pass, and a change makes the next pass due
- **THEN** that pass gives nothing for 13, and the timer's next pass gives it

#### Scenario: A woken pass after a failed push

- **WHEN** a woken pass's push of its changed report fails, since the state repository can't be reached, and a change makes the next pass due
- **THEN** that pass's pull starts no `git` and no `recfix`, and gives the wants the pass before gave, and its report is pushed again

### Requirement: A crew part's pass that a change wakes pushes only its changed report

A crew part's pass that a change of Flume's status made due SHALL write the runner's branch only where its report changes the branch's files, in one push, and SHALL claim and withdraw nothing. The write SHALL be formed on the tip the copy holds, and SHALL fetch only after the state repository refuses the push (`weir-branch-reads-its-copy-and-a-write-fetches-only-after-a-refused-push`).

#### Scenario: A woken pass whose report changed

- **WHEN** a place's status changes, and a pass that the change made due reports it
- **THEN** the pass runs one `git push` and no `git fetch`, starts ten processes at most, and `home/runner/host-a` holds the new status

#### Scenario: Room comes back between two of the timer's passes

- **WHEN** launch 20 names no `Host`, no runner answers it, the timer's pass found no room on the host, and a pass that a change made due finds room
- **THEN** the woken pass writes nothing of 20 and gives nothing for it, and the timer's next pass claims it

#### Scenario: The runner's branch moved on the state repository

- **WHEN** `home/runner/host-a` was moved on the state repository since the part's last fetch, and a woken pass reports a changed status
- **THEN** its first push is refused, one fetch brings that branch, and the report lands on the new tip

### Requirement: A crew part whose last fetch failed is unread until its timer's next pass

Where the fetch of the timer's pass, or its reading of `<label>/main`, failed, each pass that a change of Flume's status makes due before the timer's next SHALL be unread with the same words, and SHALL start no process to read crew's state. So a state repository that cannot be reached is asked for its state once in each `poll_interval`.

#### Scenario: Changes heard while the state repository cannot be reached

- **WHEN** the fetch of the timer's pass fails, two passes that changes made due follow, and the timer's next pass fetches
- **THEN** both woken passes are unread with the failed pass's words and start no `git`, and the timer's next pass gives this host's requests

### Requirement: A crew part whose own branch can't be read holds it unread until its timer's next pass

Where the timer's pass could not read this host's own branch from the copy, each pass that a change of Flume's status makes due before the timer's next SHALL hold it unread for the same reason, saying nothing more of it, and its pull SHALL start no process to read the branch. Only a write of the branch SHALL read it again, since the write is formed on it.

#### Scenario: This host's branch unreadable in the copy

- **WHEN** the timer's pass can't read `home/runner/host-a` from the copy, and a change makes the next pass due
- **THEN** that pass's pull starts no `git`, and the reason, which the timer's pass said, is not said again

### Requirement: A claim is checked by the timer's next pass

The timer's next pass after a claim SHALL check it against every other runner's branch as that pass's fetch brought it: it SHALL give each claimed launch that no other branch answers, and withdraw each that another answers, writing its branch without that claim. Until then the claim's launch SHALL be given nothing, so no runner launches on a copy older than its own claim.

#### Scenario: A change heard before the claim is checked

- **WHEN** `host-a`'s part claimed launch 20 at its timer's pass, and a change makes a pass due before the timer's next
- **THEN** that pass gives nothing for 20, and the claim stands on `home/runner/host-a`

#### Scenario: Both claimed before either checked

- **WHEN** `host-a`'s and `host-b`'s parts each claimed launch 20 before either's timer made its next pass
- **THEN** each one's next pass of its timer that sees the other's claim withdraws its own, and at no time do both give launch 20

### Requirement: A fetch or a push of crew's state in flight ends at the runner's stop

Each try of weir-branch's fetch and push that a crew part makes SHALL end at the first of its limit and the runner's halt. A try in flight when the halt is set SHALL have its group asked to end, given two seconds, then killed; a try begun once it is set SHALL run no git (weir record 0008 as amended 2026-11-12; core.58).

#### Scenario: A read in flight when the runner stops

- **WHEN** crew's implementation fetches the state of `home` from a state repository that takes the connection and never answers, and its store's halt is set 300 ms in
- **THEN** the fetch fails within five seconds

#### Scenario: A write in flight when the runner stops

- **WHEN** crew's implementation writes `home/runner/host-a` to a state repository that takes the connection and never answers, and its store's halt is set 300 ms in
- **THEN** the write fails within five seconds
