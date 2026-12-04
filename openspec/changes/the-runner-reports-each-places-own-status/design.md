# Design

## Context

See proposal.md for why.

**What Flume gives.** `flume --json status --repository <container> <place>` prints one line, `{"status":{"places":[<entry>],"host":{…}}}`. `places` holds the place's entry, or the record Flume keeps of it once tidied. `host` is the host's part: `running`, `bound`, `room`, `queue`, `streams`, `pools`, `terminal_kept`, `addresses`, `watch`, `terminals`, `bases`, `configuration`, `sources` and more. Read on this host from Flume 0.41.0, a place's answer was 29 KB, 7 KB of it `places` and 22 KB `host`. Flume 0.4.1's answers in `crates/boomdrive/tests/fixtures/flume-0.4.1/` have the same two members.

**How the runner carries it.** `carry_statuses` in `crates/boomdrive/src/carry.rs` asks Flume for a place's status only where the place's entry in the pass's listing differs from the entry inside the carried status (`carried_entry`), and carries the answer's whole line by `Report::carry`, under the launch's lease, with the time it first read it as it stands and whether the listing held it (`Carried`). Where the entry is unchanged, `relist` carries the held text again, its time kept. The pass's report is its share of `report.json`, or, where the file lost it, the report the pull gives back (`kept.or(pulled.report)`), and the pass saves it where it differs from `saved`, the share as the pass read it.

**Who reads a carried status.** Each reader reads only `status.places`:

- the runner: `carried_entry` and `report::holding` through `facts::entry`;
- crew's implementation: `roles::facts`, and `write.rs`, which writes the text as `places.rec`'s `Status`;
- crew itself: `asks.status_of` and `runner.flume_facts`, from `places.rec`;
- the hosted implementation: `copy::place_status`, from `/status/places/0`, cut to version 7's copy.

The host's part the hello carries is read from the pass's listing (`hello.rs`, `facts::host_part`), never from a carried status.

**What binds this design.** It relies on these accepted claims: `a-release-that-changes-a-kept-field-names-the-hosts-move-in-its-notes`, `the-crew-control-plane-runs-crews-command-after-a-report`, `a-rule-over-every-input-is-one-property-test`, `a-pattern-lives-in-code-that-agents-call`, `logic-is-tested-as-units-and-few-tests-run-the-binary`, `an-example-a-test-checks-is-a-file-of-its-own` and `each-tools-tests-run-under-cargo-nextest`.

It proposes one decision, `the-runners-report-holds-each-places-own-status` (Decision 1). It departs from no accepted claim.

## Goals / Non-Goals

**Goals:**

- Each status the runner's report holds is the place's own, byte for byte as Flume printed its `places`.
- A report held from before the change is cut at its next pass, with no host move and no status read again.

**Non-Goals:**

- Cutting a place's entry. The entry is carried whole, as Flume printed it. The hosted copy is still cut from it by version 7's schema.
- The statuses of unleased places, `unleased.rec`. The runner already carries each as its entry alone, sliced from the listing (`Elsewhere`).
- sluice's entries and previews. They hold no host part.
- crew's words for `places.rec`'s `Status` in its `runner.py`, which name Flume's whole answer. crew reads only `status.places`, so crew works unchanged. The words are crew's to amend.

## Decisions

### 1. The place's own status is Flume's `places` under its own `status`

The status carried of a place is `{"status":{"places":<places>}}`, where `<places>` is the `places` of Flume's `status`, sliced from Flume's line as Flume printed it and never serialised again. The envelope is the runner's, and every byte inside `<places>` is Flume's. Every other member of Flume's `status`, `host` among them, is left out. A text that is not JSON, or whose `status` holds no `places`, is kept as it stands.

The cut is a function of `crates/boomdrive/src/facts.rs`, `facts::own_status(text) -> Option<String>`, beside `host_part` and `raw_places`, which slice Flume's answers the same way through `serde_json`'s `RawValue`. It gives none where it cannot read `status.places`. Its result is its own fixed point: the cut of a cut is the same text. So a status cut once compares equal to the same status cut again, and `Report::carry` keeps its time.

This is the decision proposed to Boom, `the-runners-report-holds-each-places-own-status`: the runner's report holds each place's own status, Flume's `places` as Flume printed them, and no part of the host's.

Not taken:

- **The entry alone**, `<entry>` with no envelope. crew's `flume_facts` reads `status.places`, and the hosted copy reads `/status/places/0`, so both would read no place, and crew would have to change in the same release.
- **Every member of `status` but `host`.** It keeps any host-wide member a later Flume adds beside `host`, and it needs the members' order kept to stay byte for byte. A place's own facts are its entry, which `places` holds.
- **Cutting in crew's implementation alone**, as `places.rec` is written. `report.json` would keep 18 MB, and the hosted implementation would keep reading it. The report is the one owner of what a status holds, and each control plane writes it as it stands.

