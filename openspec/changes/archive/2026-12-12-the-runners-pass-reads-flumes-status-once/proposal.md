# Proposal

## Why

A control pass carries Flume's status of each place its launches hold, and asks Flume for it one place at a time: one `flume --json status --repository <container> <place>` for each report entry whose place's listing entry changed, and one for each entry whose place the listing no longer holds, at every pass. Each ask starts a `flume` process, which asks flume host again. A report holds hundreds of entries, most of them places long tidied, so a pass runs hundreds of processes and takes seconds. Each launch, act and landing of the part waits that long for the next pass (`no-drive-delays-another-drives-work`). The pass already holds every place's entry: the listing it reads from flume host's one subscription, which Flume answers from the same read of its store as a one-place ask (`flume-host-serves-status-and-its-subscription-on-its-socket`).

## What Changes

- **A pass reads every place's status from its one listing.** The status carried of a launch's place is cut from the statuses' listing: `{"status":{"places":[<entry>,…]}}`, each `<entry>` the place's entry as Flume printed it in the listing, the place standing at its location, else each record Flume keeps of it tidied, `<location>@<at>`. These are the entries `flume --json status <place>` answers with. The pass runs no `flume status <place>`.
- **A status is carried anew only where the place's entries change.** The pass compares the place's entries in the listing, as JSON, with `status.places` of the status carried, and carries the cut, with its time moved, only where they differ.
- **A place the listing no longer holds keeps its last status, and Flume is asked nothing.** Its last status stands, marked not listed, at each pass. Flume answers a one-place ask from the same store the listing reads, so the ask would be refused.
- **Flume's one-place status names no repository.** The runner asks it only before an act or a confirm on a place the pass's listing does not hold, by its location alone, as `flume --json status <place>`. The runner's `Flume::status_of` takes the place alone.
- No other carry changes: the listing is read as before, once before the pull and again once the wants ran a Flume command, and sluice's entries, previews and unleased places are carried as before.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `work-into-flume`: each place's status is cut from the statuses' listing, with no ask of Flume for each place; a place the listing no longer holds keeps its last status with no ask; a place in a repository with no clone carries nothing new; a place in a drained repository is followed through the listing.

`running`'s "The runner hears Flume's status from flume host" already holds that each pass reads its status from flume host's document and runs no `flume --json status`. The pass's ask of each place broke it; this change makes the pass meet it, and changes none of its words.

## Impact

- `crates/boomdrive/src/facts.rs`: the place's own status cut from a listing's text, sliced as Flume printed each entry.
- `crates/boomdrive/src/carry.rs`: `carry_statuses` reads the listing's entries once a pass and cuts each place's status from them; the pass keeps the listing's text beside its parsed value.
- `crates/boomdrive/src/flume.rs`, `crates/boomdrive/src/flume_host.rs`, `crates/boomdrive/src/hands.rs`: `Flume::status_of` takes the place alone.
- Tests: `crates/boomdrive/src/facts.rs`'s units and `crates/boomdrive/tests/statuses.rs` hold the scenarios; `crates/boomdrive/tests/fakes/mod.rs`, `flume.rs`, `acts.rs`, `confirms.rs`, `leases.rs`, `once.rs` and `pass.rs` follow the trait.
- Hosts: no move. `report.json` keeps its form, `{"status":{"places":[…]}}`, and each held status compares equal, as JSON, to the entries the listing holds, so no status is carried anew at the upgrade.
- crew and the hosted control plane: no change. Each reads `status.places` of a carried status, as before.
- Boom: the change relies on the claims that design.md names, proposes one decision, `the-runners-pass-carries-each-places-status-from-its-one-listing`, and amends `the-runners-report-holds-each-places-own-status` for it.

## Touches

```
crates/boomdrive/src/facts.rs
crates/boomdrive/src/carry.rs
crates/boomdrive/src/flume.rs
crates/boomdrive/src/flume_host.rs
crates/boomdrive/src/hands.rs
crates/boomdrive/tests/fakes/mod.rs
crates/boomdrive/tests/statuses.rs
crates/boomdrive/tests/pass.rs
crates/boomdrive/tests/flume.rs
crates/boomdrive/tests/acts.rs
crates/boomdrive/tests/confirms.rs
crates/boomdrive/tests/leases.rs
crates/boomdrive/tests/once.rs
openspec/specs/work-into-flume/spec.md
```
