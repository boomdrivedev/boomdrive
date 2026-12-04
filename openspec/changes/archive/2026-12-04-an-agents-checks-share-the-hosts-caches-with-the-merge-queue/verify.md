# Verify

The change `an-agents-checks-share-the-hosts-caches-with-the-merge-queue`,
on the branch
`change/an-agents-checks-share-the-hosts-caches-with-the-merge-queue` at
`bd3d8293`, cut from `bolt/an-agents-checks-reuse-the-merge-queues-builds`,
verified on 2026-12-04.

**Verdict: the whole checks pass and the work holds. The change is
archived.**

## The whole checks

`devenv shell -- sluice exec main -- moon run ':#check-static' ':#check-fast'`,
run once, exited 0: 36 tasks completed, 18 of them replayed from the
cache, in 2 m 30 s.

| Project | Tasks | Outcome |
|---|---|---|
| `boomdrive` | format, lint, typecheck, test | pass; 796 tests, 796 passed |
| `boomdrive-control` | format, lint, typecheck, test | pass; 48 tests, 48 passed |
| `boomdrive-crew` | format, lint, typecheck, test | pass; 190 tests, 190 passed |
| `boomdrive-hosted` | format, lint, typecheck, test | pass; 234 tests, 234 passed |
| `nix` | format, lint, typecheck, test, mac-sh | pass; `nix:test` and `nix:mac-sh` replayed a pass of the same inputs, `nix/**/*` among them |
| `site` | install, check, build, test, workflow | pass |
| `models` | typecheck | pass |
| `root` | format, toolchain, specs, changes, commits, releases, install, versions, workflow | pass; `root:specs` 29 passed, 0 failed |

moon warned, without failing a task, that it could not store some
manifests in its shared local cache and could not archive
`boomdrive:test`'s outputs. Those are moon's caches as this host keeps
them today, which this change's modules do not yet configure here.

## OpenSpec

- `openspec instructions apply --change an-agents-checks-share-the-hosts-caches-with-the-merge-queue --json`:
  state `all_done`, each of the eleven tasks done.
- `openspec validate an-agents-checks-share-the-hosts-caches-with-the-merge-queue --strict`:
  `Change 'an-agents-checks-share-the-hosts-caches-with-the-merge-queue' is valid`.

## Tasks

- **1.1** `nix/modules/caches.nix`, imported by `darwin.nix` and
  `nixos.nix`, declares `services.boomdrive.caches.enable`, its default
  `services.boomdrive.enable && services.sluice.enable &&
  services.sluice.package != null`, `dir`, `sccache.package`
  (`pkgs.sccache`) and `sccache.size` (`"20G"`). Two assertions name
  `services.boomdrive.caches.dir`: a `dir` that is not absolute, and a
  socket's path longer than 103 bytes. `darwin.nix` defaults `dir` to
  `<home>/Library/Caches/boomdrive` and `nixos.nix` to
  `<home>/.cache/boomdrive`. `nix/tests/caches.nix`, imported by
  `nix/tests/default.nix`, holds the six cases.
- **1.2** `serversOf` gives `boomdrive-sccache-queue` and
  `boomdrive-sccache-places`. Each program is `mkdir -p "$SCCACHE_DIR"`,
  then the removal of a socket left at `$SCCACHE_SERVER_UDS`, then
  `exec` of the package's `sccache`. Both servers take
  `SCCACHE_START_SERVER=1`, `SCCACHE_NO_DAEMON=1`,
  `SCCACHE_IDLE_TIMEOUT=0` and `SCCACHE_DIR`; each takes its own socket
  and `SCCACHE_LOCAL_RW_MODE`; only the queue's takes
  `SCCACHE_CACHE_SIZE`. On nix-darwin each server is a launchd user
  agent, `/bin/sh -c "/bin/wait4path /nix/store && …"`, `RunAtLoad`,
  `KeepAlive`, `ProcessType` `Interactive`. On NixOS each is a systemd
  user service, wanted by `default.target`, `ConditionUser` the set's
  user, `Restart=always`. The three cases check the program, the
  `SCCACHE_` variables exactly, and each unit's keys.
- **1.3** README's **Installing with nix** names the switch, a host's
  `false` winning, `dir` with its default on each platform, the 103
  bytes, the two servers with their jobs, and which server writes.
