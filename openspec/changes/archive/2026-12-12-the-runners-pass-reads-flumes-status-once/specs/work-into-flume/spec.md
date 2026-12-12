## MODIFIED Requirements

### Requirement: Flume's status of each place is carried as Flume gave it

For each launch with a place whose repository's clone stands, named or drained, the runner SHALL carry the place's own status, on one line, under the launch's lease number: `{"status":{"places":[<entry>,…]}}`, each `<entry>` as Flume printed it in the statuses' listing, the place standing at its location, else each record `<location>@<at>` of it. It SHALL carry it anew, and move its time, only when those entries differ, as JSON, from the ones carried.

#### Scenario: The status byte for byte

- **WHEN** a launched place's entry in the listing changes, and the stub `flume` prints Flume 0.4.1's `status.json` for `status`
- **THEN** the carried status is `{"status":{"places":[`, the place's entry as `status.json` prints it byte for byte, and `]}}`, on one line, with no host part, the same text as the place's own status of Flume's one-place answer `status-answer.json`, its time is the pass's, and no `flume status <place>` is run

#### Scenario: Only the host changed

- **WHEN** a pass's listing differs from the last only in its host part
- **THEN** no `flume status <place>` is run, and the report is unchanged

#### Scenario: Every record of a tidied place

- **WHEN** a listing holds no place standing at `P`, and holds two records of it, `P@<at1>` and `P@<at2>`, among the entries of other places
- **THEN** `P`'s own status holds both records, in the listing's order, each byte for byte as the listing prints it, and no entry of another place

#### Scenario: Hundreds of places in one read

- **WHEN** the runner holds 200 launched places, each in the listing, and between two passes the entry of each changes
- **THEN** the second pass reads Flume's status once, runs no `flume status <place>`, and carries the changed entry of each of the 200 places

### Requirement: A place the listing no longer holds keeps its last status

A place the statuses' listing no longer holds SHALL keep its last carried status, marked as not listed, at each pass, and the runner SHALL ask Flume nothing of it.

#### Scenario: A place tidied

- **WHEN** the listing no longer holds a carried place
- **THEN** its last carried status stands, marked as not listed, and no `flume status <place>` is run, at that pass or any pass after

### Requirement: A place whose repository has no clone is asked of Flume no more

For a launch whose repository's clone does not stand, the runner SHALL carry nothing new of its place, whatever the listing holds of it, and SHALL ask Flume nothing of it. The status last carried SHALL stand as it was.

#### Scenario: A place in a repository with no clone

- **WHEN** the pull gives launch `a`, launched at `P` in `example/old-kit`, the runner has no clone of `example/old-kit`, and `P`'s entry in the listing changes
- **THEN** no `flume status P` is run, and `a`'s carried status is as it was

### Requirement: A place in a repository drained is followed to its end through its clone

Where the configuration drops a repository while a place the runner launched there has not ended, the runner SHALL carry that place's status, as each pull gives its launch, through the repository's clone, which it drains, until the place has ended, as the clones spec has it. No old name of a repository SHALL be matched to a new one: a launch is followed only through the clone of the repository it names.

#### Scenario: A place in a repository drained

- **WHEN** the report holds launch `a` launched at `P` in `example/kit`, the configuration no longer names `example/kit`, its clone stands, the pull still gives `a`, and `P` lands, then is tidied while an end of it is pending
- **THEN** each time, `P`'s entries in the listing are carried, and no `flume status P` is run: first `P` landed, then its record `P@<at>` tidied and landed

### Requirement: The statuses are carried against Flume's listing as it stands once the wants are answered

The statuses' listing SHALL be Flume's listing as it stands once the pull's wants are answered. Where answering them ran a `flume launch` or an act of Flume's, it SHALL be Flume's status as flume host gives it then. Where it ran neither, it SHALL be the pass's listing (record 0027). A command runs no tool, so it SHALL NOT make the listing be read again.

#### Scenario: A place tidied while the pass answers its wants

- **WHEN** a carried place `P` stands live in the pass's listing, as carried, and while the pass launches another offer Flume tidies `P` landed, keeping its record `P@<at>`
- **THEN** Flume's listing is read again after the launch, and that pass carries `P`'s entry in that listing as its status, naming `P@<at>`, tidied and landed

#### Scenario: A quiet pass reads the listing once

- **WHEN** a pass's wants run no `flume` command
- **THEN** it reads Flume's status once, before its pull

#### Scenario: A pass that answers a command reads the listing once

- **WHEN** the runner holds launch `a` at a place Flume stands, and a pull gives the offer `a` and a branch command, and no other want
- **THEN** the command is answered `refused`, naming sluice, and the pass reads Flume's status once, before its pull
