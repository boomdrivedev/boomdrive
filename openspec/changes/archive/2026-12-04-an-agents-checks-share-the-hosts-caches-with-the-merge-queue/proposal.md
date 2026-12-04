# Proposal

## Why

An agent's checks in a new Flume place build and test again what the merge queue already built and tested on the same host. On 2026-12-03, gate runs on deneb took 267 of 505 tasks from moon's cache, and Flume places took 1 of 94 (ops' cache counts, `~/.local/state/boomdrive-ops/gate-cache-2026-12-03.txt`). The other way round is wrong too: a check that an agent runs outside sluice can write the caches that the gate reads, so the gate can replay a result that no run of sluice made.

The accepted rule `a-places-checks-share-the-hosts-caches-with-the-merge-queue@f5ff201723ee` says what holds: on one host, the checks of each place read the moon and compiler caches that the merge queue writes, and write only caches of their own. The set does not do this yet. Each host writes sluice's `[[caches]]` by hand, a client of sluice's compiler cache starts its server detached, and nothing gives a place's checks the queue's caches to read.

## What Changes

- **The set keeps the host's check caches.** A new switch, `services.boomdrive.caches.enable`, is on by default with the runner and sluice's module, a host's `false` winning. With it on, the modules run two sccache servers under the host's service manager, as the runner's user, over one cache folder: the queue's server, which reads and writes the folder, and the places' server, which only reads it. Each server runs in the foreground of its job, and no client starts one.
- **The merge queue's runs write the caches.** The modules add two entries to sluice's `[[caches]]`, through sluice's own module option: the compiler cache, with the queue's server's socket, and moon's cache, with moon's shared worktree cache on and moon's cache mode `read-write`. Every run of sluice, a candidate's or a session's, gets them.
- **An agent's checks read the caches and write none of them.** The modules put lines in every login's environment of the runner's user, which Flume reads each agent's environment from. The lines point rustc's wrapper at the places' read-only server, and turn moon's shared worktree cache on with moon's cache mode `read`. So a check that an agent runs in its place, outside sluice, takes each result whose key the merge queue already made. It writes no entry of either cache, and keeps its own builds in the place's own build folder.
- **A host's own entries for the same caches are refused.** With the switch on, evaluation fails where another entry of sluice's `[[caches]]` sets a variable that the set's entries set, naming the switch that keeps both caches the host's own. A host's other caches merge beside the set's.
- **A host moves by hand.** A host whose own configuration declares sluice's compiler cache or moon's cache drops those entries, or turns the switch off, and stops the compiler cache server that its clients started. The release's notes name this step.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `service-modules`: the modules keep the host's check caches. They run the queue's and the places' compiler cache servers, give sluice's runs the caches to write, give every login of the runner's user the caches to read, and refuse a host's own entry for the same caches.

## Impact

- `nix/modules/caches.nix`, new: the switch and its options, the two servers' environments, sluice's two `[[caches]]` entries, the login lines and the assertions, shared by both platforms.
- `nix/modules/caches.sh`, new: the login lines, which a Mac's `/bin/sh` reads.
- `nix/modules/darwin.nix`, `nix/modules/nixos.nix`: the two servers as launchd user agents and systemd user services, and the login lines in `environment.extraInit`.
- `nix/tests/caches.nix`, new, and `nix/tests/default.nix`: the cases on each platform. `nix/tests/examples/caches.nix`, new: README's example, which a case reads.
- README's install with nix, and `CLAUDE.md`'s description of the modules.
- sccache is the system's own `pkgs.sccache`, a host's package replacing it, and the flake's package set is unchanged. No protocol, no file of sluice's or Flume's own, and no setting of `boomdrive setup` changes. A Mac that `boomdrive setup` sets up gets no shared caches.
- The commit that changes the modules carries the footer `Host-move:` with the host's step.
