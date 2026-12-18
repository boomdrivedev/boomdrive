# Verify

The verify stage of `the-set-writes-flumes-inbox-and-sources-for-each-drive`, on `change/the-set-writes-flumes-inbox-and-sources-for-each-drive` at `52cb415b`, against `bolt/the-set-names-each-drive-whose-sources-its-host-runs` at `aa702392`, on 2026-12-18.

**Verdict: archived.** The gate's checks pass on this head, `4a7cf340`, by `sluice exec main` at 03:46. OpenSpec's checks pass, and the work meets every requirement and scenario of the change's specs.

## The checks

### `sluice exec main`, 03:46

ops answered the first run's failure and asked for `sluice exec main` on this head, unchanged, once the host's collection had ended. No collection was running then.

- 37 tasks completed (31 cached), and `passed: 35 tasks (31 replayed)`.
- `nix:set-lists` passed in 27s and wrote `dist/set-aarch64-darwin`, `dist/set-aarch64-linux` and `dist/set-x86_64-linux`.

### `sluice exec bolt/the-set-names-each-drive-whose-sources-its-host-runs`, 03:31

The first run, at `52cb415b`, ran with no command and started at 03:30–03:31 local time:

- 36 tasks completed (28 cached) and 1 failed. sluice then ran again the 4 tasks it had replayed with no recorded result, `boomdrive:format`, `boomdrive:lint`, `nix:format` and `nix:lint`, and all 4 passed.
- Failed: `nix:set-lists`. Its standard error, as moon kept it in `.moon/cache/states/nix/set-lists/stderr.log`:

  ```
  error:
         … while calling the 'concatStringsSep' builtin
           at «github:NixOS/nixpkgs/1d060086d60cb76a40cf37109f979d88a5bd6396?…»/lib/strings.nix:124:31:
         … while calling the 'map' builtin
           at «github:NixOS/nixpkgs/1d060086d60cb76a40cf37109f979d88a5bd6396?…»/lib/strings.nix:124:46:
         (stack trace truncated; use '--show-trace' to show the full, detailed trace)

         error: store path '/nix/store/sa7qal8r37n38nx8748jpjjfg53sq30l-minimal-bootstrap-compiler-test-builder.drv' does not exist
  ```

- Passed, among the rest: `boomdrive:count`, `boomdrive:typecheck`, `nix:typecheck`, `root:format`, `root:licenses`, `root:commits`, and the format, lint and type check of every other project the head touched.

### Why `nix:set-lists` failed

The host's own job `org.nixos.housekeeping`, a LaunchDaemon that starts at 03:30, runs `nix-collect-garbage --delete-older-than 14d` twice: once as the user (`user-generations`) and once as root (`nix-gc`). The set-lists evaluation started at 03:31. `/var/log/housekeeping.log` line 2121951 holds `deleting '/nix/store/sa7qal8r37n38nx8748jpjjfg53sq30l-minimal-bootstrap-compiler-test-builder.drv'`, the path the evaluation names as missing. The store still holds `wl6bvldch5m2g8gi99pp3in52pq6nyy4-minimal-bootstrap-compiler-test.drv`, written at 03:31. That derivation references the deleted one, `nix path-info` reads it as not valid, and its `.drv.lock` sits beside it. The evaluation wrote the derivation and then lost its input to the collection.

The change has no part in this:

- The failing derivation belongs to the `x86_64-linux` stdenv bootstrap of the flake's `nixpkgs`, at `1d060086`. The change leaves that node of `flake.lock` unchanged. It moves only `flume` and `rex`, and both follow `nixpkgs`.
- The bolt's own landings pass `nix:set-lists` on the same `nixpkgs`.
- `nix:typecheck` evaluates every package of every system, and it passed in the same run.

No step of the apply stage fixes this. ops confirmed this reading and asked for the run again. The question of whether the 03:30 collection should run while the gates evaluate the flake has gone to design.

## OpenSpec

- `openspec validate the-set-writes-flumes-inbox-and-sources-for-each-drive --strict`: `Change 'the-set-writes-flumes-inbox-and-sources-for-each-drive' is valid`.
- `openspec instructions apply --change the-set-writes-flumes-inbox-and-sources-for-each-drive --json`: `state` is `all_done`, with 16 of 16 tasks complete.
- moon's last runs in this place: `nix:test` passed at 03:15, on the tree committed as `e5167bd6` at 03:16. The tasks' tick at 03:17 changes no input of it. `nix:mac-sh` passed at 03:01, and `root:changes` at 03:16. The crate's tests that tasks 2.1–2.3 name are not moon tasks and are no part of the gate. This stage did not run them: its caller said to run no wider suite.

## The specs against the work

### service-modules

