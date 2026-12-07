# work-into-flume Specification

## Purpose
How the runner takes the launches its control plane offers and turns each into one `flume launch` in its clone of the launch's repository. It takes them only under their leases, and only while the Flume stream each runs in has room. It turns each act on a launch into Flume's own command on the launch's place, and carries out each act once. It carries back each answer, the host's capacity, and Flume's status of every place it launched, as Flume gave them, under each launch's lease number. It decides nothing the control plane or Flume decides, and reaches Flume only through Flume's command line (core.1, core.9 to core.11; boomdrive-cloud records 0003, 0009; ledger item c-flume.a).

## Requirements

### Requirement: Every pull carries the host's tools, repositories and leases

The runner SHALL hand every pull a hello holding:

- its interface's version, and `boomdrive --version`'s text, as the runner's version;
- each tool's version: the first line of `flume --version`, `sluice --version` and `git --version`, as each printed it, or the tool named missing;
- the address of each repository the configuration names whose clone is made;
- each lease it holds, by id and number.

It SHALL run no multiplexer's `--version`, and name none among its tools (core.29).

#### Scenario: Repositories kept

- **WHEN** the configuration names `agentplot/flume` and `example/crew`, and only `agentplot/flume`'s clone is made
- **THEN** the hello names `agentplot/flume` alone

#### Scenario: A tool missing

- **WHEN** no program the runner runs as `sluice` exists
- **THEN** the hello names `sluice` as missing, and the pass goes on

#### Scenario: No multiplexer's version

- **WHEN** a hello is made with programs given for `flume`, `sluice`, `git` and `herdr`
- **THEN** its tools are `flume`, `git` and `sluice` alone, and the program given for `herdr` never runs

### Requirement: Every pull carries Flume's host part as Flume printed it

The hello's capacity SHALL be Flume's host part, `running`, `bound`, `room` and `streams`, each as Flume printed it in the pass's listing, Flume's status as flume host gives it, read before its pull. It SHALL leave out Flume's `pools`, `addresses`, `bases` and `terminal_kept`.

#### Scenario: Streams as Flume printed them

- **WHEN** the stub `flume` prints a listing whose host part holds two streams and a pool named `pool-a`
- **THEN** the hello's capacity holds the two streams' text as the stub printed it, and the word `pool-a` appears nowhere in the hello

### Requirement: An offer is taken only for a repository the runner keeps

The runner SHALL answer `refused` an offer for a repository it neither keeps nor drains, with words naming the repository and saying this host's configuration does not keep it, whatever Flume's listing holds under the offer's mark. It SHALL leave unanswered an offer for a repository the configuration names whose clone is not yet made. It SHALL run no command for either.

#### Scenario: A repository not kept

- **WHEN** an offer of a launch in `agentplot/sluice` is pulled and the configuration does not name it
- **THEN** it is answered `refused`, its words naming `agentplot/sluice`, and no `flume` command is run

#### Scenario: A clone not yet made

- **WHEN** an offer of a launch in `agentplot/flume` is pulled, the configuration names it, and its clone is not yet made
- **THEN** it is left unanswered, and is launched at the first pass after its clone is made

#### Scenario: A mark in a repository not kept

- **WHEN** an offer `a` in `example/old-kit` is pulled, the runner neither keeps nor drains `example/old-kit`, and Flume's listing holds a place marked `boomdrive:a`
- **THEN** `a` is answered `refused`, its words naming `example/old-kit`, and no `flume status <place>` is run

### Requirement: An offer waits for each launch it comes after

An offer whose `after` names a launch whose place has not read landed in Flume's status SHALL be answered `held`. Its words SHALL name each launch it waits on and where that stands: not yet launched, launched at a place not landed, refused with that refusal's words, or dropped. Its time SHALL move only when its words do. At the first pass at which each such place reads landed, and its stream has room, it SHALL be launched.

#### Scenario: A dependent held, then launched

- **WHEN** offer `b` comes after `a`, `a` is launched, and Flume's status of `a`'s place reads live
- **THEN** `b` is answered `held` with words naming `a` as launched at its place and not landed; and once the status of `a`'s place reads landed, the next pass launches `b`

#### Scenario: A dependent of a dropped launch

- **WHEN** offer `b` comes after `a`, and `a` was dropped before it was launched
- **THEN** `b` stays `held`, its words naming `a` as dropped, so its place will never land

### Requirement: Room is read from Flume's status and counted down within a pass

The runner SHALL read room from the pass's listing, Flume's status as flume host gives it, read before its pull. The host SHALL have room while its `room` is `null` or above zero. A stream SHALL have room while the host has room, its own `room` is `null` or above zero, and its `queue` is empty. Each launch a part's pass makes SHALL count one against its stream's room and the host's, in that pass alone: the runner SHALL keep no count across parts (record 0026; core.9).

#### Scenario: Room for one

- **WHEN** two offers name stream `work`, whose `room` is 1 and whose `queue` is empty
- **THEN** the first is launched, and the second is left unanswered

#### Scenario: A stream with a queue

- **WHEN** an offer names stream `work`, whose `room` is 2 and whose `queue` holds a place
- **THEN** it is left unanswered, and no `flume` command is run for it

#### Scenario: A host with no room

- **WHEN** an offer names stream `work`, whose `room` is `null`, and the host's `room` is 0
- **THEN** it is left unanswered

#### Scenario: Unbounded

- **WHEN** an offer names stream `default`, whose `room` and the host's are both `null`
- **THEN** it is launched

#### Scenario: Each part counts its own room

- **WHEN** the runner carries `home` and `work`, each offering one launch naming no stream, and every listing Flume gives says the host's `room` is 1
- **THEN** each part launches its own offer, each pass counting only its own launch

### Requirement: A launch is made only while the stream it runs in has room

A launch that names a stream SHALL be launched only while that stream has room, and one that names none only while the host has room. Where Flume's status lists no stream of the name, the launch SHALL be made, so that Flume's refusal is its answer. An offer with no room SHALL be left unanswered, or left `held` with words naming the stream it waits for room in.

#### Scenario: A stream the host does not declare

- **WHEN** an offer names stream `nosuch`, which Flume's status does not list, and the stub `flume` refuses the launch naming `nosuch`
- **THEN** the offer is answered `refused` with Flume's reason as given

#### Scenario: No stream named

- **WHEN** an offer names no stream, and the host's `room` is 0
- **THEN** it is left unanswered; and when the host's `room` is 1, it is launched with no `--stream`

### Requirement: A launch is one `flume launch` naming what the launch gives

The runner SHALL turn a launch into one `flume --json launch --repository <the clone's container> --kind <kind> --name <name> --drive <drive>`, `<drive>` as its repository's drive gives it. It SHALL add `--base`, `--stream`, `--priority`, `--intent`, each `--recipient` with `--recipient boomdrive` after them, each `--hold`, `--hold-submission`, `--brief-file` and each `--agent` only where the launch gives it, and `--mark boomdrive:<id>`. It SHALL add no stream, priority or intent of its own.

#### Scenario: A unit's launch

- **WHEN** an offer `home/12` of `change` named `a` in `example/crew` on `bolt/x` is pulled, with stream `home`, priority 4, intent `home/x`, recipient `home/planner` and a brief, its clone is made, its stream has room, and the host has no attachment
- **THEN** the stub `flume` is run once as `flume --json launch --repository <the container> --kind change --name a --drive local --base bolt/x --stream home --priority 4 --intent home/x --recipient home/planner --recipient boomdrive --brief-file <a file holding the brief> --mark boomdrive:home/12`

#### Scenario: A launch naming no stream, priority or intent

- **WHEN** an offer of `fix` named `b` in `agentplot/flume` gives no stream, priority or intent, and the host has room
- **THEN** the stub `flume`'s arguments hold no `--stream`, `--priority` or `--intent`

### Requirement: A launch's kind is passed as the launch gives it, and no kinds file

The runner SHALL pass a launch's kind to `--kind` as the launch gives it, a name or an identity `<source>/<name>@<version>`, and SHALL pass no `--kinds`: where a host's kinds come from is its Flume configuration (core.5).

#### Scenario: A kind named by its identity

