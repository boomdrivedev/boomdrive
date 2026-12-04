# Proposal

## Why

Since the set took sluice v0.116.3 (boomdrive main #298), a read of sluice's starts no sluice host, and a host process that is not `sluice daemon` ends when it is idle. Flume reads each submission through sluice. So on a runner host where nothing keeps `sluice daemon` running, Flume reads `sluice host answers on no socket`, never sees a submission held, and nothing lands.

The quick start's test `a_change_the_drive_is_given_lands` (`crates/boomdrive/tests/quick_start.rs`) fails this way at main. It passes in 66 seconds with `sluice daemon` running beside it. The family's own hosts are not hit, because their own configuration sets `services.sluice.daemon.enable`. A host that follows the quick start, or takes the set's defaults, stalls.

The accepted decision `the-service-manager-starts-each-resident` already says what holds: where Boomdrive runs, the service manager starts sluice's host. The set does not do it yet.

## What Changes

- **The modules keep sluice's daemon running with the runner.** With `services.boomdrive.enable`, the modules set `services.sluice.daemon.enable` true by default, on nix-darwin and on NixOS, a host's own value winning. sluice's own module then keeps `sluice daemon` running for the user who runs sluice, and says `[daemon] managed = true` in sluice's file. Without the runner, the daemon stays the host's to turn on.
- **Setup loads sluice's daemon as a launchd agent of the login.** On a Mac Nix does not manage, `boomdrive setup` writes `~/Library/LaunchAgents/io.github.agentplot.sluice.plist`, sluice's nix-darwin agent's keys under setup's label, which runs `sluice daemon` from the person's profile once the Nix store is mounted. It loads it before the runner's agent, the same way, and answers it as `sluice_daemon`.
- **The quick start's landing runs the daemon setup's agent runs.** The test `a_change_the_drive_is_given_lands` starts `sluice daemon` by the program line of the plist setup wrote, in the place of launchd, as it starts `flume host`. No person starts a daemon by hand.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `service-modules`: the runner's switch turns on sluice's daemon, a host's own value winning.
- `setup`: setup writes and loads sluice's daemon's agent before the runner's, and its answer names it.
- `quick-start`: the landing runs under sluice's daemon as setup's agent runs it.

## Impact

- `nix/modules/tools.nix`: `services.sluice.daemon.enable` by `lib.mkDefault true` with the runner.
- `nix/tests/tools.nix`, `nix/tests/lib.nix`: the daemon's cases on each platform; the tools' own systems turn sluice's daemon on too, so the runner's activation is still theirs.
- `crates/boomdrive/src/setup.rs`: the daemon's plist and its load; `crates/boomdrive/tests/setup.rs` and `tests/common/stand.rs`: its cases.
- `crates/boomdrive/tests/quick_start.rs`: the landing runs the daemon from setup's plist.
- README's setup and module words, and `CLAUDE.md`'s.
- No protocol, setting or file of sluice's changes. `boomdrive enroll` loads the runner's agent alone, as now.
