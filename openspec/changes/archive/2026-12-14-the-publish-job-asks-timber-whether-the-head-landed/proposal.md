# Proposal

## Why

A landing beside the chain publishes nothing. The job `publish` of
`.github/workflows/publish.yml` reads the head's `Sluice-Tested`
trailer, and with none it ends with nothing done. sluice writes no
`Sluice-Tested` line on a landing beside
(`a-landing-beside-names-its-own-verdict-passed-with-nothing-run@d2c98c8720c9`):
its work was never in a tested combination. crew's #81, e259d0da,
landed beside the queue with no trailer, and crew's release job, which
has the same rule, skipped it (run 49439048057): "e259d0da... has no
Sluice-Tested trailer: no landing of sluice's, so nothing is published".

timber judges whether a head landed. A publish refuses a revision that
the landing seam has not landed, before it reads or offers anything
(`publish-refuses-a-revision-that-has-not-landed@329d2bd44846`). The
seam's sluice profile at v0.16.0, the pin of `flake.lock`, fetches
sluice's log, `refs/sluice/state/<branch>`, from the remote that
`[landing]` names, and answers landed where a landing done moved the
branch over the revision on its first-parent line. A landing beside is
a landing done there: crew's log on origin holds
`{"event":"landed","ids":[81],"to":"e259d0da…","beside":true}`, and
`git rev-list --first-parent 84b0e848..e259d0da` holds e259d0da.

A job that reads a trailer to learn whether sluice landed the head is a
second owner of timber's question, and it reads the wrong fact:
`Sluice-Tested` names a tested tree, not a landing. boomdrive-design's
ruling of 2026-12-15: no job reads the trailer for it, no tool adds a
trailer for it, and no job parses the landing beside's "covered by".
timber-action's push mode turned the trailer read down for the same
reason
(`timber-action-publishes-and-follows-a-push-of-the-default-branch@97fbc40fe1fa`,
proposed, its option 5).

## What Changes

- **The job `publish` runs at each push to `main`, and reads no trailer
  of the head.** The step `landed` goes, and with it the `if` of each
  step after it. timber's publish runs on the pushed commit at each
  push.
- **Where the head did not land, timber's refusal ends the job.** The
  step `publish` already prints timber's JSON answer and ends with
  timber's exit code where the publish fails
  (`absent-refused-and-unreadable-are-three-answers@828b967a760f`), and
  runs no follow. So a push that sluice did not land fails the job in
  timber's words, where before it passed with nothing done.
- **The job `cache` is skipped where timber refused the publish.** Its
  `if` names no status function, so GitHub skips it where its need
  failed, as it already skipped a publish that gave no tag.
- The workflow's comments and `nix/tests/publish.nix` say the same.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `releases`: main's publish job publishes the head of each push, and a
  new requirement has timber judge whether sluice landed it, with no
  trailer read and no step under an `if`; the login runs at each push;
  the cache is called once the publish has passed.

## Impact

- Files: `.github/workflows/publish.yml`, `nix/tests/publish.nix` and
  the spec `releases`.
- A landing beside the chain that changes the flake's or the library's
  paths now makes a version.
- crew's `.github/workflows/release.yml` has the same rule. Its fix is
  crew's, in crew's own place.
- No host takes a step by hand.