- **WHEN** an offer `home/planner/1` of kind `crew/crew-planner` named `home` in `example/home-blueprints` is pulled with the agent setting `model=opus`, and its stream has room
- **THEN** the stub `flume`'s arguments hold `--kind crew/crew-planner` and `--agent model=opus`, and no `--kinds`

### Requirement: The runner is one more recipient of a launch that names recipients, and no brief is left

The runner SHALL run every `flume` command with `FLUME_RECIPIENT` unset. Where a launch names recipients, its `flume launch` SHALL give them as the launch gives them. It SHALL then name the runner, `--recipient boomdrive`, so Flume holds the place's end for it. Where a launch names none, and other readers of its control plane are on the host, it SHALL name none. It SHALL remove a launch's brief file once Flume answers (core.15, core.54, record 0030).

#### Scenario: A launch's environment and brief

- **WHEN** the stub `flume` answers a launch with a brief
- **THEN** the stub's environment held no `FLUME_RECIPIENT`, and the brief's file no longer exists

#### Scenario: The runner is one more recipient

- **WHEN** the runner launches an offer that names `home/planner`, then an offer that names no recipient, each from crew's kind of control plane
- **THEN** the first launch names `--recipient home/planner` then `--recipient boomdrive`, and no other recipient. The second names no recipient.

### Requirement: Every answer is Flume's

The runner SHALL answer a launch `launched`, at the place Flume's answer names, where `flume` exits 0, and an act `done`. Where `flume` exits 1, it SHALL answer `refused` with the `reason` of Flume's `refused` answer as given. On any other exit, or an answer that is not JSON, it SHALL answer `refused` with Flume's standard error as given. Where `flume` cannot be run at all, it SHALL keep no answer, name why, and try again at the next pass.

#### Scenario: Flume refuses

- **WHEN** the stub `flume` exits 1 printing `{"refused":{"refusal":{"reason":"no stream nosuch on this host"}}}`
- **THEN** the launch is answered `refused` with the words `no stream nosuch on this host`

#### Scenario: Flume is not there

- **WHEN** the program the runner runs as `flume` does not exist
- **THEN** the launch has no answer, the pass names the failure, and the next pass launches it once `flume` is there

### Requirement: A retry, a land, a drop, a priority and a done are Flume's own commands on the launch's place

The runner SHALL act on the place its report holds for the act's launch, forcing only a drop asked again:

- a retry is `flume retry <place>`, with `--stage` and `--words` where the act names them, and `--submission` where it asks for the submission;
- a land is `flume retry <place> --submission`, naming no stage and no words, whatever the launch's kind (core.53; Flume's 203);
- a drop is `flume drop <place>`;
- a priority is `flume priority <place> <n>`;
- a done is `flume done <place>`.

#### Scenario: A retry with words

- **WHEN** an act retries launch `home/12` at stage `code` with the words `use the second option`, and `home/12` was launched at place `P`
- **THEN** the stub `flume` is run as `flume --json retry P --stage code --words "use the second option"`, and the act is answered `done`

#### Scenario: A land

- **WHEN** an act `home/13` lands launch `home/12`, a launch of kind `change`, and `home/12` was launched at place `P`
- **THEN** the stub `flume` is run as `flume --json retry P --submission` and as no other act, the act is answered `done`, and its line begins `home/13: land of home/12`

#### Scenario: A done

- **WHEN** an act declares launch `home/planner/2` done, and it was launched at place `P`
- **THEN** the stub `flume` is run as `flume --json done P`

#### Scenario: A refusal of a retry is never forced

- **WHEN** Flume refuses a retry of launch `scratch/2` at place `P` with the words `the agent flume:2867c6a5947d:fix--lexer:code:1 is not quiet; ask again forced to end it`
- **THEN** the act is answered `refused` with those words, and no call passes `--force`

### Requirement: A priority or a drop of a launch not yet launched is answered from its report

An act whose launch the runner holds unlaunched SHALL run no command. A priority SHALL be answered `done`, and the launch, when made, SHALL carry the newest priority among its own and its acts', in the control plane's order. A drop SHALL be answered `done`, and the launch SHALL never be made, its answer `done` with words naming the drop.

#### Scenario: A priority of a held launch

- **WHEN** launch `b` is held on its After with priority 2, and an act sets its priority to 7
- **THEN** the act is answered `done`, and `b`, once launched, is launched with `--priority 7`

#### Scenario: A drop of a held launch

- **WHEN** launch `b` is held, and an act drops it
- **THEN** the act is answered `done`, `b` is answered `done` with words naming the drop, and no `flume launch` is ever run for `b`

### Requirement: A retry, a land, a confirm or a done of a launch not launched, and an act on another's launch, are refused

A retry, a land, a confirm, a hold or a done of a launch the runner holds unlaunched SHALL be answered `refused`, naming where the launch stands. An act whose launch is no launch of this runner's SHALL be answered `refused`, naming the launch. Neither SHALL run a command, and a land or a hold so refused SHALL change nothing of the launch when it is made (core.15, core.53, core.56, core.59).

#### Scenario: A retry of a held launch

- **WHEN** launch `b` is held on its After, and an act retries it
- **THEN** the act is answered `refused`, its words saying `b` is held and naming what it waits on

#### Scenario: A land of a held launch

- **WHEN** launch `b` is held on its After, an act lands it, and at a later pass `b`'s After reads landed
- **THEN** the land is answered `refused`, its words saying `b` is held and naming what it waits on, no `flume retry` is run, and `b` is then launched as its offer gives it

#### Scenario: A confirm of a held launch

- **WHEN** launch `b` is held on its After, and an act confirms an end of it as `scratch/planner`
- **THEN** the confirm is answered `refused` with the words a retry of `b` is given, saying `b` is held and naming what it waits on, and no `flume confirm` is run

#### Scenario: A hold of a held launch

- **WHEN** launch `b` is held on its After, and an act holds the move its place waits on under words for 28800 seconds
- **THEN** the hold is answered `refused` with the words a retry of `b` is given, saying `b` is held and naming what it waits on, and no `flume hold` is run

#### Scenario: An act on another's launch

- **WHEN** an act names launch `home/99`, which the runner's report does not hold
- **THEN** it is answered `refused`, naming `home/99`, and no `flume` command is run

### Requirement: Each launch, act and command is carried out once

The runner SHALL keep its report in `<data>/control/report.json`, the whole report of every part, each part saving its share after every act and command and before the next. A want a part's share holds settled SHALL be answered from it and not carried out again. An offer with no answer, whose mark `boomdrive:<id>` Flume's listing holds on a place, SHALL be answered `launched` at that place and not launched again.

#### Scenario: A retry not made twice

- **WHEN** a pass retries a place, its report then fails, and the runner starts again from its saved report with the same act pulled
- **THEN** no second `flume retry` is run, and the act is reported `done`

#### Scenario: A launch found by its mark

- **WHEN** the report file is missing, and an offer `home/12` is pulled whose mark `boomdrive:home/12` Flume's listing holds on place `P`
- **THEN** it is answered `launched` at `P`, and no `flume launch` is run

### Requirement: A lease is renewed by every report and let go once refused

Every report SHALL name each lease the runner holds with its work, and so renew it. Where a report's answer refuses an id because its lease is no longer the runner's, the runner SHALL drop it from its report, act on it no more, report it no more, run nothing against its place, and say in one line which place it leaves on the host (core.10).

#### Scenario: A lease refused

- **WHEN** the fake control plane refuses the report of launch `a` at place `P` as no longer this runner's, and later pulls an act on `a`
- **THEN** `a` leaves the report, a line names `P` as left on the host, the act on `a` is answered `refused`, and no `flume` command names `P`

#### Scenario: Renewed before it lapses

- **WHEN** the runner holds a lease expiring 40 seconds after the end of the pass that took it, and `poll_interval` is one minute
- **THEN** the next control pass is due no later than 20 seconds after that pass ended

### Requirement: Flume's status of each place is carried as Flume gave it

For each launch with a place whose repository's clone stands, whether the configuration names the repository or the runner drains it, the runner SHALL carry the place's own status, on one line, under the launch's lease number: `{"status":{"places":<places>}}`, `<places>` the `status.places` of `flume --json status --repository <container> <place>`'s answer as Flume printed it. It SHALL ask again, and move its time, only when its entry in the listing differs, as JSON, from the one carried.

#### Scenario: The status byte for byte

