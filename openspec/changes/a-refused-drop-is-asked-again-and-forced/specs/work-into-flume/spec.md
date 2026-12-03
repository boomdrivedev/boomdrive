## MODIFIED Requirements

### Requirement: A retry, a land, a drop, a priority and a done are Flume's own commands on the launch's place

The runner SHALL act on the place its report holds for the act's launch, passing `--force` only to a drop that it asks again after Flume refused it as its agent not quiet:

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

## ADDED Requirements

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
