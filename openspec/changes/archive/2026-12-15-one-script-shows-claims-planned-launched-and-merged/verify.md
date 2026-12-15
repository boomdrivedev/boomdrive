# Verify: one-script-shows-claims-planned-launched-and-merged

The work on `change/one-script-shows-claims-planned-launched-and-merged`, read at 1a7deb7, holds, and the change is archived. Every task is ticked. The checks that sluice names for the branch against `bolt/a-newcomer-runs-the-family-end-to-end` pass. The change passes `openspec validate --strict`. Its specs have 17 requirements and 27 scenarios, and every scenario is met. A test proves 25 of them. The README's link holds by reading, since no task reads Markdown (`no-task-reads-markdown`). The merge gate's scenario of the commits' convention is unchanged by this change. A trial archive merges both deltas, and every spec then passes `openspec validate --specs --strict`.

## Checks

`sluice exec bolt/a-newcomer-runs-the-family-end-to-end` ran once at 1a7deb7, with no command after it. It ran the `check-static` tasks of the projects that the branch touches, and all 36 of moon's actions passed. sluice recorded 34 results under 1a7deb7. Among them:

- `examples:format`, `examples:lint` and `examples:typecheck`, the example's new static tasks;
- `boomdrive:format`, `boomdrive:lint`, `boomdrive:typecheck` and `boomdrive:count`;
- each other crate's, `policies`', `nix`'s, `site`'s and `site-address`'s static tasks, and `models:typecheck`;
- `root:format` over 857 files with 0 changed, `root:licenses` and `root:commits`.

This stage also ran the two rules tests that tasks 2.2 and 2.3 name, `devenv shell -- cargo test -p boomdrive --test rules -- the_example_is_a_moon_project_of_its_own the_static_checks_are_each_projects_format_lint_and_type_check`. Both passed.

`examples:test` is in `check-fast` alone, and this stage ran no suite beyond sluice's. In this place, moon's record of its last run is exit 0, at 11:24:56 on 2026-12-15. Two commits came after that run, and neither changes what a script does:
- b5757d34 quotes `me='claim-to-main'` and sets `value=''` before its loop in `claim-to-main.sh`.
- 1a7deb70 quotes one string of the test with single quotes in place of double quotes with `\$`. The string is the same.

## OpenSpec

- `openspec instructions apply --change one-script-shows-claims-planned-launched-and-merged --json` gives `state: all_done`: all 13 tasks of groups 1 to 5 are done.
- `openspec validate one-script-shows-claims-planned-launched-and-merged --strict` passes.
- Trial archive: openspec 1.14.3 ran `openspec archive one-script-shows-claims-planned-launched-and-merged --yes` on a copy of `openspec/` in a scratch folder.
  - It created `family-example` with 16 requirements and modified 1 requirement of `merge-gate`.
  - `openspec validate --specs --strict` then passed all 37 specs.
  - It gave one warning, which does not block the archive: the proposal has more than 10 deltas.
- The merge-gate delta's MODIFIED requirement holds the main spec's three scenarios unchanged. It adds `examples` to the static tasks and adds the scenario "The example's static tasks".

## What the work holds