- **WHEN** a launched place's entry in the listing changes, and the stub `flume` prints a fixture for `status --json <place>`
- **THEN** the carried status is `{"status":{"places":`, the fixture's `status.places` byte for byte, and `}}`, on one line, with no host part, and its time is the pass's

#### Scenario: Only the host changed

- **WHEN** a pass's listing differs from the last only in its host part
- **THEN** no `flume status <place>` is run, and the report is unchanged

### Requirement: A place the listing no longer holds keeps its last status

A place the statuses' listing no longer holds SHALL be asked for once a pass by its location. Where Flume answers, its answer SHALL be carried. Where Flume refuses, the last carried status SHALL stand, marked as not listed.

#### Scenario: A place tidied

- **WHEN** the listing no longer holds a carried place, and the stub `flume` refuses `status <place>`
- **THEN** its last carried status stands, marked as not listed

### Requirement: A landing is told to the keeper once

The first pass that reads a carried place landed SHALL tell the keeper of a landing on its repository, so the clone and its view are fetched at once. A landing in a repository the configuration does not name, one the runner drains among them, or whose clone is not yet made, SHALL be told to no keeper.

#### Scenario: A landing told once

- **WHEN** a carried place's status first reads landed
- **THEN** the keeper is told of a landing on its repository once, and not at later passes

#### Scenario: A landing in a repository not kept

- **WHEN** a carried place whose repository the runner drains first reads landed
- **THEN** its status is carried, and the keeper is told nothing

### Requirement: The runner acts only on its own places

The runner SHALL carry and act on only the places its report holds, or whose mark Flume's listing gives as `boomdrive:<id>` for an offer it holds, and SHALL find no place by any other mark (record 0035; core.10). Every other place on the host SHALL be read in the listing and left alone.

#### Scenario: The user's own place

- **WHEN** Flume's listing holds a place with no mark beside the runner's own
- **THEN** no `flume` command names it, and no report carries it

#### Scenario: A mark the runner does not give

- **WHEN** an offer `scratch/4` is pulled with no answer, and Flume's listing holds the mark `other:scratch/4` on place `P` and no place marked `boomdrive:scratch/4`
- **THEN** the offer is not answered `launched` at `P`, and no line names the mark `other:scratch/4`

### Requirement: The runner says each act, one line each

The control pass SHALL write one line on standard error for each launch, act, refusal, lease let go and command, prefixed with its id. A control pass in which nothing changed SHALL write nothing.

#### Scenario: A launch said

- **WHEN** a pass launches `home/12` at place `P`
- **THEN** it writes one line beginning `home/12:` and naming `P`

#### Scenario: A quiet pass

- **WHEN** a pass finds nothing new to take, act on or carry
- **THEN** it writes nothing

### Requirement: Work under a lapsed lease waits for a live one

By the runner's clock at the start of a control pass, an offer whose lease has expired SHALL be neither launched, held nor refused, an act on a launch whose lease in the report has expired SHALL not be carried out, and a command whose lease has expired SHALL not be answered. Each SHALL wait until a pull gives it under a live lease. An answer already given SHALL stand (core.10, core.24).

#### Scenario: An offer whose lease lapsed

- **WHEN** the fake control plane offers launch `a` under a lease that expired a minute before the pass
- **THEN** no `flume launch` is run, `a` has no answer in the report, and once a pull offers `a` under a live lease it is launched

#### Scenario: An act on a lapsed launch

- **WHEN** the runner holds launch `a` at place `P` under a lease that has expired, and the fake control plane asks a retry of `a`
- **THEN** no `flume` command names `P`, and the retry has no answer in the report

#### Scenario: A command whose lease lapsed

- **WHEN** the fake control plane gives a branch command under a lease that has expired
- **THEN** the command has no answer in the report and the pass says nothing; and once a pull gives it under a live lease, it is answered `refused`, naming sluice, and no `sluice` command is run

### Requirement: The statuses are carried against Flume's listing as it stands once the wants are answered

The statuses' listing SHALL be Flume's listing as it stands once the pull's wants are answered. Where answering them ran a `flume launch` or an act of Flume's, it SHALL be Flume's status as flume host gives it then. Where it ran neither, it SHALL be the pass's listing (record 0027). A command runs no tool, so it SHALL NOT make the listing be read again.

#### Scenario: A place tidied while the pass answers its wants

- **WHEN** a carried place `P` stands live in the pass's listing, as carried, and while the pass launches another offer Flume tidies `P` landed, keeping its record `P@<at>`
- **THEN** Flume's listing is read again after the launch, and that pass carries Flume's answer for `P` as its status, naming `P@<at>`, tidied and landed

#### Scenario: A quiet pass reads the listing once

- **WHEN** a pass's wants run no `flume` command
- **THEN** it reads Flume's status once, before its pull

#### Scenario: A pass that answers a command reads the listing once

- **WHEN** the runner holds launch `a` at a place Flume stands, and a pull gives the offer `a` and a branch command, and no other want
- **THEN** the command is answered `refused`, naming sluice, and the pass reads Flume's status once, before its pull

### Requirement: No answer turns on the round a want is taken in

The launches a part makes SHALL be those the control plane's order makes. An act answered from the report SHALL be answered where the control plane's order puts it, and an act on a launch the same pull offers SHALL be carried out once that launch is made, in the same pass where the pass waits for its commands (core.50).

#### Scenario: An act ahead of its own launch

- **WHEN** a pull gives a priority of `a`, then the offer `a`, and `a` is launched that pass at place `P`
- **THEN** `flume priority P` is run in the same pass, after the launch, and the act is answered `done`

#### Scenario: A drop ahead of a held launch

- **WHEN** launch `b` is held on its After, and a pull gives a drop of `b`, then the offer `b`, at the pass at which `b`'s After reads landed
- **THEN** the drop is answered `done`, `b` is answered `done` with words naming the drop, and no `flume launch` is run for `b`

### Requirement: An act on a place Flume does not stand costs the reading of Flume's refusal

Before it runs an act's command on a place the pass's listing does not hold, the runner SHALL read `flume --json status <place>`, naming no repository. Flume's refusal SHALL be the act's answer, `refused` with Flume's words, and the act's command SHALL NOT be run; a status Flume gives SHALL have the command run; where Flume could not be run, the act SHALL be left to the next pass (core.51; record 0010, as amended on 2026-11-07).

#### Scenario: An act on a place the listing does not hold, which Flume stands

- **WHEN** the runner holds launch `a` at place `P`, the pass's listing does not hold `P`, Flume gives `flume --json status P`, and a pull gives the offer `a`, then a priority of `a`
- **THEN** `flume priority P` is run, and the act is answered `done`

#### Scenario: A place whose status Flume could not be read for

- **WHEN** the runner holds launch `a` at place `P`, Flume no longer stands `P` and cannot be run for `flume --json status P`, and a pull gives the offer `a`, then a drop of `a`
- **THEN** no `flume drop P` is run, and the drop has no answer and is named not carried out; and at the next pass, Flume refusing `P`'s status, the drop is answered `refused` with Flume's words

### Requirement: Each part saves its share of the one report file

The report file SHALL name in `parts` the labels of the parts whose share it holds. A part's share SHALL be the entries its control plane owns. To save its share, a part SHALL take the file's own lock, held for that save alone, read the file, replace the part's entries, keep every other entry as it stands, add its label to `parts`, and write the whole by rename (record 0026; core.36).

#### Scenario: A part's save keeps every other part's share

- **WHEN** the report file holds `home`'s launch `home/1` and `work`'s act `work/2`, and `home` saves its share holding `home/1` and `home/3`
- **THEN** the file holds `home/1`, `home/3` and `work/2`, and names `home` and `work` in `parts`

### Requirement: A part the report file does not hold takes its share from its pull

A report file with no `parts`, as a release before wrote it, SHALL hold every part's share. A part SHALL read its share from the file where the file names it in `parts` or names no `parts`. Where the file is missing, or names others in `parts` and not the part, the part SHALL take its share from the report its pull gives back (core.10).

#### Scenario: A file from the release before

- **WHEN** the report file has no `parts` and holds `work`'s act `work/2` settled, and `work` pulls `work/2` again
- **THEN** `work/2` is answered from the file, and no `flume` command is run for it

#### Scenario: A part the file does not hold

