# Verify

The change `the-boot-starts-a-place-with-the-sets-flume`, verified on the branch `change/the-boot-starts-a-place-with-the-sets-flume` at `60fc7c3b`.

**Outcome: not archived.** The whole checks fail on `nix:lint`, a task of `check-static`, the layer every branch's gate requires. The change goes back to its code stage.

## The whole checks

Run once, as CLAUDE.md names them, both layers in one run through sluice:

```
devenv shell -- sluice exec main -- moon run ':#check-static' ':#check-fast'
```

It exited 1. moon stopped the run at the first failure.

### What fails

`nix:lint` (`statix check flake.nix && statix check nix && deadnix --fail flake.nix nix && actionlint .github/workflows/cache.yml`): statix exits 1.

```
[20] Warning: Avoid repeated keys in attribute sets
     ╭─[ nix/boot.nix:181:7 ]
 181 │       services.boomdrive = {
     │       ─────────┬────────
     │                ╰────────── The key services is first assigned here ...
 185 │       services.crew = {
     │       ──────┬──────
     │             ╰──────── ... repeated here ...
 190 │       services.flume.settings = {
     │       ───────────┬───────────
     │                  ╰───────────── ... and here. Try services = { boomdrive=...; crew=...; flume.settings=...; } instead.
─────╯
```

The change made this fault. `nix/boot.nix:190`, `services.flume.settings`, is the change's own (commit `d563c28f`, task 2.3). It is the third assignment of the key `services` in `nodes.box`. statix flags a key at its third assignment. The file as it stood before the change (`19fdefb3`) passes `statix check`. No task named `nix:lint` as its check, so the tasks' own checks did not show the fault. The merge queue's gate, `#check-static`, runs `nix:lint` for a candidate that changes `nix/`, so it refuses this branch as it stands.

The chain stops at statix, so `deadnix` and `actionlint` over the flake did not run.

### What passed before the run stopped

Run, or replayed from moon's cache on its inputs: `nix:typecheck` ("every case holds", which covers task 4.2's case "The boot"), `nix:format`, `nix:mac-sh`, `root:changes`, `root:specs`, `root:versions`, `root:install`, `root:commits`, `models:typecheck`, `boomdrive:format`, `boomdrive:lint`, `boomdrive:typecheck`, `boomdrive-control:format`, `boomdrive-control:lint`, `boomdrive-hosted:format`, `site:workflow`, `site-address:format`, `site-address:lint`.

### What did not complete

- Skipped when moon stopped: `root:toolchain`, `root:releases`, `boomdrive-control:test`, `boomdrive-crew:test`.
- Started but ended without a result: `nix:test` (the cases of `nix/tests/boot.nix`), `boomdrive-control:typecheck`, `site:install`, `site-address:install`.
- Not started: the remaining tasks of both layers.

This run does not prove `nix:test`. The tasks' claim that it passes stays unconfirmed here.

## OpenSpec

- `openspec instructions apply --change the-boot-starts-a-place-with-the-sets-flume --json`: state `all_done`, 13 of 13 tasks complete.
- `openspec validate the-boot-starts-a-place-with-the-sets-flume --strict`: `Change 'the-boot-starts-a-place-with-the-sets-flume' is valid`.

## The requirements and their scenarios

Each scenario of the delta has a case of the same name in `nix/tests/boot.nix`. Each case reads what its scenario names (see the table). From reading `nix/boot.nix`, `nix/boot-stand-in.nix` and the cases, the work meets every requirement. What the code still has to prove is the lint above, and `nix:test`, which this run did not finish.

| Requirement | Scenario | Case and work |
|---|---|---|
| The boot's machine is a box that takes no work | The boot's system | Holds. The case reads the system, the user, linger, crew's host and drives, no accounts, the runner's file with no control plane, and git in the system profile. `nodes.box` is unchanged here, apart from the Flume settings that follow. |
| The booted system's user lingers and the runner's unit starts from boot | The runner's unit from boot | Holds. The waits come in order before the first `su -l alice`. |
| | The runner stays up | Holds. The `is-active` and `NRestarts=0` checks come after the last `su -l alice` and after the place's last raise. |
| The box's host user logs in by zsh under NixOS's own startup files | alice's login shell | Holds. `shell = pkgs.zsh`, `programs.zsh.enable = true`, and no zsh init option is set. The case reads `/etc/zshenv` for the system's `setEnvironment`. |
| The box's Flume has one account whose program is the stand-in | The host's pool | Holds. `host.pool = "boot"` and the one pool `boot`, of one account `claude` whose `env` is exactly `CLAUDE_CONFIG_DIR = "~/.claude-boot"` and `PATH = "<wrapper>/bin:$PATH"`. The multiplexer is the module's `herdr`, which the case reads. |
| The stand-in is a Nix wrapper of Flume's stand-in for Claude Code | The wrapper | Holds. `set.flume` is overridden with `pname`, `cargoBuildFlags` and `meta.mainProgram` `flume-stand-in`. `wrapProgram` turns `bin/claude` into `bin/.claude-wrapped` beside it. The case finds the wrapper and the stand-in among none of the flake's packages. |
| | The stand-in's acts | Holds. `STAND_IN_SCRIPT` is the only variable set: one run of one `{"bash": …}` act that writes `booted.txt`, adds it and commits it. This is the shape Flume's stand-in reads at the pinned revision `9c8583d1`, one run's acts as a JSON array (`crates/flume/tests/profiles/stand-in/claude.rs`). The binary `flume-stand-in` and the feature `tools` exist in `crates/flume/Cargo.toml` there. |
| alice's own claude is another program | The other claude | Holds. `users.users.alice.packages` is `writeShellScriptBin "claude"` alone, which writes to standard error and exits 1. It is neither the wrapper nor one of the flake's packages. |
| | Found first by alice | Holds. `command -v claude` runs by `su -l alice -c` after the last answer and before the launch. The script fails unless the answer is `/etc/profiles/per-user/alice/bin/claude`, resolving to the other `claude`. |
| The box keeps one repository of its own | The boot's repository | Holds. `boot-repository` gives an identity under `example.invalid`, the bare `~/boot/origin.git` as `origin` of `~/boot/repo` on `main` pushed with upstream, and `.config/flume.toml` binding `place = "git-worktree"` alone. It runs as alice after the last answer. |
| The boot launches one place of a kind with one stage | The launch | Holds. `wait_until_succeeds` waits for `flume-host.service` with `timeout=wait`. Then `flume launch --kind boot --name first --base main --kinds <folder>/kinds.toml --recipient boot` runs as alice in `~/boot/repo`. |
| | The kind | Holds. `[kinds.boot]` alone, `version = 1`, `lands = false`, one stage `work`, `prompt = "prompts/boot.md"`, `deliverables = ["commits"]`, `agents = [{}]`. The prompt sits beside the kinds file and asks for no `{{brief}}`. |
| The boot passes only once its place's stage ends delivered at its first start | Delivered at its first start | Holds. The script reads `flume --json status` as alice every ten seconds, bounded by `wait`, until the stage reaches one of its ends. It goes on only at `delivered` with `starts` 1. |
| | A boot that fails names the stage | Holds. A wrong end raises with the stage. A timeout raises with the stage, or the place's whole status, or the whole answer. |

## What the code stage has to do

Merge the three `services.*` assignments of `nodes.box` in `nix/boot.nix` so that `services` is assigned once, as statix suggests. Then rerun the whole checks, with `nix:lint` and `nix:test` among them.
