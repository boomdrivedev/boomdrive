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

**What binds this design.** It relies on these accepted claims: `a-release-that-changes-a-kept-field-names-the-hosts-move-in-its-notes`, `the-crew-control-plane-runs-crews-command-after-a-report`, `a-rule-over-every-input-is-one-property-test`, `a-pattern-lives-in-code-that-agents-call`, `logic-is-tested-as-units-and-few-tests-run-the-binary`, `an-example-a-test-checks-is-a-file-of-its-own` and `each-tools-tests-run-under-cargo-nextest`. It follows the principle of `what-boomdrive-delivers` that no code carries a transition: where data must move from one shape to the next, an agent moves it by hand, in a step that the change names.

It proposes one decision, `the-runners-report-holds-each-places-own-status` (Decision 1). It departs from no accepted claim.

## Goals / Non-Goals

**Goals:**

- Each status the runner's report holds is the place's own, byte for byte as Flume printed its `places`.
- A report held from before the change is cut once, by hand, as the host moves to the release, with no status read again.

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

### 3. A host cuts the statuses it holds by hand, as it moves

No code cuts a status that `report.json` already holds, or that a control plane gives back for a share the report file lost: such code would exist only to carry the transition from the release before, and no code carries a transition (`what-boomdrive-delivers`). Only a status read from now on is cut in code, by Decision 2.

The commit that changes the carry names one `Host-move:` footer, so the release's notes give the step (`a-release-that-changes-a-kept-field-names-the-hosts-move-in-its-notes`). With the runner stopped, the host cuts each status in `<data>/control/report.json` to its `status.places` alone, its time and listing kept, and keeps that file, and `answers.rec` and `places.rec` on each `<label>/runner/<host>` branch. The footer gives the cut as one jq line:

```sh
jq '.launches[].status |= (if . == null then . else .text |= ((try (fromjson | .status.places) catch null) as $p | if $p == null then . else {status: {places: $p}} | tojson end) end)' <data>/control/report.json > <data>/control/report.json.cut && mv <data>/control/report.json.cut <data>/control/report.json
```

A status that is not JSON, or whose `status` holds no `places`, stands as it is, as Decision 1 keeps it. A status already cut is cut to itself. The time is kept because the place's status did not change: only what the runner keeps of it did. Moving it would tell each control plane that every place changed at the upgrade.

Once the runner starts, its first pass reads the cut share, and the report it sends holds each place's own status. crew's implementation then writes `places.rec` with each place's own status, in one commit, and runs crew's command after it, as for any report whose places changed (`the-crew-control-plane-runs-crews-command-after-a-report`).

The release changes what `report.json`'s carried `text` holds, not its name or its meaning: it is still Flume's status of the place, and each reader reads the same `status.places` from it. No release reads the host part of a carried status, so the release before reads the new report as it reads its own, and a host that has not made the move runs this release with its held statuses whole until their places' entries change.

Not taken:

- **A cut in each pass of the statuses its share holds.** It is code whose only work is the transition from the release before.
- **A host move that resets `report.json` and `places.rec`.** It loses each answer that the report holds and the control plane may not, to save a cut that the host can make in place.
- **No move at all.** A place whose entry no longer changes, such as one over and waiting to be let go, would keep its host part until it leaves the report, and `places.rec` would not shrink.

### 4. The cut is proved by one property test, and each scenario by one test

- `facts::own_status` is a rule over every input, so it is one property test in `facts.rs`'s units, by `proptest`, the library `a-pattern-lives-in-code-that-agents-call` names for Rust (`a-rule-over-every-input-is-one-property-test`). It generates `places` and `host` values and the order of the two members, prints Flume's line as `serde_json` prints it compactly, and checks that the cut is `{"status":{"places":` with the printed `places` and `}}`, that the cut of the cut is the cut, and that a text with no `status.places` gives none. `proptest` is a dev-dependency of the `boomdrive` crate, taken in the workspace's `[workspace.dependencies]`; it is the crate's first property test.
- work-into-flume's "The status byte for byte" is `statuses.rs`'s `the_status_byte_for_byte`, over Flume 0.4.1's `status-answer.json` as before, its expected text now the place's own.
- crew-control-plane's "A place's status as Flume gave it" is `write.rs`'s `a_places_status_as_flume_gave_it`, which now gives the report `status-code.json`'s own status.

## Risks / Trade-offs

- [A later Flume puts a place's own fact outside `status.places`] → The runner would leave it out. Every reader reads `status.places` alone today, and Flume prints a place's facts in its entry. A change of Flume's answer is read at the runner's least version, which names it.
- [The first report after the host's move rewrites every `Status` of `places.rec`] → It is one commit on the runner's branch, made once, and crew's command runs once after it.
- [A host skips the move] → Its held statuses keep the host part until their places' entries change or their launches leave the report. Every reader reads `status.places` of either form, so the runner and each control plane work as before.
- [`facts::own_status` reads each status at each pass] → Once cut, a status is about 8 KB, and reading 121 of them is about 1 MB of JSON a pass, against 19 MB read today.