- **WHEN** the report file names only `home` in `parts`, and `work`'s pull gives back a report holding `work/2` settled
- **THEN** `work` takes `work/2` from its pull's report, answers it from there, and saves it with `work` named in `parts`

### Requirement: A bolt is a launch

The runner SHALL take a launch of a kind that lands with no stages, as a bolt's base place is, as it takes any launch: under its lease, for a repository it keeps, while its stream has room as Flume's status gives it, counted against that room within the pass, and as one `flume launch` naming what the launch gives. It SHALL read no kind to tell such a launch from another, and SHALL ask no tool to make, move or remove a branch (core.9, core.15, core.52; Flume's 202).

#### Scenario: A bolt and its unit

- **WHEN** a pull offers `home/bolt/3` of kind `bolt` named `x` in `example/crew` on `main`, then `home/14` of kind `change` named `a` on `bolt/x`, both with stream `home`, whose `room` is 2, the clone is made, and the host has no attachment
- **THEN** the stub `flume` is run as `flume --json launch --repository <the container> --kind bolt --name x --drive local --base main --stream home --mark boomdrive:home/bolt/3`, then as `flume --json launch --repository <the container> --kind change --name a --drive local --base bolt/x --stream home --mark boomdrive:home/14`; both are answered `launched`, and no `sluice` command is run

#### Scenario: A bolt counts against its stream's room within its pass

- **WHEN** a pull offers the bolt `home/bolt/3`, then its unit `home/14`, both with stream `home`, whose `room` is 1
- **THEN** the bolt is launched and the unit is left unanswered; and at the next pass, whose listing gives `home` a `room` of 1 again, the unit is launched

### Requirement: A bolt is landed on a land

The runner SHALL carry out a land of a launch whose kind lands with no stages, as a bolt's base place is, as `flume retry <place> --submission`, as it carries out any land. Flume's answer SHALL be the act's, a refusal while a place on its branch is live among them (core.1, core.11, core.52, core.53; Flume's 203).

#### Scenario: A bolt's send

- **WHEN** an act lands launch `home/bolt/3`, which was launched at place `P`
- **THEN** the stub `flume` is run as `flume --json retry P --submission`, and the act is answered `done`

#### Scenario: A send Flume refuses

- **WHEN** an act lands launch `home/bolt/3` at place `P`, and the stub `flume` exits 1 refusing it with the reason `the places on bolt/x are live: Q`
- **THEN** the act is answered `refused` with the words `the places on bolt/x are live: Q`, and no `sluice` command is run

### Requirement: The hello names the repositories drained apart from those kept

Apart from its repositories, the hello SHALL name the address of each repository the runner drains, as the clones spec has it, and SHALL not name it among its repositories.

#### Scenario: A repository draining in the hello

- **WHEN** the configuration no longer names `example/kit`, its clone is made, and the report holds launch `a` launched at `P` in `example/kit`, whose carried status reads `P` live
- **THEN** the hello names `example/kit` as drained, and not among its repositories

### Requirement: Nothing more is launched in a repository drained

Where the runner drains a repository, an offer there whose place Flume's listing holds under its mark SHALL be answered `launched` at that place, and any other SHALL be refused as one in a repository not kept. It SHALL run no command for either.

#### Scenario: A repository drained

- **WHEN** the runner drains `example/kit` for launch `a`, and an offer `b` of a launch in `example/kit` is pulled, with room on the host
- **THEN** `b` is answered `refused`, its words naming `example/kit`, and no `flume launch` is run

### Requirement: A place whose repository has no clone is asked of Flume no more

For a launch whose repository's clone does not stand, the runner SHALL ask Flume nothing of its place, and the status last carried SHALL stand as it was.

#### Scenario: A place in a repository with no clone

- **WHEN** the pull gives launch `a`, launched at `P` in `example/old-kit`, the runner has no clone of `example/old-kit`, and `P`'s entry in the listing changes
- **THEN** no `flume status P` is run, and `a`'s carried status is as it was

### Requirement: A place in a repository drained is followed to its end through its clone

Where the configuration drops a repository while a place the runner launched there has not ended, the runner SHALL carry that place's status, as each pull gives its launch, through the repository's clone, which it drains, until the place has ended, as the clones spec has it. No old name of a repository SHALL be matched to a new one: a launch is followed only through the clone of the repository it names.

#### Scenario: A place in a repository drained

- **WHEN** the report holds launch `a` launched at `P` in `example/kit`, the configuration no longer names `example/kit`, its clone stands, the pull still gives `a`, and `P` lands, then is tidied while an end of it is pending
- **THEN** each time, `flume --json status --repository <container> P` is run with `example/kit`'s container, and its answer is carried: first `P` landed, then its record `P@<at>` tidied and landed

### Requirement: Each launch's repository is kept with its answer

The runner's report SHALL hold, with each launch it answers, the repository the offer named, as the offer wrote it, from the pass that first answers it, and SHALL never change it. A launch the report holds with no repository SHALL gain the offer's at the first pull that gives it.

#### Scenario: A launch's repository kept with its answer

- **WHEN** offer `a` of a launch in `agentplot/flume` is launched, and a report file of before holds launch `b` launched with no repository
- **THEN** the report file's `a` names `agentplot/flume`, and its `b` names the repository of `b`'s offer once a pull gives `b`

### Requirement: An end owed to the runner is confirmed by its key once its control plane has taken it

Only once the answer to a report the pass sent names the launch's status taken, and the report file holds the part's share after that answer, SHALL the runner confirm the ends the status gives pending for `boomdrive`. It SHALL run `flume --json confirm --recipient=boomdrive -- <key>…` for each run of the launch's consecutive keys in the feed, naming no repository, and SHALL read the answer only by Flume's exit, carrying and keeping nothing of it (core.11, core.54).

#### Scenario: A landing held for the runner

- **WHEN** the runner holds launch `a`, which names the recipient `scratch/planner`, at place `P`, carried live, and between two passes `P` lands and Flume tidies it, holding its record `P@<at>` with its landing pending for `boomdrive` alone
- **THEN** the next pass carries Flume's answer for `P` as `a`'s status, naming `P@<at>`, tidied and landed, reports it, and, the fake control plane's answer naming `a`'s status taken, runs `flume --json confirm --recipient=boomdrive -- <the landing's key>` once and no `flume inbox`; and at the pass after, Flume refusing `P`'s status, that status stands, not listed, and nothing is confirmed

#### Scenario: A drop held for the runner

- **WHEN** an act drops launch `a`, which names the recipient `scratch/planner`, at place `P`, and Flume tidies `P`, holding `P@<at>` with its end `over/dropped` pending for `boomdrive`
- **THEN** the pass carries `P@<at>`, tidied and dropped, as `a`'s status, and once the answer to its report names that status taken, confirms the drop's key once

#### Scenario: A live place's end

- **WHEN** the runner holds launch `a` at place `P`, live, and Flume gives `P` a stage's end pending for `boomdrive` and `scratch/planner`
- **THEN** the pass carries the status and, once the answer to its report names it taken, confirms that end's key as `boomdrive`; and the next pass, Flume giving the end pending for `scratch/planner` alone, confirms nothing

### Requirement: What waits on a place reads its landing from the record Flume holds

An offer whose `after` names a launch whose place Flume has tidied, landed, and holds for the runner SHALL read that place landed from the record carried, and SHALL be launched at the first pass at which that holds and its stream has room, as for any place that reads landed.

#### Scenario: A dependent of a landing held for the runner

- **WHEN** offer `b` comes after `a`, `a` is launched at place `P` and held, and between two passes `P` lands and Flume tidies it, holding `P@<at>` for `boomdrive`
- **THEN** the next pass launches `b`, its listing holding `P@<at>` landed, and carries `P@<at>`, tidied and landed, as `a`'s status

### Requirement: No launch is made with a Flume older than the least

The least Flume the runner runs with SHALL be `0.46.0`, the first whose status numbers each end in the host's feed. Where the first line of `flume --version`, as the hello reads it, names an older version, or none, the runner SHALL launch no offer, leaving each unanswered, or held where it was held, while acts and statuses go on. Where Flume is missing, a launch SHALL be tried as before (core.38; record 0030 as amended on 2026-11-09).

#### Scenario: A Flume older than the least

