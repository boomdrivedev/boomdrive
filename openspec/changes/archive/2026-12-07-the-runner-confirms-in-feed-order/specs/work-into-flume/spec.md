## RENAMED Requirements

- FROM: `### Requirement: An end owed to the runner on a place no launch it carries holds is confirmed at once`
- TO: `### Requirement: An end owed to the runner on a place no launch it carries holds counts as taken`

## MODIFIED Requirements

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

### Requirement: The confirmation of a place no launch holds keeps to Flume's listing and is made again

The runner SHALL confirm only the keys Flume's listing, read again after the send, still gives pending for `boomdrive`, by `flume --json confirm --recipient=boomdrive -- <key>…`, in the order of the host's feed among every end it confirms. A refusal, or a failure to run it, SHALL be said in one line beginning `boomdrive: <label>:` that names the place, and the ends confirmed again later. Where the report file cannot be read, none SHALL be confirmed that pass, and one line SHALL say so.

#### Scenario: A fix's confirmation Flume refuses

- **WHEN** Flume holds Flume's own fix's record `F@<at>` with its landing pending for `boomdrive`, and refuses its confirmation
- **THEN** the pass says one line beginning `boomdrive: home:` that names `F@<at>` and Flume's words; and the next pass, Flume taking it, confirms the landing's key again

## ADDED Requirements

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
