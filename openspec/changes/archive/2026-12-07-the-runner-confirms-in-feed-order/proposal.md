# Proposal

## Why

From flume v0.46.0, Flume keeps each recipient's position in the host's one feed. A confirm of a key moves the recipient's position to that key's number, and so delivers every earlier end owed to the recipient (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it). Boomdrive's runner confirms as `boomdrive` launch by launch and place by place, not in the feed's order. Beside flume 0.46.0, a confirm of a later end whose status the control plane took also delivers an earlier end whose status it has not taken, and Flume can then drop that end before the control plane holds it. The place fix--main--the-set-takes-flume-v0-46-0 found this, and design ruled on it: the runner confirms in feed order only.

## What Changes

- **The runner confirms as `boomdrive` in feed order only.** It reads each end's number in the host's feed, `ends[].number`, from `flume status`. It confirms the ends Flume owes it in the order of those numbers, up to the first end that it may not confirm, and confirms no end after that one in the pass. One `flume confirm` goes for each run of consecutive keys of one launch or one place.
- **An end the runner may confirm** is an end of a launch whose status its control plane has taken, as before, or an end on a place that no launch it carries holds. The second kind counts as taken, as before (the-runner-confirms-at-once-each-end-owed-to-it-on-a-place-no-launch-it-carries-holds). Such an end never holds the order back.
- **Another part's end holds a part's confirms back.** An end of a launch that another part carries stops this part's confirms. That part's own pass confirms the end once its control plane has taken it, and then confirms its own ends after it. No part's pass waits on another's.
- **An end that names no number holds the order back.** Where Flume's listing gives an end owed to `boomdrive` with a delivery but no number, the pass confirms nothing, and one line names the end.
- **A refused confirmation ends the pass's confirms.** Where Flume refuses a confirmation, or cannot be run for it, the pass confirms no end after it. A later pass makes the confirmation again.
- **The runner's least Flume rises to 0.46.0.** It is the first Flume that numbers each end in the host's feed. The runner checks it, and `nix/least-versions.nix` names it.

Design chose this over making the runner a reader with storage of its own. Flume keeps every delivery for such a reader with no end, and the runner would keep a position of its own. Confirming in order keeps Flume letting go.

## Capabilities

### Modified Capabilities

- `work-into-flume`: the runner confirms the ends Flume owes it in the order of the host's feed only. Its least Flume is 0.46.0.

## Impact

- `crates/boomdrive/src/carry.rs`: the pass's confirmation walks Flume's listing in feed order and stops at the first end it may not confirm. The module doc says so.
- `crates/boomdrive/src/facts.rs`: `feed`, each end owed to a recipient across the listing's places, by its number.
- `crates/boomdrive/src/flume.rs`: `LEAST` is 0.46.0, and the docs of the runner's recipient, of `LEAST` and of `confirm` say so. `crates/boomdrive/src/flume_host.rs` names the least Flume in its docs.
- `nix/least-versions.nix`: flume's least version is 0.46.0. nix:test holds the least version to be no newer than the set's flume. So this change lands only after the set takes flume v0.46.0 (fix--main--the-set-takes-flume-v0-46-0), or with it.
- `crates/boomdrive/tests/fakes/mod.rs`: the fake Flume numbers each end it adds in the host's feed. A confirm of a numbered key moves the recipient's position, as Flume 0.46.0 does.
- `crates/boomdrive/tests/statuses.rs`, `flume_host.rs`, `offers.rs`: the scenarios and the least.
- Hosts: no move by hand. A host that runs the runner takes this release with flume 0.46.0 or later. With an older flume, the runner launches nothing and confirms nothing.
- Flume, crew and the hosted control plane: no change. The hello, the report and the runner's protocol carry nothing new.
- A place that bears the mark of a launch id that no part of the runner owns, such as one of a part that the configuration no longer names, is judged as before: as another part's. No pass confirms its ends, so they now hold back every later confirm of the runner's. Before this change, they held back nothing. The runner reads no id, so it cannot tell such a place from another part's.
- Boom: the change relies on each-recipient-confirms-its-own-ends and on the-runner-confirms-at-once-each-end-owed-to-it-on-a-place-no-launch-it-carries-holds. It proposes one decision, `the-runner-confirms-as-boomdrive-in-feed-order-only`.

## Touches

```
crates/boomdrive/src/carry.rs
crates/boomdrive/src/facts.rs
crates/boomdrive/src/flume.rs
crates/boomdrive/src/flume_host.rs
crates/boomdrive/tests/fakes/mod.rs
crates/boomdrive/tests/statuses.rs
crates/boomdrive/tests/flume_host.rs
crates/boomdrive/tests/offers.rs
nix/least-versions.nix
openspec/specs/work-into-flume/spec.md
```