- **WHEN** an offer `a` is pulled with room for it, and the program the runner runs as `flume` prints `flume 0.38.3` for `--version`
- **THEN** no `flume launch` is run, and `a` has no answer in the report

#### Scenario: A Flume at the least

- **WHEN** the same offer is pulled again, and `flume --version` now prints `flume 0.46.0`
- **THEN** `a` is launched

### Requirement: A Flume older than the least is said once

The runner SHALL say one line naming what Flume said for `--version` and the least it runs with, at the first pass that reads it so, and nothing more of it until Flume's version changes.

#### Scenario: Said once while it lasts

- **WHEN** two passes in turn read `flume 0.38.3` for `--version`, with an offer pulled at each
- **THEN** the first says one line naming `flume 0.38.3` and `0.46.0`, and the second says nothing of it

### Requirement: A confirm is Flume's confirm of the keys it names, as the recipient it names

The runner SHALL carry out a confirm as any act on its launch's place, by `flume --json confirm --recipient=<recipient> -- <key>…`, naming the one recipient and exactly the keys the act names, in its order, and no other, so that neither is read as a flag. Flume's answer SHALL be the confirm's, and its line SHALL name it `confirm as <recipient>` (core.1, core.11, core.56; Flume's 43).

#### Scenario: A confirm

- **WHEN** the runner holds launch `a` at place `P`, whose ends' deliveries in the pass's listing are `K1` and `K2`, and an act `a/confirm` confirms `K1` as `scratch/planner`
- **THEN** Flume is run as `flume --json confirm --recipient=scratch/planner -- K1` and as no other act, the act is answered `done`, and the pass says `a/confirm: confirm as scratch/planner of a at P: done`

#### Scenario: A confirm Flume refuses

- **WHEN** the same confirm is run, and Flume refuses it with the words `the delivery key K1 was not confirmed as scratch/planner: it is not owed to scratch/planner`
- **THEN** the act is answered `refused` with Flume's words, as given

#### Scenario: A tidied place's record

- **WHEN** Flume has tidied `P`, keeping its record `P@<at>`, whose end of delivery `K1` is pending for `scratch/planner`, and an act confirms `K1` as `scratch/planner`
- **THEN** Flume's confirm of `K1` as `scratch/planner` is run, and the act is answered `done`

#### Scenario: Neither the recipient nor a key read as a flag

- **WHEN** a confirm names the recipient `-x` and the keys `--recipient=boomdrive` and `K1`
- **THEN** Flume is run as `flume --json confirm --recipient=-x -- --recipient=boomdrive K1`

### Requirement: Each key a confirm names is the delivery of an end of its launch's place

Before it runs a confirm, the runner SHALL read its launch's place as Flume gives it: its entry in the pass's listing, standing or kept tidied, else Flume's answer to `flume --json status <place>` (core.51). A confirm naming a key that is the `delivery` of no end of that entry SHALL be answered `refused`, naming the key and the place, and SHALL run no `flume confirm` (core.10, core.26, core.56).

#### Scenario: A key of another place

- **WHEN** the runner holds launch `a` at place `P`, whose end's delivery is `K1`, and launch `b` at place `Q`, whose end's delivery is `K3`, and an act on `a` confirms `K1` and `K3` as `scratch/planner`
- **THEN** the act is answered `refused`, its words naming `K3` and `P`, and no `flume confirm` is run

#### Scenario: A place the listing does not hold

- **WHEN** the pass's listing does not hold `P`, Flume answers `flume --json status P` with `P`'s entry, whose end's delivery is `K1`, and an act confirms `K1` as `scratch/planner`
- **THEN** Flume's confirm of `K1` is run after that status, and the act is answered `done`

### Requirement: A confirm as the runner, or of no key, is refused

A confirm naming as its recipient the runner's own name, `boomdrive`, whose ends the runner carries and collects for itself, or naming no key, SHALL be answered `refused`, its words saying which, and SHALL run no command for it (core.54, core.56).

#### Scenario: A confirm as the runner

- **WHEN** an act confirms `K1` of launch `a`'s place as `boomdrive`
- **THEN** it is answered `refused`, its words naming `boomdrive`, and no `flume` command is run for it

#### Scenario: A confirm of no key

- **WHEN** an act confirms no key of launch `a`'s place as `scratch/planner`
- **THEN** it is answered `refused`, its words saying it names no delivery key, and no `flume` command is run for it

### Requirement: A place's ends are owed to the runner until its control plane has taken them

The runner SHALL carry each place's status as it carries any, a record Flume holds after the place's tidy, `<location>@<at>`, among them. Each end the status gives pending for `boomdrive`, of a live place or of a held record, SHALL stay owed in Flume until the control plane has taken a report holding that status. It SHALL run no `flume inbox` and no `flume wait` (core.11, core.54; record 0030 as amended on 2026-11-09; weir record 0006; Flume record 0061).

#### Scenario: A report not taken

- **WHEN** Flume holds `P@<at>` with its landing pending for `boomdrive`, and the fake control plane refuses the pass's report
- **THEN** nothing is confirmed and `P@<at>` stays pending for `boomdrive`; and the next pass, its report taken, confirms the landing's key

#### Scenario: A status not taken

- **WHEN** Flume holds `P@<at>` with its landing pending for `boomdrive`, and the fake control plane takes the pass's report but leaves `a`'s status
- **THEN** nothing of `P@<at>` is confirmed; and at a later pass whose answer names `a`'s status taken, its landing's key is confirmed

#### Scenario: The report file lost

- **WHEN** the fake control plane took a report carrying `a` at `P` live, `P` then lands and is tidied, held for `boomdrive`, the next pass's report is refused, and the report file is then removed
- **THEN** the pass after takes `a` from its pull, carries `P@<at>` from Flume as `a`'s status, still pending for `boomdrive`, and confirms its landing's key once the answer to its report names that status taken

### Requirement: An end of a launch the runner carries is confirmed only in a status its control plane took

The runner SHALL confirm an end of a launch it carries only where the launch is one the pull gives, answered `launched` at a place whose clone stands, whose carried status is listed and named taken in the answer to the pass's report, the report file holding the part's share after that answer. A launch let go, or whose lease was refused, is no launch it carries. The runner SHALL confirm nothing while Flume is older than the least (each-recipient-confirms-its-own-ends).

#### Scenario: A record pending for a recipient too

- **WHEN** Flume holds `P@<at>` with its landing pending for `boomdrive` and for `scratch/planner`, and the runner confirms it
- **THEN** at the next pass `P@<at>` is carried as Flume gives it, pending for `scratch/planner` alone, listed, and nothing more is confirmed

#### Scenario: A record pending for no end of the runner's

- **WHEN** the runner carries `P@<at>`, tidied and landed, its landing pending for `scratch/planner` alone, as for a place launched before the runner named itself a recipient
- **THEN** nothing is confirmed for it

#### Scenario: A lease refused before its end was confirmed

- **WHEN** the fake control plane refuses the report of launch `a` at place `P` as no longer this runner's, and Flume then tidies `P`, holding `P@<at>` for `boomdrive`
- **THEN** `a` leaves the report, the pass after confirms the landing's key of `P@<at>` as `boomdrive` and asks nothing else of `P`, and the pass after that confirms nothing more

#### Scenario: Nothing confirmed below the least

- **WHEN** Flume holds `P@<at>` with its landing pending for `boomdrive`, and the program the runner runs as `flume` prints `flume 0.20.0` for `--version`
- **THEN** the pass carries `P@<at>` as `a`'s status and reports it, and runs no `flume confirm`

### Requirement: A confirmation Flume refuses or cannot run is made again

Where Flume refuses a confirmation, the runner SHALL say one line, prefixed with the launch's id, naming the place and Flume's words; where Flume cannot be run for it, one line naming the place and why. It SHALL confirm the ends the carried status still gives pending for `boomdrive` again at a later pass whose report is taken.

#### Scenario: A confirmation Flume could not run

- **WHEN** the runner carries `P@<at>` held for `boomdrive`, its report is taken, and `flume` cannot be run for the confirmation
- **THEN** the pass says one line beginning `a:` that names `P@<at>` and why; and the next pass, Flume running, confirms the landing's key

#### Scenario: A confirmation Flume refuses

- **WHEN** the runner carries `P@<at>` held for `boomdrive`, its report is taken, and Flume refuses the confirmation
- **THEN** the pass says one line beginning `a:` that names `P@<at>` and Flume's words; and the next pass confirms the landing's key again

