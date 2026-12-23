# Spec Delta

## ADDED Requirements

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

## MODIFIED Requirements

### Requirement: crew's records are read at one tip of each partition's drive branch

At each pull, for each partition, crew's implementation SHALL read `requests.rec`, `roles.rec`, `asks.rec` and `plan.rec` at one tip of `<label>/main`, from the partition's copy of crew's state, a bare cache of its own, `<data>/control/crew/<owner>/<name>/<label>.git`. A file missing at the tip SHALL hold nothing. It SHALL read every `<label>/runner/*` branch the copy holds, taking its own host's answers and places from the report the runner hands the pull (record 0026).

#### Scenario: A file missing at the tip

- **WHEN** `home/main`'s tip holds `requests.rec` and no `roles.rec`
- **THEN** the pull gives the requests for this host, and offers no role's run

#### Scenario: Two partitions of one state repository

- **WHEN** crew's table names the partitions `home` and `work`, both at `example/state`
- **THEN** `home`'s part reads through `<data>/control/crew/example/state/home.git`, `work`'s through `<data>/control/crew/example/state/work.git`, and neither writes in the other's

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

### Requirement: No try of weir-branch's call to a state repository outlasts its limit

crew's implementation SHALL fetch crew's state, and write its own branch, by a weir-branch that runs each try of its fetch and push to `weir-bounded`'s limit, thirty seconds, stopped with everything it started. A stopped fetch SHALL leave its partition unread, and a stopped write its report unsent, each with weir-branch's words (weir record 0008; record 0042 as amended on 2026-11-11; core.58).

#### Scenario: A state repository that never answers the read

- **WHEN** crew's implementation fetches the state of `home` from a state repository that takes the connection and never answers
- **THEN** the fetch ends within thirty seconds, its grace and a margin, and fails with words ending `git fetch with <url> was still going after 30s, the most a try may take, and was stopped`, naming the state repository's URL

#### Scenario: A state repository that never answers a write

- **WHEN** crew's implementation writes `home/runner/host-a` to a state repository that takes the connection and never answers
- **THEN** the write ends within thirty seconds, its grace and a margin, and fails with words ending `git push with <url> was still going after 30s, the most a try may take, and was stopped`, naming the state repository's URL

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

### Requirement: A crew part's wake by a change of Flume's status keeps a floor of 15 seconds

Each crew part SHALL name 15 seconds as the floor of a pass that a change of Flume's status wakes, `STATUS_WAKE_FLOOR`, since a pass whose report changed pushes to its partition's state repository. A burst of changes SHALL make one pass of the part in each 15 seconds at most (sluice-host-alone-fetches-and-only-when-an-act-asks).

#### Scenario: Crew's floor

- **WHEN** crew's part is open
- **THEN** its floor is 15 seconds, and equals `STATUS_WAKE_FLOOR`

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

### Requirement: repositories.rec names exactly the repositories the partition's drive keeps

`repositories.rec` SHALL open with crew's descriptor of a `Repository`, byte for byte as crew's `runner.py` holds it. It SHALL hold one `Repository` per repository the hello names under the drive whose name is the partition's label, in the hello's order: its address as `Repository`, and the clone's container named with it as `Folder`. It SHALL name no repository of another drive, and none the runner drains (record 0028; record 0032; core.5, core.26).

#### Scenario: A drive's repositories and their folders

- **WHEN** the hello names the drive `home` with `example/crew` at `/data/repositories/example/crew` and `example/kit` at `/data/repositories/example/kit`, and the drive `work` with `example/app` at `/data/repositories/example/app`, and the runner reports for `home` on host `host-a`
- **THEN** `home/runner/host-a`'s `repositories.rec` opens with crew's descriptor of a `Repository`, byte for byte, holds `example/crew` then `example/kit`, each with its folder as its `Folder`, names no `example/app`, and passes `recfix --check`

#### Scenario: A launch in a repository another drive keeps

- **WHEN** the hello names the drive `home` with `example/crew` and the drive `work` with `example/app`, launch 20 of `home` names no `Host` and says `Repo: example/app`, no runner's branch answers it, and the host has room
- **THEN** `home`'s pull claims 20, the next pull of its timer gives the offer `home/20`, its repository `example/app`, and `home/runner/host-a`'s `repositories.rec` names `example/crew` alone

## REMOVED Requirements

### Requirement: No listing of the runner branches outlasts its limit

**Reason**: The part runs no `git ls-remote`: its one fetch brings every runner's branch, and the copy lists them.
**Migration**: None. The fetch has the same limit, by `No try of weir-branch's call to a state repository outlasts its limit`.

### Requirement: A listing stopped at its limit leaves its partition unread

**Reason**: The part runs no `git ls-remote`.
**Migration**: None. A fetch stopped at its limit leaves its partition unread, by `No try of weir-branch's call to a state repository outlasts its limit`.

### Requirement: A listing ended at the stop leaves its partition unread

**Reason**: The part runs no `git ls-remote`.
**Migration**: None. A fetch ended at the stop leaves its partition unread, by `A read or write ended at the stop leaves its partition unread or its report unsent`.

### Requirement: A call to a state repository in flight ends at the runner's stop

**Reason**: Its text and its first scenario are of the listing, which the part no longer runs.
**Migration**: None. `A fetch or a push of crew's state in flight ends at the runner's stop` holds the fetch and the push.
