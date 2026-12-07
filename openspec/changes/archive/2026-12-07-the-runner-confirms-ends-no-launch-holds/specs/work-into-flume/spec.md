## RENAMED Requirements

- FROM: `### Requirement: Only an end owed to the runner, in a status its control plane took, is confirmed`
- TO: `### Requirement: An end of a launch the runner carries is confirmed only in a status its control plane took`

## MODIFIED Requirements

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

## ADDED Requirements

### Requirement: An end owed to the runner on a place no launch it carries holds is confirmed at once

At each pass where Flume is not older than the least, whether or not the control plane took its report, the runner SHALL confirm as `boomdrive` each end Flume's listing gives pending for `boomdrive` on a place no launch it carries holds, since no control plane takes such an end. Such a place is Flume's fix of a base place it launched (a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time), or the place of a launch let go or whose lease was refused.

#### Scenario: A tidied fix of a carried bolt

- **WHEN** the runner carries launch `a` at place `P`, and Flume's own fix of `P`, at `F`, bearing no mark, is tidied as `F@<at>` with its landing pending for `boomdrive/ops` and `boomdrive`
- **THEN** the next pass confirms the landing's key of `F@<at>` as `boomdrive` and says nothing, `F@<at>` stays pending for `boomdrive/ops` alone, `a` stays in the report, and the pass after confirms nothing more

#### Scenario: A let-go launch's late landing

- **WHEN** the fake control plane lets go of launch `a` at place `P` while `P` works, and Flume then lands and tidies `P`, holding `P@<at>` for `boomdrive`
- **THEN** the next pass confirms the landing's key of `P@<at>` as `boomdrive`, though the fake control plane refuses that pass's report

### Requirement: The runner tells the places its launches hold by their place directories

A place SHALL be held by a launch the runner carries where a launch in the report file, in any part's share or in the part's own share after the answer, names it as its place directory, standing or tidied as `<location>@<at>`. A place marked `boomdrive:<id>` SHALL also be held where `<id>` is a launch the pull offers, one in flight, or one another part owns. A place with no mark SHALL be judged by its place directory alone (each-recipient-confirms-its-own-ends).

#### Scenario: A carried launch's ends wait for its control plane

- **WHEN** part `home` carries launch `home/a` at place `P`, Flume holds `P@<at>` with no mark and its landing pending for `boomdrive`, and `home`'s control plane takes no status of `home/a`
- **THEN** no pass of `home`, and no pass of part `away`, whose control plane owns no launch of `home`'s, confirms the landing; and once `home`'s control plane names the status taken, `home`'s pass confirms it

### Requirement: The confirmation of a place no launch holds keeps to Flume's listing and is made again

The runner SHALL confirm only the keys Flume's listing, read again after the send, still gives pending for `boomdrive`, by one `flume --json confirm --recipient=boomdrive -- <key>…` for each place, after the launches', in the listing's order. A refusal, or a failure to run it, SHALL be said in one line beginning `boomdrive: <label>:` that names the place, and the ends confirmed again later. Where the report file cannot be read, none SHALL be confirmed that pass, and one line SHALL say so.

#### Scenario: A fix's confirmation Flume refuses

- **WHEN** Flume holds Flume's own fix's record `F@<at>` with its landing pending for `boomdrive`, and refuses its confirmation
- **THEN** the pass says one line beginning `boomdrive: home:` that names `F@<at>` and Flume's words; and the next pass, Flume taking it, confirms the landing's key again