### Requirement: Every pull's hello names each drive's repositories with their folders

The hello SHALL name each drive of the configuration, by its name, with each repository the drive names whose clone is made, in the configuration's order: its address as the configuration writes it, and its clone's container, the folder `flume launch --repository` names. A drive none of whose clones is made SHALL be named with none, and no drive SHALL name a repository the configuration no longer names.

#### Scenario: Each drive's repositories with their folders

- **WHEN** the configuration's drive `home` names `agentplot/flume` and `example/crew`, its drive `work` names `example/app`, and its drive `idle` names `example/later`; the clones of `agentplot/flume` and `example/app` are made, `example/crew`'s and `example/later`'s are not; and `example/kit`'s clone stands, which the configuration no longer names
- **THEN** the hello names `home` with `agentplot/flume` at its container alone, `work` with `example/app` at its container, and `idle` with none, and no drive names `example/kit`

### Requirement: A hold is Flume's hold of the move its launch's place waits on

The runner SHALL carry out a hold as any act on its launch's place, by `flume --json hold <place> --waiting --for=<n>s -- <words>`, `<n>` being the act's bound in whole seconds and `<words>` exactly the act's words, after `--`, so that they are never read as a flag. Its line SHALL name it `hold for <n>s`, holding none of its words (core.11, core.59; Flume's 130).

#### Scenario: A hold

- **WHEN** the runner holds launch `a` at place `P`, and an act `a/hold` holds the move `P` waits on under the words `the user sends it on the landings card, row 3` for 28800 seconds
- **THEN** Flume is run as `flume --json hold P --waiting --for=28800s -- "the user sends it on the landings card, row 3"` and as no other act, the act is answered `done`, the pass says `a/hold: hold for 28800s of a at P: done`, and no line holds the words

#### Scenario: The words not read as a flag

- **WHEN** a hold names the words `--stage code` and a bound of 0 seconds
- **THEN** Flume is run as `flume --json hold P --waiting --for=0s -- "--stage code"`

### Requirement: Flume's answer is the hold's

The runner SHALL judge nothing of what a hold's place waits on, and SHALL renew and end no hold of its own accord. Flume's answer SHALL be the hold's (core.1, core.11, core.59; Flume's 130).

#### Scenario: A hold Flume refuses

- **WHEN** the runner holds launch `a` at place `P`, an act holds the move `P` waits on, and Flume refuses it with the words `the place P waits on no move of its caller's`
- **THEN** the act is answered `refused` with Flume's words, as given

### Requirement: A hold with no words is refused

A hold whose words are empty SHALL be answered `refused`, its words saying it says nothing of who makes the move, and SHALL run no command for it (core.59; Flume's 130).

#### Scenario: A hold with no words

- **WHEN** an act holds the move launch `a`'s place waits on under empty words for 28800 seconds
- **THEN** it is answered `refused`, its words saying it says nothing of who makes the move, and no `flume` command is run for it

### Requirement: An end is confirmed only while Flume still lists it owed

Of the keys a pass would confirm, the runner SHALL confirm only those that Flume's listing, read once after the answer to the pass's report where any key is to be confirmed, still gives pending for `boomdrive` at the place. Where that listing cannot be read, it SHALL confirm nothing that pass, and a later pass SHALL confirm what Flume still owes (core.54).

#### Scenario: A record Flume forgot before the confirm

- **WHEN** the runner carries `P@<at>` with its landing pending for `boomdrive`, and Flume forgets the record while the pass's report is sent and taken
- **THEN** no `flume confirm` is run and nothing is said of it; and the next pass carries the status not listed and confirms nothing

#### Scenario: Flume's listing unread at the confirm

- **WHEN** the runner carries `P@<at>` with its landing pending for `boomdrive`, its report is taken, and Flume's listing cannot be read after it
- **THEN** nothing is confirmed that pass; and the next pass, Flume's listing read, confirms the landing's key

### Requirement: Each want is carried on a thread of its own

A part SHALL start each want's tool command, a `flume launch`, Flume's command for an act on a place, with Flume's status of the place where the listing does not hold it, and sluice's preview or release, on a thread of its own as soon as the pull gives it, and SHALL wait on none of them before it takes the pull's next want. Each launch taken SHALL run at once (record 0002 as amended on 2026-11-19; core.50).

#### Scenario: A slow launch holds no other launch

- **WHEN** a pull offers `a`, whose launch is readied only once `b`'s has been asked of Flume, then `b`
- **THEN** both are launched in the one pass, `b`'s launch asked while `a`'s runs

#### Scenario: A slow launch holds no land

- **WHEN** the runner holds `x` at a place Flume stands, and a pull offers `x` and `a`, whose launch is readied only once `x`'s land has been asked, then gives a land of `x`
- **THEN** `flume retry --submission` is run on `x`'s place while `a`'s launch runs, and the land is answered `done`

### Requirement: A launch in flight holds its room

A pull's launches SHALL take the stream's room in the control plane's order, and a launch in flight whose place Flume's listing does not hold yet SHALL hold its room at each later pass until its answer is taken (core.9, core.50).

#### Scenario: A slow launch keeps its room

- **WHEN** stream `work` has room for one, a part's pass starts `a`'s slow launch into it, and its next pass, whose listing does not hold `a`'s place yet, is offered `b` into `work`
- **THEN** `b` is not launched while `a`'s launch runs

### Requirement: An act waits only until its launch is made

An act on a launch being made SHALL wait, neither run nor answered, until that launch's answer is taken. Acts on one launch SHALL run one at a time in the control plane's order, each once every act before it on that launch is answered; acts on different launches SHALL run side by side. A drop of a launch not yet made SHALL be answered `done`, and the launch never made (core.50).

#### Scenario: An act on a launch being made

- **WHEN** a pull gives the offer `a`, whose launch is slow, then a priority of `a`, and the part makes two passes while the launch runs
- **THEN** no `flume priority` is run and the act is not answered at either; once `a` is made, `flume priority` is run on its place and its answer goes up before the next pass

### Requirement: An offer waits for a launch being made that it comes after or works from

An offer whose After names a launch being made, or whose base is the branch `<kind>/<name>` of a place being made, SHALL wait, neither launched nor answered, until that launch's answer is taken, so its answer reads where that launch stands and its base stands (core.50; Flume's 202).

#### Scenario: A unit waits for its bolt's launch

- **WHEN** a pull offers the bolt `home/bolt/3` of kind `bolt` named `x`, then its unit `home/14` on `bolt/x`
- **THEN** the unit's `flume launch` runs only once the bolt's has returned, and both are answered `launched`

### Requirement: Each answer goes up once it is made

Each command's answer SHALL come back to its part over a channel as soon as the command returns, and SHALL wake the part, which SHALL take it, save its share, start each act or preview of the last pull that waited on it, and send its report where it changed, between its passes, waiting on no other command and on no pass's end (core.50).

#### Scenario: An answer goes up while another launch runs

- **WHEN** a part's pass starts `a`'s launch, which is slow, and `b`'s
- **THEN** the pass ends without waiting on either; a report holding `b` launched goes up as soon as `b`'s answer comes back, while `a`'s launch runs, and one holding `a` launched once it is made, each before the part's next pass

### Requirement: `run --once`'s pass waits for every command it started

`boomdrive run --once`'s one pass SHALL wait for every command it started, take their answers and start what waited on them, before it carries the statuses and sends (core.50).

#### Scenario: A launch and an act on it in one pass

- **WHEN** `run --once`'s pull gives a priority of `a`, then the offer `a`
- **THEN** `a` is launched, then `flume priority` is run on its place, and the one report the pass sends holds both

### Requirement: A want in flight is not taken again

A want whose command is in flight SHALL NOT be taken again from a later pull, and its answer SHALL be reported once (core.10).

#### Scenario: A later pass while a launch runs

- **WHEN** a part's pass starts `a`'s slow launch, and its next pass's pull offers `a` again
- **THEN** no second `flume launch` is run for `a`, and the pass says nothing of it

### Requirement: An answer for a lease let go while its command ran is not reported

Where the control plane lets go or refuses a want, or the launch an act acts on, while that want's command runs, its answer SHALL NOT be reported or kept, and one line SHALL say so, beginning with the want's id (core.10).