The branch touches the files that the proposal's Impact names, and also the research `design/research/2026-12-15-one-script-family-example.md`, which design.md cites:
- `examples/claim-to-main.sh`, mode 755, `#!/bin/sh`;
- `examples/check-claim-to-main.sh`, `examples/mac-sh.sh`, `examples/moon.yml` and `examples/README.md`;
- the seven cases of `examples/cases/usage/`, which `treefmt.nix` excludes by name with its reason;
- `.moon/workspace.yml`, `.config/timber.toml` (`examples/**` in the flake's paths), `devenv.nix` and `check-toolchain.sh` (shellcheck and shfmt pinned and checked), and `crates/boomdrive/tests/rules.rs`;
- `README.md`'s link and `CLAUDE.md`'s project list and layers' table.

No crate, module or package changes.

## Scenarios

Each scenario is proved by a line of `examples/check-claim-to-main.sh`, run under the shell's `sh` and under `BOOMDRIVE_MAC_SH`, unless the table names another proof. Each test was read against the scenario's WHEN and THEN.

### family-example (16 requirements, 23 scenarios)

| Scenario | Proved by | Note |
|---|---|---|
| A copy of the script alone | `run end` | The test copies the script alone into its scratch folder and runs every scenario from that copy. The scenario checks exit 0 and the version line of git and each stub |
| A command that the PATH lacks | `run lacks-rollway`, `run lacks-claude --agent` | Each run exits 2, names the command it lacks, makes no folder and runs no stub (`untouched`) |
| The command line's answers | the loop over `examples/cases/usage/` | Each case is compared byte for byte, with `untouched` |
| A key that the script refuses | cases `a-key-that-is-not-public`, `a-key-that-does-not-read`, `a-key-of-another-type` | The words name the path and the two types |
| The key's files after a run | `run key-files` | `ls -A` and `cksum` of the key's folder, before and after |
| The run's signed acts | `run signed` | `--key` is on `boom init`, `boom accept` and `rollway approve` alone, without `.pub`, and a touch line comes before each |
| Each command's environment | `run environment` | Every stub's logged environment holds the four XDG folders under the run's folder and none of the six variables |
| The person's git configuration | `run git-configuration --keep` | The home's git signs with `false`. The run's commits are made with the author `Example` |
| The drive of each command | `run drive` | `BOOM_DRIVE` and `ROLLWAY_DRIVE` name another drive. Every boom and rollway command but `--version` takes `--drive local` |
| The repository that a kept run leaves | after `run kept --keep` | The origin is bare and its `HEAD` names `main`. Its first commit holds both profiles, the kind, `runner = "command"` and the one check |
| The claim's commands | `run claim` | `init`, then a propose with `--provenance` and no `--key`, then the accept of the stub's version, in that order |
| The plan's commands | `run plan` | propose, approve of the stub's proposal, plan, in order. The draft has one bolt and one unit, which names the claim |
| The launch's commands | `run launch` | `flume host`, then `flume launch` with the plan stub's kind, name and words, then the printed line run. The output names Rollway |
| The default stage | `run default-stage --keep` | `machine = "command"` and `bin/greet`. Flume's settings in the folder name no account |
| The agent's stage | `run agent-stage --agent --keep` | `machine = "stage"` and the prompt file in the first commit. One account, `claude`, and no `CLAUDE_CONFIG_DIR` |
| The merge | `run merge` | The waits run in order, stage then submission. The output shows the landed commit's subject and the README's greeting |
| A run to its end | `run end` | Exit 0, the folder is gone, and `left` finds no process |
| A kept run | `run kept --keep` | The folder is named and stays, and no process is left |
| A failed step | `run failed-step`, with `STUB_APPROVE_EXIT=1` | Exit 1, the stub's words and `the step Plan failed`. The folder is gone and no process is left |
| An interrupt | `run_in_background interrupt`, with `STUB_STAGE_HANGS=1` | TERM while Flume waits on the stage. The folder is gone and no process is left. Each wait is bounded |
| The help | case `the-help` | The help names the three touches and the command for each. This stage diffed the page's copy of the help against the case and against the script's heredoc: all three are the same, byte for byte |
| The README's link | reading `README.md` | One sentence on what the example shows, linking `examples/README.md` (`no-task-reads-markdown`) |
| The project's tasks | `rules::the_example_is_a_moon_project_of_its_own` | It passed in this stage |

### merge-gate (1 requirement modified, 4 scenarios)

| Scenario | Proved by | Note |
|---|---|---|
| The static tasks | `rules::the_static_checks_are_each_projects_format_lint_and_type_check` | The test's expected set includes `examples:format`, `examples:lint` and `examples:typecheck`. It passed in this stage. sluice's run shows the three under `#check-static` |
| The gate holds the commits to the convention | unchanged | Its existing proof stands, and `root:commits` passed in sluice's run |
| The library's static tasks | `rules::the_policy_library_is_a_moon_project_of_its_own` | Unchanged by this change |
| The example's static tasks | `rules::the_example_is_a_moon_project_of_its_own` | Tags `check-fast` and `check-static` on the three tasks, and `check-fast` alone on `test` |

## Requirements read in the code

- **No file of the tree.** `claim-to-main.sh` reads only its arguments, the key's public half and the files it writes in its own folder. The test runs a copy of the script alone.
- **The key.** The script reads the key's type from the first word of its file and runs no `ssh-keygen`. It passes `${key%.pub}` to the three signed acts alone. It writes nothing to the key's folder.
- **The caller's session.** The script unsets every variable that starts with `FLUME_`, `SLUICE_`, `BOOM_`, `ROLLWAY_`, `HERDR_`, `REX_` or `CLAUDE_CODE_`, and `CLAUDECODE`, before it runs any command of the set. Its login shell and its `sluice` wrapper read the run's file of exports. Flume makes a place ready under the `PATH` that `$SHELL -l` gives, so it gets the same environment.
- **The end.** The `EXIT` trap stops the waited child, `flume host` and `sluice daemon`. Each is sent TERM, then KILL where it still runs five seconds later. Unless `--keep` is given, the trap removes the folder and sluice's scratch of the run's repository, `/tmp/sluice-<uid>/<first 10 hex digits of SHA-1 of shop/.git>`. `INT` exits 130 and `TERM` exits 143, each through that trap.
- **The project.** Each task is one command run from the workspace root. Each names `/devenv.nix` and `/devenv.lock` among its inputs. `mac-sh.sh` reads each script once with `"$BOOMDRIVE_MAC_SH" --posix -n`.

## Rules

- `the-familys-example-signs-with-the-persons-security-key-and-no-task-signs`: only the person's security key signs, three touches in one run. No task signs. The test's `PATH` holds no `ssh-keygen`.
- `timbers-key-store-decides-which-key-signs-and-an-ssh-key-is-the-fallback`: no software key, and no stub that marks a touch.
- `each-part-is-a-moon-project`, `one-task-per-check` and `tools-at-their-pinned-versions`: `examples` is a project of its own, with one task for each check. shellcheck and shfmt are pinned in `devenv.nix` and checked by `root:toolchain`.
- `the-gate-reads-each-mac-script-with-macos-bin-sh`: `examples:typecheck` is in the gate.
- `wrong-input-is-one-table-of-cases-for-each-input`: `examples/cases/usage/`.
- `a-leaked-child-fails-its-test`: `left` fails a scenario where a process that a stub started still runs.
- `our-fleets-names-appear-only-on-measurement-and-field-note-pages`: the run's names are the example's own: `you`, `example/shop` and `the-readme-greets-its-reader`.

## Observations

None of these holds the change back:
- **A failed step's words are on two streams.** When a step that `run` runs fails, the command's own words go to standard output, just before the failure line. The failure line goes to standard error and names the step, the command and its exit. A reader of the terminal sees both. A reader of standard error alone sees the step and the command, but not the command's words.
- **An interrupt during the stage.** The stage's printed line runs in the foreground and is not a child that the script waits for, as design decision 6 says. An interrupt during the stage therefore reaches the trap once the stage's command ends.
- **Only a person's run proves the whole.** No gate runs the script against the real tools, since no gate can touch a key. The stubs give the answers of each tool's pinned tag, as the research cites them: boom `v0.39.0`, Rollway `v0.2.2`, Flume `v0.55.0` and sluice `v0.133.0`. The person's run by hand is the first proof of the whole (tasks.md's follow-up).
