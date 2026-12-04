# Proposal

## Why

The runner carries Flume's status of each place it launched as `flume --json status --repository <container> <place>`'s whole answer, and that answer holds the host's part, `status.host`: the host's running, room, streams, pools, addresses, terminals, bases and configuration, the same for every place and read by no one from a carried status. crew reads only `status.places` of a place's `Status`, and the hosted control plane only `/status/places/0`. So the host's part is most of the runner's report and of crew's `places.rec`: one host's `places.rec`, read on 2026-12-04, held 121 places, 18.3 MB of host part and 1.0 MB of place facts, written again to crew's state repository at each report whose places changed.

## What Changes

- **The runner's report holds each place's own status.** The status carried of a launch's place is `{"status":{"places":<places>}}`, `<places>` the `status.places` of Flume's answer, byte for byte as Flume printed it. The host's part, and any other member of Flume's `status`, is left out.
- **A host cuts the statuses its report already holds by hand, as it moves to the release.** No code carries the transition: with the runner stopped, the host cuts each status in `<data>/control/report.json` to its `status.places` alone, its time and listing kept, by a jq line that the carry's commit names in its `Host-move:` footer. So that host's `places.rec` shrinks to about 1 MB at the first report after the move.
- **crew's `places.rec` holds each place's own status.** crew's implementation writes the report's status as it stands, so `Status` holds no host part. crew reads it as before: its `status_of` and `flume_facts` read `status.places`.
- What the runner reads from a carried status, a place's entry, is read as before. The hello's host part is read from the pass's listing, as before, never from a carried status.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `work-into-flume`: the status carried of each place is the place's own, Flume's `status.places` as Flume printed it.
- `crew-control-plane`: `places.rec`'s `Status` is the place's own status as the report carries it, with no host part.

## Impact

- `crates/boomdrive/src/facts.rs`: the place's own status of a Flume status, sliced as Flume printed it.
- `crates/boomdrive/src/carry.rs`: the pass carries each status it reads as the place's own.
- `Cargo.toml`, `crates/boomdrive/Cargo.toml`, `Cargo.lock`: `proptest`, a dev-dependency, for the cut's property test.
- `crates/boomdrive/tests/statuses.rs`, `crates/boomdrive-crew/tests/write.rs`: the scenarios of the place's own status.
- Hosts: one move by hand, named by the carry's commit as a `Host-move:` footer: with the runner stopped, cut each status in `<data>/control/report.json` to its `status.places`, its time and listing kept, and keep that file, `answers.rec` and `places.rec` (`a-release-that-changes-a-kept-field-names-the-hosts-move-in-its-notes`). No release reads the host part of a carried status, so the release before reads the new report as it reads its own, and a host that has not moved works as before.
- crew and the hosted control plane: no change. Each reads only `status.places` of a carried status.
- Boom: the change relies on the claims that design.md names, and proposes one decision, `the-runners-report-holds-each-places-own-status`.

## Touches

```
Cargo.toml
Cargo.lock
crates/boomdrive/Cargo.toml
crates/boomdrive/src/facts.rs
crates/boomdrive/src/carry.rs
crates/boomdrive/tests/statuses.rs
crates/boomdrive-crew/tests/write.rs
openspec/specs/work-into-flume/spec.md
openspec/specs/crew-control-plane/spec.md
```