#### Scenario: A land whose launch's lease is refused while it runs

- **WHEN** the runner holds `x`, a land of `x` runs slowly, and the control plane refuses `x`'s lease at the part's next pass
- **THEN** once the land returns, a line reads `x/land: let go by the control plane while its command ran: its answer is not reported`, the land is not in the report, and nothing more is sent

### Requirement: A command in flight when the runner stops is left to finish

Stopped, a part SHALL begin no further pass, and SHALL wait for each command in flight to end, take its answers and send them, starting nothing more (core.10).

#### Scenario: A launch in flight at the stop

- **WHEN** a part's pass starts `a`'s slow launch, and the runner stops
- **THEN** the part waits for the launch, and a report holding `a` launched goes up before the part ends

### Requirement: Every place in a kept repository that a part did not launch is reported to it, with no lease

At each control pass the runner SHALL give the part's share, as `unleased`, each place Flume's listing holds in the clone of a repository it keeps or drains whose mark is not the runner's mark of a launch the share holds, by its `place`, with the repository's address and its entry carried as Flume printed it. It SHALL act on none, and keep them in memory alone (record 0054; core.1, core.10, core.11, core.35).

#### Scenario: A place started by hand

- **WHEN** Flume's listing holds the place `/p/places/note--by-hand` in the clone of `agentplot/flume`, with no mark, and the part `home` holds one launch in `agentplot/flume`
- **THEN** `home`'s report names its launch with its lease, and `/p/places/note--by-hand` among `unleased`, with `agentplot/flume` and its entry as Flume printed it

#### Scenario: Another part's launch

- **WHEN** the part `home` launched the place of `home/1` in `agentplot/flume`, and the part `cloud` holds no launch there
- **THEN** `cloud`'s report names that place among `unleased`, and `home`'s names it under `home/1` alone

#### Scenario: A place in no kept repository

- **WHEN** Flume's listing holds a place whose `repository` is no clone the runner keeps or drains
- **THEN** no part's report names it

#### Scenario: Carried again as it stood

- **WHEN** an unleased place's entry is the same at two control passes
- **THEN** the second report gives it with the first pass's time

### Requirement: A launch of a control plane that the runner alone reads names the runner alone

Where a launch names no recipient, and the runner alone reads its control plane, its `flume launch` SHALL name the runner alone, `--recipient boomdrive`. Flume then takes the launch and holds each end of the place for the runner. The runner SHALL carry the place's status, with its question, as it carries every status (core.54, record 0030 as amended on 2026-11-26).

#### Scenario: A launch read through the runner alone

- **WHEN** the runner launches an offer with no recipient over the stub `flume`, from a control plane that the runner alone reads
- **AND** the place stops short on the question "Which width is a tab: 4 or 8?"
- **THEN** the launch names `--recipient boomdrive` and no other recipient
- **AND** the report that the control plane takes holds the place's status, with the question, as Flume gave it

### Requirement: Every pull's hello names each kept repository's status, as Flume gave it

Each status a pass reads SHALL name the folder of each clone of the hello's drives, once each and in order. The hello SHALL name each kept repository's status by its address. The status SHALL be the item of Flume's `status.repositories` that names the clone's folder, as Flume printed it. Where there is none, it SHALL be missing, with words saying why (core.1, core.11).

#### Scenario: Each kept repository's status, as Flume gave it

- **WHEN** `agentplot/flume` and `example/app` are kept, and Flume's status gives an item for `agentplot/flume`'s clone alone
- **THEN** each status read names both clones' folders in order, the hello names `agentplot/flume`'s status as Flume printed its item, and `example/app`'s missing with `Flume's status names no status of the repository's clone`

#### Scenario: A status Flume refused gives no repository's status

- **WHEN** Flume refuses its status with `no store`
- **THEN** the hello names each kept repository's status missing with `no store`

### Requirement: A drop Flume refuses as its agent not quiet is asked again, forced, after a set wait

Where Flume refuses a drop and its reason holds the words `not quiet`, the runner SHALL keep no answer for the act and say so in one line. It SHALL wait 60 seconds on its clock, then run `flume drop <place> --force`, and answer the act as Flume answers that forced drop. It SHALL ask the forced drop no more.

#### Scenario: A drop refused as not quiet is asked again and forced

- **WHEN** an act `home/22` drops launch `scratch/7` at place `P`, and Flume refuses the drop with the words `the agent flume:2867c6a5947d:fix--lexer:code:1 is not quiet; ask again forced to end it`
- **THEN** the runner says `home/22: drop of scratch/7 at P: refused by Flume: <the words>: asked again forced in 60s`, waits 60 seconds on its clock, and runs `flume --json drop P --force`
- **AND** the act is answered `done` as Flume answered the forced drop, and the first refusal is not reported

#### Scenario: A forced drop refused

- **WHEN** Flume refuses a drop as not quiet, and then refuses the forced drop with the words `the agent flume:1:a:code:1 did not end: the terminal is gone`
- **THEN** the act is answered `refused` with the forced drop's words, and no third drop is run

### Requirement: A drop Flume refuses for another reason is answered in Flume's words

A drop that Flume refuses with a reason that does not hold the words `not quiet` SHALL be answered `refused` with Flume's words. The runner SHALL not wait, ask it again or force it.

#### Scenario: A drop refused for another reason is not forced

- **WHEN** Flume refuses the drop of launch `a` at place `P` with the words `the place fix--a-notes on its branch bolt/a is live`
- **THEN** the act is answered `refused` with those words, the runner waits for nothing, and no call passes `--force`

### Requirement: A stop during a drop's wait leaves the act for the next start

Where the runner stops while it waits to ask a drop again forced, it SHALL run no forced drop and keep no answer for the act. Its next start SHALL carry the act out again from its unforced drop.

#### Scenario: The runner stops during the wait

- **WHEN** Flume refuses a drop as not quiet, and the runner stops during the wait
- **THEN** no forced drop is run, the act has no answer, and the pass says `not carried out: the runner stopped before it asked again forced`
- **AND** the next pass runs the unforced drop again

### Requirement: The attachments are read where flume keeps them

The runner SHALL read the host's attachments in `$XDG_CONFIG_HOME/flume/accounts`, else `~/.config/flume/accounts`, of the environment it started in, each account's file `<account>/host.toml`, through the form `weir-attach` reads. It SHALL write nothing there (`a-hosts-attachment-lies-in-flumes-configuration-folder`).

#### Scenario: A scratch configuration home

- **WHEN** the runner's environment names `XDG_CONFIG_HOME` as a folder whose `flume/accounts/acct-1/host.toml` names `drv-a`
- **THEN** the runner reads the drive `drv-a`, and the folder is left as it was

#### Scenario: No XDG_CONFIG_HOME

- **WHEN** the runner's environment names no `XDG_CONFIG_HOME`, and `~/.config/flume/accounts/acct-1/host.toml` names `drv-a`
- **THEN** the runner reads the drive `drv-a`

### Requirement: A launch names the cloud drive its repository's drive names

At each launch the runner SHALL find the drive of its configuration that keeps the launch's repository, and read the drives that the host's attachments name. Where that drive's `cloud_id`, else its link, names a drive that an attachment names, the launch SHALL name `--drive <that id>`; otherwise `--drive local`. It SHALL never name a drive that the launch's own drive does not name (`a-launch-goes-to-the-cloud-drive-its-repositorys-drive-names`; `a-places-drive-is-the-one-its-launch-names`).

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

### Requirement: An end owed to the runner on a place no launch it carries holds counts as taken

At each pass where Flume is not older than the least, whether or not the control plane took its report, the runner SHALL count as taken each end Flume's listing gives pending for `boomdrive` on a place no launch it carries holds, so that such an end never holds the order back. Such a place is Flume's fix of a base place it launched (a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time), or the place of a launch let go or whose lease was refused.

#### Scenario: A tidied fix of a carried bolt

- **WHEN** the runner carries launch `a` at place `P`, and Flume's own fix of `P`, at `F`, bearing no mark, is tidied as `F@<at>` with its landing pending for `boomdrive/ops` and `boomdrive`
- **THEN** the next pass confirms the landing's key of `F@<at>` as `boomdrive` and says nothing, `F@<at>` stays pending for `boomdrive/ops` alone, `a` stays in the report, and the pass after confirms nothing more

