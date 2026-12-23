# Tasks

One agent works these in order. Each comment says its point or names the
claims it rests on (`a-code-comment-says-its-point-or-names-a-claim`).
No commit of the change carries a `Host-move` footer: no host takes a
step by hand.

## 1. timber judges the landing

- [x] 1.1 The job `publish` of `.github/workflows/publish.yml` has no
  step that reads the head's `Sluice-Tested` trailer, and no step of it
  runs under an `if`, so timber's publish runs on the pushed commit at
  each push and refuses a head that sluice did not land. Its comments
  name `publish-refuses-a-revision-that-has-not-landed` and
  `a-landing-beside-names-its-own-verdict-passed-with-nothing-run`, and
  the job `cache`'s comment says it runs once the publish has passed.
  True when `nix/tests/publish.nix` holds the scenarios of the
  requirements `Main's publish job publishes and follows each landing`,
  `timber judges whether sluice landed the head`,
  `The publish caches each release` and `Main's publish job reaches
  GitHub's registry by its own token`, and
  `sluice exec main -- moon run nix:test` passes.