### 2. Each status carried is cut as it is carried

`carry_statuses` cuts each answer Flume gives before `Report::carry`: the line, without its newline, is carried as `facts::own_status(line)`, or as the line where that gives none. The listing's comparison is unchanged: `carried_entry` reads the entry from `status.places` of either form.

### 3. Each pass cuts its share's statuses first, their times and listings kept

After the pass forms its report, `kept.or(pulled.report)`, and before it answers any want, it cuts each launch's status to the place's own, by `report::own_statuses(&mut Report)` in `crates/boomdrive/src/report.rs`. That replaces each `Carried`'s text alone, and keeps its `at` and `listed`. The cut is taken on the pass's report and not on `saved`, so the pass's first save finds the report changed, writes `report.json`, and sends the report. crew's implementation then writes `places.rec` with each place's own status, in one commit, and runs crew's command after it, as for any report whose places changed (`the-crew-control-plane-runs-crews-command-after-a-report`).

This holds for any share: a `report.json` written before this change, and a share the control plane gives back from its own records, such as crew's `read_back` of a `places.rec` written before it. After a pass, every status the share holds is a fixed point of the cut, so later passes change nothing.

The time is kept because the place's status did not change: only what the runner keeps of it did. Moving it would tell each control plane that every place changed at the upgrade.

Not taken:

- **Cutting only the statuses carried from now on.** A place whose entry no longer changes, such as one over and waiting to be let go, would keep its host part until it leaves the report, and `places.rec` would not shrink.
- **A host move that resets `report.json` and `places.rec`.** It loses each answer that the report holds and the control plane may not, to save a cut that the runner can make itself.
- **Cutting as `report.json` is read.** The share given back by a control plane would keep the host part. The pass's report is the one place where both sources meet.

### 4. No host move

The release changes what `report.json`'s carried `text` holds, not its name or its meaning: it is still Flume's status of the place, and each reader reads the same `status.places` from it. No release reads the host part of a carried status. So the release before reads the new report as it reads its own, and a host moves to this release, or back from it, with no step by hand (`a-release-that-changes-a-kept-field-names-the-hosts-move-in-its-notes`, "a field that the release before no longer reads, dropped"). The commits name no `Host-move:`.

### 5. The cut is proved by one property test, and each scenario by one test

- `facts::own_status` is a rule over every input, so it is one property test in `facts.rs`'s units, by `proptest`, the library `a-pattern-lives-in-code-that-agents-call` names for Rust (`a-rule-over-every-input-is-one-property-test`). It generates `places` and `host` values and the order of the two members, prints Flume's line as `serde_json` prints it compactly, and checks that the cut is `{"status":{"places":` with the printed `places` and `}}`, that the cut of the cut is the cut, and that a text with no `status.places` gives none. `proptest` is a dev-dependency of the `boomdrive` crate, taken in the workspace's `[workspace.dependencies]`; it is the crate's first property test.
- work-into-flume's "The status byte for byte" is `statuses.rs`'s `the_status_byte_for_byte`, over Flume 0.4.1's `status-answer.json` as before, its expected text now the place's own.
- work-into-flume's "A status held with its host part" is a new test in `statuses.rs`, `a_status_held_with_its_host_part`, on the fake Flume: the report file holds a launch's status as `status-answer.json`'s whole line, and the pass's listing holds the place's entry as that status holds it.
- crew-control-plane's "A place's status as Flume gave it" is `write.rs`'s `a_places_status_as_flume_gave_it`, which now gives the report `status-code.json`'s own status.

Not taken: a unit test of `report::own_statuses` beside the scenario test. It would prove what `a_status_held_with_its_host_part` proves (`logic-is-tested-as-units-and-few-tests-run-the-binary`: one test for each behaviour).

## Risks / Trade-offs

- [A later Flume puts a place's own fact outside `status.places`] → The runner would leave it out. Every reader reads `status.places` alone today, and Flume prints a place's facts in its entry. A change of Flume's answer is read at the runner's least version, which names it.
- [The first report after the upgrade rewrites every `Status` of `places.rec`] → It is one commit on the runner's branch, made once, and crew's command runs once after it.
- [`facts::own_status` reads each status at each pass] → Once cut, a status is about 8 KB, and reading 121 of them is about 1 MB of JSON a pass, against 19 MB read today.