#### Scenario: A let-go launch's late landing

- **WHEN** the fake control plane lets go of launch `a` at place `P` while `P` works, and Flume then lands and tidies `P`, holding `P@<at>` for `boomdrive`
- **THEN** the next pass confirms the landing's key of `P@<at>` as `boomdrive`, though the fake control plane refuses that pass's report

#### Scenario: An end on a place no carried launch holds does not hold the order back

- **WHEN** the runner carries launches `a` at `P` and `b` at `Q`, and Flume holds, in this order in the host's feed, the landing of its own fix of `P`, at `F`, then `P`'s landing, then `Q`'s, each pending for `boomdrive`, and the fake control plane takes `a`'s status and leaves `b`'s
- **THEN** one pass confirms `F@<at>`'s landing, then `P@<at>`'s, in that order, and nothing of `Q@<at>`, which stays pending for `boomdrive`

### Requirement: The runner tells the places its launches hold by their place directories

A place SHALL be held by a launch the runner carries where a launch in the report file, in any part's share or in the part's own share after the answer, names it as its place directory, standing or tidied as `<location>@<at>`. A place marked `boomdrive:<id>` SHALL also be held where `<id>` is a launch the pull offers, one in flight, or one another part owns. A place with no mark SHALL be judged by its place directory alone (each-recipient-confirms-its-own-ends).

#### Scenario: A carried launch's ends wait for its control plane

- **WHEN** part `home` carries launch `home/a` at place `P`, Flume holds `P@<at>` with no mark and its landing pending for `boomdrive`, and `home`'s control plane takes no status of `home/a`
- **THEN** no pass of `home`, and no pass of part `away`, whose control plane owns no launch of `home`'s, confirms the landing; and once `home`'s control plane names the status taken, `home`'s pass confirms it

### Requirement: The confirmation of a place no launch holds keeps to Flume's listing and is made again

The runner SHALL confirm only the keys Flume's listing, read again after the send, still gives pending for `boomdrive`, by `flume --json confirm --recipient=boomdrive -- <key>…`, in the order of the host's feed among every end it confirms. A refusal, or a failure to run it, SHALL be said in one line beginning `boomdrive: <label>:` that names the place, and the ends confirmed again later. Where the report file cannot be read, none SHALL be confirmed that pass, and one line SHALL say so.

#### Scenario: A fix's confirmation Flume refuses

- **WHEN** Flume holds Flume's own fix's record `F@<at>` with its landing pending for `boomdrive`, and refuses its confirmation
- **THEN** the pass says one line beginning `boomdrive: home:` that names `F@<at>` and Flume's words; and the next pass, Flume taking it, confirms the landing's key again

### Requirement: The runner confirms as `boomdrive` in feed order only

The runner SHALL read each end's number in the host's feed, `ends[].number`, from `flume --json status`, and SHALL confirm the ends pending for `boomdrive` in the order of those numbers. It SHALL stop at the first end that it may not confirm, and confirm no end after it in the pass, since a confirm moves its position to the key's number. It may confirm an end of a launch whose status its control plane took, or one on a place no launch it carries holds (each-recipient-confirms-its-own-ends).

#### Scenario: An end not yet taken holds back every confirm after it

- **WHEN** the runner carries launches `a` at `P` and `b` at `Q`, Flume holds `P@<at>`'s landing and then `Q@<at>`'s in the host's feed, each pending for `boomdrive` alone, and the fake control plane takes `b`'s status and leaves `a`'s
- **THEN** no pass runs a `flume confirm`, and Flume holds both records pending for `boomdrive`

#### Scenario: Once it is taken, the confirms run on in order

- **WHEN** the same runner's next pass has the fake control plane take `a`'s status too
- **THEN** that pass runs `flume --json confirm --recipient=boomdrive -- <P@<at>'s landing>`, then `flume --json confirm --recipient=boomdrive -- <Q@<at>'s landing>`, Flume holds neither record, and the pass after confirms nothing

### Requirement: Another part's end holds a part's confirms back

An end of a launch that another part carries SHALL hold a part's confirms back. That other part's own pass SHALL confirm the end once its control plane has taken it, and then confirm its own ends after it. No part's pass SHALL wait on another's (no-drive-delays-another-drives-work).

#### Scenario: Two parts' ends in the feed

- **WHEN** part `home` carries `home/a` at `P` and part `away` carries `away/b` at `Q`, Flume holds `P@<at>`'s landing and then `Q@<at>`'s in the host's feed, each pending for `boomdrive`, and each control plane takes its status
- **THEN** `away`'s pass confirms nothing; `home`'s pass then confirms `P@<at>`'s landing and nothing of `Q@<at>`; and `away`'s next pass confirms `Q@<at>`'s landing

### Requirement: An end with no number holds the order back

Where Flume's listing gives an end pending for `boomdrive` with a delivery but no number in the host's feed, the runner SHALL confirm nothing that pass. It SHALL say one line beginning `boomdrive: <label>:` that names the end's key and its place.

#### Scenario: A record whose end names no number

- **WHEN** the runner carries `a` at `P`, whose record `P@<at>` holds its landing pending for `boomdrive`, its status taken, and Flume also holds a record `C@<at>`, no launch's, whose drop is pending for `boomdrive` with a delivery and no number
- **THEN** the pass says one line beginning `boomdrive: home:` that names the drop's key and `C@<at>`, runs no `flume confirm`, and Flume holds `P@<at>` pending for `boomdrive`

### Requirement: A confirmation Flume refuses or cannot run ends the pass's confirms

Where Flume refuses a confirmation, or cannot be run for it, the runner SHALL confirm no end after it in the host's feed that pass. A later pass SHALL confirm the ends again in feed order.

#### Scenario: A refused confirmation before another end

- **WHEN** the runner carries launches `a` at `P` and `b` at `Q`, Flume holds `P@<at>`'s landing and then `Q@<at>`'s in the host's feed, each pending for `boomdrive`, both statuses are taken, and Flume refuses the confirmation of `P@<at>`'s landing
- **THEN** the pass says one line beginning `a:` that names `P@<at>` and Flume's words, and runs no `flume confirm` for `Q@<at>`'s landing; and the next pass, Flume taking it, confirms `P@<at>`'s landing, then `Q@<at>`'s

### Requirement: Every pull's hello names the drive each drive's launches go to

The hello SHALL name each drive of the configuration, by its name, with the drive that a launch in its repositories names at the pull: the drive its `cloud_id`, else its link, names where an attachment of the host, read at the pull, names it, and `local` otherwise. A drive none of whose clones is made SHALL be named too. The hello's reading SHALL say no line of a cloud id that no attachment names (`a-launch-goes-to-the-cloud-drive-its-repositorys-drive-names`).

#### Scenario: Each drive's target

- **WHEN** the drive `home` keeps `agentplot/flume` and says `cloud_id = "drv-a"`, the drive `work` keeps `example/app` and says `cloud_id = "drv-b"`, the drive `garden` keeps no repository whose clone is made and names no `cloud_id`, `acct-1/host.toml` names `drv-a` alone, with no name, and a pass pulls with no offer
- **THEN** the hello names `home` going to `drv-a`, `work` going to `local` and `garden` going to `local`, and the pass says no line naming `drv-b`

#### Scenario: A linked drive's target

- **WHEN** the drive `afterthought` keeps `afterthought/swancloud` and names no `cloud_id`, `acct-1/host.toml` names `drv-b` with the name `Afterthought`, and a pass pulls
- **THEN** the hello names `afterthought` going to `drv-b`

#### Scenario: The hello and the launch agree

- **WHEN** the drive `home` keeps `agentplot/flume` and says `cloud_id = "drv-a"`, `acct-1/host.toml` names `drv-a`, and a pass pulls an offer in `agentplot/flume` and launches it
- **THEN** the hello names `home` going to `drv-a`, and the `flume launch` names `--drive drv-a`

#### Scenario: An attachment made while the runner runs

- **WHEN** the drive `home` keeps `agentplot/flume` and says `cloud_id = "drv-a"`, a pass pulls with no accounts folder, then `acct-1/host.toml` naming `drv-a` is written, and a second pass pulls in the same run
- **THEN** the first hello names `home` going to `local`, and the second names `home` going to `drv-a`
