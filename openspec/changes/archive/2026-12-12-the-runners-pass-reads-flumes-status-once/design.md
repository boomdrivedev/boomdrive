# Design

## Context

See proposal.md for why.

**How a pass carries statuses today.** `carry_statuses` in `crates/boomdrive/src/carry.rs` walks the offers the pull gives. For each launch with a place whose repository's clone stands, named or drained, it compares the place's entry in the statuses' listing (`facts::entry`: the place standing at its location, else its latest record `<location>@<at>`) with the same entry of the status carried (`carried_entry`). Where they are equal, `relist` keeps the status and its time. Otherwise, and at every pass where the listing holds no entry of the place, it runs `Flume::status_of(Some(container), place)`: one `flume --json status --repository <container> <place>` process, which asks flume host on its socket. It carries `facts::own_status` of the answer. A refusal relists the held status as not listed, and a run that fails says a line. The statuses' listing is the pass's one read of flume host: the runner's subscription's latest document, or `boomdrive run --once`'s one `{"ask":"status"}`, read again once the wants ran a Flume command (`crates/boomdrive/src/flume_host.rs`).

**What Flume answers.** flume host answers both asks by one function of Flume's core, `Engine::status` (`crates/flume-core/src/status.rs` in Flume). With no place, it reads every document of Flume's store, the records of tidied places among them, and builds each entry by `place_status_read`. With a place, it reads `documents_of(place)`: the document of the place standing at that location alone, else each tidied document kept for that location, in the store's order. It builds each entry by the same function, beside the same merge-queue reads. `--repository` changes no part of the answer for a place named by its location: Flume reads it only to find a place named without a `/`, and with `--binding`. So the entries of `flume --json status <place>` are the entries of the listing that are of that place. Flume 0.4.1's own answers show it: the entry of `status-answer.json`, the one-place answer for `fix--tabs`, is byte for byte the entry of `status.json` marked `boomdrive:scratch/4`.

**What binds this design.** It relies on these accepted claims:

- `flume-host-serves-status-and-its-subscription-on-its-socket`: flume host serves status, and a subscription to it, on its socket, and a status read is the same answer whoever asks.
- `reads-go-through-the-resident` and `one-read-in-flight`: each read of Flume's state goes to flume host, and many triggers of one read make one read.
- `no-drive-delays-another-drives-work`: a slow pass delays each drive's launches, acts and reports that the part carries.
- `the-runners-report-holds-each-places-own-status`: the carried status is `{"status":{"places":<places>}}`, with no host part. This design gives it a new version (Decision 1).
- `a-rule-over-every-input-is-one-property-test`, `logic-is-tested-as-units-and-few-tests-run-the-binary`, `each-tools-tests-run-under-cargo-nextest` and `a-code-comment-says-its-point-or-names-a-claim`, for its tests and comments.

The brief cites `the-runner-hears-flume-host-by-one-subscription`. No version of it is accepted now: `the-cloud-learns-flumes-status-from-flumes-store` superseded it, because a host of the set runs no runner (`a-host-has-no-runner`). The runner that crew's flake takes (`boomdrives-flake-builds-the-runner-for-crews-flake`) still holds that subscription, as `running`'s requirement "The runner hears Flume's status from flume host" says. This design relies on that requirement. Its words, "Each pass SHALL read its status from that document, and run no `flume --json status`", already forbid the pass's ask of each place, and this change makes the pass meet them.

It proposes one decision, `the-runners-pass-carries-each-places-status-from-its-one-listing` (Decisions 1 to 3), and a new version of `the-runners-report-holds-each-places-own-status` caused by it (Decision 1). It departs from no accepted claim.

## Goals / Non-Goals

**Goals:**

- A pass runs no Flume process and makes no ask of flume host for each place it reports: every carried status comes from the statuses' listing the pass already read.
- Each carried status holds the entries Flume's one-place answer holds, each as Flume printed it, so each reader reads `status.places` as before.
- A host moves to the release with no step by hand, and no held status is carried anew at the upgrade.

**Non-Goals:**

- An act or a confirm on a place the pass's listing does not hold. It still reads `flume --json status <place>` first, once for each such act, and Flume's refusal is its answer (work-into-flume, "An act on a place Flume does not stand costs the reading of Flume's refusal").
- sluice's entries. `carry_entries` runs `sluice status <id>` for each launch whose submission is not final, and stops once it is. Its cost is bounded by the live submissions, not by the report.
- The unleased places, which `Elsewhere` already carries from the listing, and the hello, whose host part is read from the listing.
- How often a pass runs, the subscription and `--once`'s asks. Each stays as `running` has it.

## Decisions

### 1. Each place's own status is cut from the statuses' listing

The status carried of a launch's place is `{"status":{"places":[<entry>,…]}}`. Each `<entry>` is one entry of the statuses' listing, sliced from its text as Flume printed it, never serialised again. The entries are those of the place: the entry whose `place` is the place's location, alone, where one stands; else each record `<location>@<at>` of it, in the listing's order (`facts::of_place`). These are the documents Flume's `documents_of` reads for a one-place ask, in the same order. The envelope, the brackets and the commas between entries are the runner's. Every byte of each entry is Flume's.

The cut is one function of `crates/boomdrive/src/facts.rs`, `facts::own_status_in(entries: &[(Value, String)], location: &str) -> Option<String>`, over the listing's entries as `facts::raw_places` slices them. It gives none where the listing holds no entry of the place. Its result is a fixed point of `facts::own_status`, so a status cut from the listing reads the same through every reader of a carried status.