| Requirement | Met by |
|---|---|
| Where the modules tick a drive's millpond, Flume's configuration names the inbox and those drives | `nix/modules/millpond.nix` sets `services.flume.settings.host.inbox = lib.mkDefault "millpond"` and `sources = lib.mkDefault drives` where `config.services.flume.enable && cfg.millpond.file != null`. The file is non-null only where millpond writes its configuration and `drives` names a drive. The cases "The inbox and sources with the set's switch", "… without the set's switch" and "flume host finds the set's millpond" in `nix/tests/millpond.nix` run on nix-darwin and on NixOS. |
| A host that ticks no drive's millpond gets neither key | The same condition. The cases "No drive, no inbox", "No millpond, no inbox" (with the switch off and with `package = null`) and "No Flume, no inbox" run on each platform. |
| A host's own inbox or sources wins whole | Each key is given by `lib.mkDefault`. The cases "A host's own sources" and "A host that runs no drive's sources" run on each platform. |
| The signed copy gives the version its package installed | `nix/modules/activate.sh`'s `versioned` and `sign`. A new build puts `flume.version` in place by a rename from `flume.version.new` after the copy and before `flume.source`. The same build writes or removes only the version file, in one line. A program with no version file leaves none. A version file that cannot be put in place leaves `flume.source` unwritten and `.new` files removed, says one line and exits 1. The four new cases are in `nix/tests/activate.sh`. |
| On nix-darwin flume host keeps one code identity across builds (modified) | The same `sign`. "A new build" and "The same build" read `flume.version` as their scenarios say. The comments in `nix/modules/darwin.nix` cite `a-tool-reads-its-version-from-the-package-that-installed-it`. |

### family-packages

| Requirement | Met by |
|---|---|
| Each package is made from this tree, its tool's own flake at its release tag, or the flake's nixpkgs | `flake.nix`'s `flume` is `inputs.flume.packages.${system}.flume.withVersion`, given the lock's tag without its `v` (from `nix/pinned-tag.nix`). "Flume through its own flake" holds its `drvPath` and `version`. |
| Each tool's Claude Code plugins say its tool's version | `nix/packages/claude-plugins.nix` marks Flume's plugin `named = false`. "Flume's plugin, which names no version" is in `nix/tests/plugins.nix`. |
| Rex is Rex's flake's own, at the release Flume's tree locks | `flake.nix` names `…/rex/nix/stable/1.0.1.tar.gz`, `flake.lock` moves the `rex` node to it, and `nix/tool-requirements.nix` gives `>=1.0.1, <2.0.0`. "Rex through its own flake" and "Rex is Flume's" run in `nix:test`. |
| The runner's tests pass with the set's own tools | `crates/boomdrive/tests/family.rs`'s `each_tools_version_is_its_tags`, `not_the_hosts_tools` and `the_sets_flume_takes_the_runner_as_a_recipient` read `flume.version` beside the set's Flume, `--version`'s revision, and flume host's version against `flume::LEAST`. |

### booted-system

| Requirement | Met by |
|---|---|
| Each tool of the set answers in the booted system | `nix/boot.nix` takes flume's answer from its package's revision, as it does millpond's, Rollway's and timber's. "flume's answer is its revision" is in `nix/tests/boot.nix`. |
| The stand-in is a Nix wrapper of Flume's stand-in for Claude Code | `flake.nix` gives `nix/boot.nix` `inputs.flume.packages.aarch64-linux.flume`, and `nix/boot-stand-in.nix` builds `flume-stand-in` from it. "The wrapper" holds this. |

### work-into-flume

| Requirement | Met by |
|---|---|
| No launch is made with a Flume older than the least | `crates/boomdrive/src/flume_host.rs` reads `version` from the answer to the hello, and `Resident` keeps it as `HostVersion` at each status read. `carry::Least::read` judges `Named` and `Unnamed` with `flume::runs_with` and judges nothing for `Unanswered`. The tests `a_flume_older_than_the_least`, `a_flume_at_the_least`, `a_flume_whose_version_line_names_no_version`, `a_flume_host_that_names_no_version` and `no_flume_host_tries_the_launch` in `crates/boomdrive/tests/offers.rs` hold this. |
| A Flume older than the least is said once | `Least` keeps the words said and says again only when they change. `said_once_while_it_lasts` and `a_flume_host_that_names_none_is_said_once` hold this. |

The README and `CLAUDE.md` carry what tasks 1.6, 2.4 and 3.2 name: the `withVersion` package and `flume.version`, the version beside the signed copy, the `versions.json` line at flume `0.57.1` with `>=0.57.0, <0.58.0`, the least Flume read from flume host's answer, and the inbox and sources with `headwater-follows`.
