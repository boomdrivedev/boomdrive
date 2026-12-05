# Verify

The change `the-boot-starts-a-place-with-the-sets-flume`, verified on the branch `change/the-boot-starts-a-place-with-the-sets-flume` at `e12b9193`.

**Outcome: archived.** The whole checks pass, OpenSpec finds every task done and the change valid, and the work meets every requirement and scenario of its delta.

## The whole checks

Run once, as CLAUDE.md names them, both layers in one run through sluice:

```
devenv shell -- sluice exec main -- moon run ':#check-static' ':#check-fast' --summary normal
```

It exited 0: 51 actions completed (24 replayed from moon's cache on their inputs), 4 skipped (proto's and rust's setup, which the devenv shell gives), none failed.

| Project | Tasks, each passed |
|---|---|
| `nix` | `format`, `lint`, `typecheck`, `test` ("every case holds", the cases of `nix/tests/boot.nix` among them), `mac-sh` |
| `root` | `format`, `toolchain`, `specs` (30 passed, 0 failed), `changes`, `versions`, `commits`, `releases`, `install`, `workflow` |
| `boomdrive` | `format`, `lint`, `typecheck`, `test` (789 run, 789 passed) |
| `boomdrive-control` | `format`, `lint`, `typecheck`, `test` |
| `boomdrive-crew` | `format`, `lint`, `typecheck`, `test` |
| `boomdrive-hosted` | `format`, `lint`, `typecheck`, `test` (234 run, 234 passed) |
| `site` | `install`, `check`, `build`, `test`, `workflow` |
| `site-address` | `install`, `format`, `lint`, `typecheck`, `test` |
| `models` | `typecheck` |

`nix:lint` (statix, deadnix and actionlint over the flake) passes with `nix/boot.nix` assigning `services` once in `nodes.box` (task 2.4). moon replayed it from its cache, whose key holds the task's inputs at `e12b9193`.

## OpenSpec

- `openspec instructions apply --change the-boot-starts-a-place-with-the-sets-flume --json`: state `all_done`, every task of `tasks.md` (1.1, 2.1 to 2.4, 3.1 to 3.6, 4.1 to 4.3) done.
- `openspec validate the-boot-starts-a-place-with-the-sets-flume --strict`: `Change 'the-boot-starts-a-place-with-the-sets-flume' is valid`.

## The requirements and their scenarios

Each scenario of the delta of `booted-system` has a case of the same name in `nix/tests/boot.nix`, which `nix:test` holds, and each case reads what its scenario names. Read against `nix/boot.nix` and `nix/boot-stand-in.nix`:

| Requirement | Scenario | Work |
|---|---|---|
| The boot's machine is a box that takes no work | The boot's system | Holds. `nodes.box` is of `aarch64-linux`, with `services.boomdrive` on for the normal user `alice`, who lingers, `services.crew` on for `host-a` with `crewModule`, no accounts for the runner, the runner's file with no control plane, and git in the system profile. |
| The booted system's user lingers and the runner's unit starts from boot | The runner's unit from boot | Holds. The script waits for `multi-user.target`, finds `Linger=yes`, waits for `user@<uid>.service` and for `boomdrive.service` in alice's manager, in that order, before its first `su -l alice`. |
| | The runner stays up | Holds. `is-active` and `NRestarts=0` come after the last `su -l alice` and after the place's last raise. |
| The box's host user logs in by zsh under NixOS's own startup files | alice's login shell | Holds. `users.users.alice.shell = pkgs.zsh`, `programs.zsh.enable = true`, no zsh init option set; `/etc/zshenv` sources the system's `setEnvironment`. |
| The box's Flume has one account whose program is the stand-in | The host's pool | Holds. `host.pool = "boot"` and the one pool `boot`, `fill-first`, of one account `boot`, its program `claude`, its `env` exactly `CLAUDE_CONFIG_DIR = "~/.claude-boot"` and `PATH = "<wrapper>/bin:$PATH"`. The multiplexer is the module's `herdr`. |
| The stand-in is a Nix wrapper of Flume's stand-in for Claude Code | The wrapper | Holds. The stand-in is `set.flume` overridden with `pname`, `cargoBuildFlags` (`-p flume --features tools --bin flume-stand-in`) and `meta.mainProgram` `flume-stand-in`, of the set's source and version. `wrapProgram` makes `bin/claude` and `bin/.claude-wrapped` beside it. Neither is among the flake's packages. |
| | The stand-in's acts | Holds. `STAND_IN_SCRIPT` is the only variable the wrapper sets, a JSON file of one run of one Bash act that writes `booted.txt`, adds it and commits it. |
| alice's own claude is another program | The other claude | Holds. `users.users.alice.packages` is `writeShellScriptBin "claude"` alone, which says on standard error it is not the account's and exits 1, neither the wrapper nor one of the flake's packages. |
| | Found first by alice | Holds. After the last tool's answer and before the launch, `command -v claude` runs by `su -l alice -c`, and the script raises unless it is `/etc/profiles/per-user/alice/bin/claude`, resolving to the other `claude`. |
| The box keeps one repository of its own | The boot's repository | Holds. After the last answer, `boot-repository` runs as alice: an identity under `example.invalid`, the bare `~/boot/origin.git` as `origin` of `~/boot/repo` on `main`, pushed with upstream, its one commit holding `.config/flume.toml` with `place = "git-worktree"` alone. |
| The boot launches one place of a kind with one stage | The launch | Holds. The script waits for `flume-host.service` in alice's manager with `timeout=wait`, then runs `flume launch --kind boot --name first --base main --kinds <folder>/kinds.toml --recipient boot` as alice in `~/boot/repo`. |
| | The kind | Holds. `[kinds.boot]` alone, `version = 1`, `lands = false`, one stage `work`, `prompt = "prompts/boot.md"` beside it, `deliverables = ["commits"]`, `agents = [{}]`; the prompt asks for no `{{brief}}`. |
| The boot passes only once its place's stage ends delivered at its first start | Delivered at its first start | Holds. After the launch the script reads `flume --json status` as alice every ten seconds, bounded by `wait`, until the stage `work` of `boot--first` reaches one of its ends, and goes on only at `delivered` with `starts` 1. |
| | A boot that fails names the stage | Holds. A wrong end raises with the stage; a timeout raises with the stage, or the place's whole status, or the whole answer. |

The evaluated cases prove what the boot is. The boot itself, the place delivered on a booted box, is proved by the job `boot (aarch64-linux)` of the workflow `cache`, at the first release that holds this change, as the tasks' follow-up names it.