This is the decision proposed to Boom, `the-runners-pass-carries-each-places-status-from-its-one-listing`. It changes what `the-runners-report-holds-each-places-own-status` says of `<places>`: before, every byte of `<places>` was Flume's, as `status.places` of a one-place answer; now each entry's bytes are Flume's, and the runner writes the array around them. A new version of that claim says so, with this decision as its cause.

Not taken:

- **One ask of flume host's socket for each place**, `{"ask":"status","place":<location>}`. It starts no process, but it is one connection and one read of Flume's store for each entry, hundreds at each pass.
- **One ask that names every place.** flume host's ask names one place or none, and none is the listing the pass already holds.
- **The listing's one entry for the place**, `facts::entry`'s pick of the standing place or its latest record. For a place with two records it carries less than Flume's one-place answer, and a reader would lose the older record's pending ends.

### 2. A status is carried anew only where its entries change, as JSON

The pass compares the place's entries in the listing, read as JSON, with `status.places` of the status carried, read as JSON. Where they are equal, `relist` keeps the held text and its time, as it does today. Where they differ, the pass carries the cut, with the pass's time.

Not taken:

- **A comparison of bytes.** The status held by an earlier release is the print of `flume status <place>`, which serialises Flume's answer again. Its members can come in another order than flume host's document gives them. A byte comparison would carry every place anew at the upgrade, and tell each control plane that every place changed.
- **A comparison of the one entry `facts::entry` picks**, as today. It misses a change to an older record of a tidied place, such as an end confirmed.

### 3. A place the listing does not hold keeps its last status, and Flume is asked nothing

Where the listing holds no entry of a carried place, `relist` keeps its last status, marked not listed, at each pass. No Flume process runs and no ask is made. Flume answers a one-place ask from the same store the listing reads, so it refuses exactly where the listing holds no entry. A place that appears in Flume's store after the listing was read is in the next document of the subscription, which wakes the part, so its status is carried at the next pass.

The line `<id>: Flume's status of <place> could not be read: <why>` goes with the ask. A listing that cannot be read is said by the pass's own line, as today, and carries no status.

Not taken:

- **One ask for each such place at each pass**, as today. It is the cost the brief removes: most of a long report's places are tidied and gone.
- **One ask for each such place, once.** It still asks once for each place that leaves the listing, and the answer is a refusal Flume's store already gives.

### 4. Flume's one-place status names no repository

With the carry gone, only `hands::act` reads a one-place status, before an act or a confirm on a place the pass's listing does not hold, and it names no repository. `Flume::status_of` takes the place alone. `Cli::status_of` runs `flume --json status <place>`, and `flume_host::Resident` passes it on. The fake Flume's call is `Call::StatusOf(<place>)`.

Not taken: **keeping `container_dir: Option<&Path>`.** Every caller would pass `None`, and the trait would name a form of the command that nothing runs.

### 5. The listing's entries are read once a pass

The pass keeps the text of the statuses' listing beside its parsed value: the text of the status reply it read last, `Ok(Reply::Given(text))`. `carry_statuses` reads its entries once, `facts::raw_places(text)`, and cuts each launch's place from them by `facts::own_status_in`. A listing that is unread gives no entries and no status is carried, as today.

The cut scans the entries for each launch, by the rule `facts::of_place` holds. A report of a few hundred launches over a listing of a few hundred places is a scan in memory, short beside the one process start it replaces for each launch.

Not taken: **a map of the entries by location**, built once. It needs a second reading of `<location>@<at>` beside `facts::of_place`, and the rule must have one owner.

### 6. The cut is one property test, and each scenario one test

- `facts::own_status_in` is a rule over every listing, so it is one property test in `facts.rs`'s units, `a_places_own_status_in_the_listing`, by `proptest`, with `a_value()` for each entry's other members. It generates entries at a few locations, standing places and records `<location>@<at>`, in any order, and prints the listing as `serde_json` prints it compactly. It checks that the cut of a location holds the standing entry alone where one stands, else every record of the location in the listing's order, each sliced as printed; that it holds no entry of another location; that `own_status` of the cut is the cut; and that a location with no entry gives none. It proves work-into-flume's "Every record of a tidied place".
- `statuses.rs`'s scenarios run the pass over the stub `flume` and the fake Flume, the seam tier. "The status byte for byte" is `the_status_byte_for_byte`, its expected text unchanged: `own_status` of `status-answer.json` equals the cut from `status.json`, byte for byte. "Hundreds of places in one read" is a new test, `hundreds_of_places_in_one_read`.
- `pass.rs`'s crew test needs the listing after its launch to hold the launched place. The stub `flume` gains an answer for `status` that it gives once it has run a `launch`.

## Risks / Trade-offs

- [A later Flume answers a one-place ask with entries the listing does not hold, or prints them otherwise] → Today both come from one function of Flume's core. The runner reads Flume at its least version, and a change of Flume's answer is a change read there.
- [A place launched after the subscription's latest document is carried one pass late] → The part's next pass is due as soon as flume host sends the next document, so the delay is one short pass, as the brief allows.
- [A held status from an earlier release has other bytes than the cut] → It is relisted while its entries are equal as JSON, and replaced by the cut at the first change of its place.
- [A cut scans the listing for each launch] → The scan is in memory. The listing is the document the pass already parsed, read once more for its slices.

## Migration Plan

No host move. `report.json` keeps its form, and each held status compares equal, as JSON, to the place's entries in the listing, so the first pass after the upgrade carries no status anew. A rollback to the release before reads the report as its own: each status is `{"status":{"places":[…]}}`, which it reads by `status.places`.
