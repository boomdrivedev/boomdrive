# Proposal

## Why

Flume keeps a place's record for each end it still owes a recipient. The runner confirms the ends Flume owes it only for the launches its report holds. Flume owes it ends on other places too, and no one confirms those. afterthought-ops' reading of 2026-12-07 found 19 tidied records on deneb that owed their ends to `boomdrive`, the oldest 60 hours old. Each was Flume's own fix of a bolt the runner launched. A fix takes its base place's recipients, the runner's name among them (a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time), but the runner carries no launch of it. One bolt, `boomdrive/2926`, was still carried while three of its fixes waited. The place of a launch that the control plane let go, or whose lease it refused, has no one to confirm a late end, such as its landing, for the same reason. No control plane takes these ends, so the runner must confirm them itself.

## What Changes

- **The runner confirms at once each end Flume owes it on a place that no launch it carries holds.** At each pass not below the least Flume, whether or not the control plane took its report, the runner confirms, as `boomdrive`, each end that the pass's listing gives pending for `boomdrive` on a place no launch it carries holds. Such a place is Flume's fix of a base place it launched, or the place of a launch let go or whose lease was refused. It confirms only the keys that Flume's listing, read again after the send, still gives pending, with one `flume confirm` for each place, after the launches' confirmations.
- **The runner tells its own places by their place directories.** A place is held by a launch the runner carries where a launch in the report file names it as its place directory. Any part's share counts, as does the part's own share after the answer. The place may stand, or Flume may keep it tidied as `<location>@<at>`. A place that bears the runner's mark is held where the mark names a launch the pull offers, a launch in flight, or a launch another part owns, which that part judges. A fix bears no mark, and none is put on it.
- **The ends of a launch the runner carries still wait for its control plane.** They are confirmed only once the control plane's answer names their status taken (each-recipient-confirms-its-own-ends).
- **A refused or let-go launch's ends are no longer left owed.** Before, the runner confirmed nothing of a launch whose lease was refused or which was let go. Now it confirms the ends of its place as those of any place no launch it carries holds.
- **A confirmation of such a place that Flume refuses or cannot run** is said in one line that names the part, `boomdrive: <label>:`, and is made again at a later pass. Where the report file cannot be read, nothing of such a place is confirmed that pass, and the runner says so in one line.

## Capabilities

### Modified Capabilities

- `work-into-flume`: the runner confirms the ends Flume owes it on places no launch it carries holds, and confirms them at once. A refused or let-go launch's place is one of these.

## Impact

- `crates/boomdrive/src/carry.rs`: the pass's confirmation takes the places that no launch the runner carries holds, and its module doc says so.
- `crates/boomdrive/src/facts.rs`: `of_place`, whether an entry is of a place, standing or as its record.
- `crates/boomdrive/src/flume.rs`: the docs of the runner's recipient and of `confirm`.
- `crates/boomdrive/tests/statuses.rs`, `crates/boomdrive/tests/leases.rs`: the scenarios.
- Hosts: no move by hand. At its first pass, a runner of this release confirms the ends Flume still owes it on places no launch it carries holds. Flume then lets go of each record that it owes to no other recipient.
- Flume, crew and the hosted control plane: no change. A fix keeps its base place's recipients, so `boomdrive/ops` still hears a fix stop. The hello, the report and the runner's protocol carry nothing new.
- Boom: the change relies on each-recipient-confirms-its-own-ends and on a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time. It proposes one decision, `the-runner-confirms-at-once-each-end-owed-to-it-on-a-place-no-launch-it-carries-holds`.

## Touches

```
crates/boomdrive/src/carry.rs
crates/boomdrive/src/facts.rs
crates/boomdrive/src/flume.rs
crates/boomdrive/tests/statuses.rs
crates/boomdrive/tests/leases.rs
openspec/specs/work-into-flume/spec.md
```