- **2.1** With the caches on, `entriesOf` gives sluice's two entries in
  `services.sluice.settings.caches` at normal priority: the compiler
  cache's (`dir` `<dir>/sccache`, `socket` the queue's, `env` the four
  variables) and moon's (`dir` `<home>/.moon/cache/shared`, `env`
  `MOON_CACHE_SHARED_WORKTREE_CACHE=true`, `MOON_CACHE=read-write`). The
  cases compare each whole entry, so an `env` with another key fails.
  `nix/tests/lib.nix` gives the tools' own systems, which the tests
  compare the runner's to, the same entries.
- **2.2** Six assertions, one for each variable, refuse a host's own
  entry whose `env` names the variable. Each message names the variable
  and `services.boomdrive.caches.enable`. The commit that holds the task,
  `9e8c2a20`, carries a `Host-move:` trailer, which
  `git interpret-trailers --parse` reads, with Migration Plan steps 2
  and 3.
- **2.3** `nix/tests/examples/caches.nix` sets `sccache.size = "50G"` and
  one entry of its own, `~/.cargo/registry`. README shows the same text,
  says that sluice's runs, a session's through `sluice exec` among them,
  read and write both entries, says that a host's own entry for those
  variables fails evaluation, and gives the host's move.
- **3.1** `nix/modules/caches.sh` reads the four `boomdrive_caches_*`
  variables. For a `HOME` equal to the set's user's home, it exports
  `MOON_CACHE_SHARED_WORKTREE_CACHE=true` and `MOON_CACHE=read`. Where
  `[ -S ]` finds the places' socket, it also exports `RUSTC_WRAPPER`,
  `SCCACHE_DIR`, `SCCACHE_SERVER_UDS` and `SCCACHE_LOCAL_RW_MODE=READ_ONLY`.
  At its end it unsets the four variables. `linesOf` writes the four
  variables before the file's text, in `environment.extraInit`.
  `nix:mac-sh` takes `nix/modules/*.sh` as input.
- **3.2** `nix/tests/caches.sh` runs the lines by `sh` under `env -i`,
  with a scratch `HOME`, and a socket made by node. It checks each of
  the six variables, and that none of the four
  `boomdrive_caches_*` variables is still set. `nix/check.sh test` runs
  it beside `activate.sh` and `way-in.sh`.
- **3.3** README says that every login of the set's user reads both
  caches and writes neither, that the places' server is used only where
  its socket answers, and that a check through `sluice exec` is
  sluice's run. `CLAUDE.md` gives the two servers, sluice's two entries
  and the login lines, and cites
  `a-places-checks-share-the-hosts-caches-with-the-merge-queue`.
- **4.1** Everything in `caches.nix` that the caches add is under
  `lib.mkIf cfg.enable`, and so are both platforms' jobs. The case *The
  caches off* checks that there are no jobs, none of the set's entries,
  and no `SCCACHE_` or `MOON_CACHE` in `environment.extraInit`.
- **5.1** The strict check above passes.

No task changes sluice's or Flume's files, a `devenv.nix`,
`boomdrive setup`, the protocol or the site. The diff since `185c2b1c`
touches `CLAUDE.md`, `README.md`, `nix/` and the change's folder alone.

## The specs' scenarios

Each scenario of `specs/service-modules/spec.md` is a case of the same
name. The cases in `nix/tests/caches.nix` run on nix-darwin and on NixOS
unless the scenario names a platform. The three cases of the login lines
are in `nix/tests/caches.sh`. Each case passed in the `nix:test` run
replayed above.

| Requirement | Scenarios |
|---|---|
| The runner's switch keeps the host's check caches | The caches kept with the runner; A host that keeps its caches its own; No caches without the runner or sluice |
| The caches' folder is under the set's user's home | The folder on nix-darwin; The folder on NixOS; A folder too deep for a socket |
| The service manager runs the queue's compiler cache server | The queue's server on nix-darwin; The queue's server on NixOS |
| The service manager runs the places' read-only compiler cache server | The places' server |
| Every run of sluice writes the host's check caches | The compiler cache's entry; moon's cache's entry; A host's other caches beside the set's |
| A host's own entry for the set's caches fails evaluation | A host's own compiler cache; A host's own moon cache; The host's own caches with the switch off |
| Every login of the set's user reads the check caches and writes none | The lines in every login; The set's user, its places' server answering; The set's user, no places' server; Another user |
| With the caches off, the set keeps none of them | The caches off |
| The README's example of the caches is a file a case evaluates | The example evaluates |

## Claims

The work rests on the accepted rule
`a-places-checks-share-the-hosts-caches-with-the-merge-queue@f5ff201723ee`.
The design's decision, `the-set-keeps-the-hosts-check-caches@d7519b7e8a58`,
is proposed and waits for the person to accept it in Boom.
