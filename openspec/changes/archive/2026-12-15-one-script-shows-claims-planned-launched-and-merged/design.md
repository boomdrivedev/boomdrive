# Design

## Context

See proposal.md for why. The research `design/research/2026-12-15-one-script-family-example.md` reads each tool at the tag that the set's `flake.lock` pins: boom `v0.39.0`, Rollway `v0.2.2`, Flume `v0.55.0` and sluice `v0.133.0`. It gives each command, flag, store folder and JSON answer that the script uses, with citations. What shapes the approach:

- boom and Rollway take only the two security-key types, and require the user-presence flag on each signature. Both take `--key <path>`, read the public key from `<path>.pub`, and hand `<path>` to `ssh-keygen -Y sign -f`. The fallback that `timbers-key-store-decides-which-key-signs-and-an-ssh-key-is-the-fallback@c47c0f04b190` decides, any SSH key marked when no touch signed it, is in no release yet.
- On the drive `local`, boom and Rollway sync nothing and read no network. Each keeps its store under the XDG folders.
- Every Flume command but `flume host` needs a `flume host` that answers on a socket named by a digest of Flume's state folder. Flume's default terminal, `printed`, runs nothing: it prints each start's line in `flume status --json`, a command stage's run among them, for a person to run in the place.
- Flume runs a place's readiness, `sluice equip`, under `bash -c` with a scrubbed environment, which keeps `HOME`, `SHELL` and `TMPDIR` and takes its `PATH` from `$SHELL -l`, and starts an agent with the environment that `$SHELL -l` gives.
- Flume starts no host process of sluice's, which a host's service manager runs as `sluice daemon`, and a host process that is no daemon ends once it is idle. sluice keeps each place's scratch under the host user's own `/tmp/sluice-<uid>`, in a folder named by the first 10 hex digits of the SHA-1 of the repository's git folder.
- sluice's least policy, `[tests] runner = "command"` with one command and `[branches.main] remote = "origin"`, lands on a bare origin on disk with no forge, token or daemon. Flume submits a delivered place of a kind with `lands = true`, and a hand-run `sluice submit` of a place that Flume claims is refused.
- Rollway `v0.2.2`'s plan gives each unit's name, kind and words, and names no launch.

## Goals / Non-Goals

**Goals:**

- One run that a person starts by hand shows a claim accepted, a unit planned on it, the unit launched and its commit merged, each step by the tool that owns it.
- The run touches nothing of the person's but the key they name, and with `--agent` their Claude Code home.
- Every behavior of the script that does not need a touch is proved by a moon task.

**Non-Goals:**

- No gate runs the example against the real tools: a gate cannot touch a key.
- No change to boom, Rollway, Flume or sluice, and no move of the set's pins.
- The link from boomdrive.dev's docs is content work (`a-change-to-what-the-site-shows-is-content-work@82eb16f14824`), and the link from each other tool's README is a change of that tool's repository. Neither is in this change.

## Decisions

### 1. The person's own security key signs, one touch for each signed act

The script takes `--key <path to a public key>`, by default `~/.ssh/id_ed25519_sk.pub`, the person's ruling. It refuses a path that does not end in `.pub`, a file that does not read, and a key whose first word is not `sk-ssh-ed25519@openssh.com` or `sk-ecdsa-sha2-nistp256@openssh.com`, before it makes anything. It reads the type from the file's first word, so the script itself runs no `ssh-keygen`.

It passes boom and Rollway the path without `.pub`. `ssh-keygen` signs with the key handle at that path, or, where the person keeps the key in their agent, finds the public half beside it and signs through the agent.

Three acts sign, each with one touch:

| Step | Command | What the touch signs |
|---|---|---|
| Claim | `boom init --person you --key <key>` | the throwaway store's first entry, which registers the key |
| Claim | `boom accept the-readme-greets-its-reader@<version> --key <key>` | the person's accept of the claim |
| Plan | `rollway approve <proposal> --key <key>` | the person's yes on the proposal (`a-proposals-yes-is-signed-in-rollway-and-rollway-links-to-boom@f90647c2bdc1`) |

`boom propose` and `rollway propose` run as an agent's, with no key.

Considered options:

1. A throwaway plain SSH key. boom `v0.39.0` refuses it at `boom init` with exit 2, and Rollway `v0.2.2` at `rollway approve` with exit 1.
2. A software security key, OpenSSH's `sk-dummy.so` or a stand-in `ssh-keygen`. It sets the presence flag with no person present: the false mark that `timbers-key-store-decides-which-key-signs-and-an-ssh-key-is-the-fallback@c47c0f04b190` forbids.
3. Wait for boom and Rollway to release the SSH-key fallback, and move the set's pins. It holds the example on two releases.
4. The person's security key, named by its public key (chosen by the person).

### 2. One throwaway folder holds everything the run makes

The script makes one folder with `mktemp -d`. Every command it runs takes:

- `XDG_CONFIG_HOME`, `XDG_DATA_HOME`, `XDG_STATE_HOME` and `XDG_CACHE_HOME` under the folder, so boom's, Rollway's, Flume's and sluice's stores, settings and sockets are the run's own;
- `GIT_CONFIG_GLOBAL`, a file of the folder that names the author `Example <example@example.com>`, `init.defaultBranch = main` and `commit.gpgsign = false`, and `GIT_CONFIG_NOSYSTEM=1`, so no git configuration of the person's signs or changes a commit;
- `--drive local` on each boom and Rollway command;
- `SHELL`, a login shell of the folder's own that reads a file of the run's exports, and a `sluice` of the folder's own, first on the `PATH`, that reads it too, since Flume makes a place ready with the `PATH` that `$SHELL -l` gives, and starts an agent with the environment it gives.

It unsets each variable of a caller's session that starts with `FLUME_`, `SLUICE_`, `BOOM_`, `ROLLWAY_`, `HERDR_`, `REX_` or `CLAUDE_CODE_`, and `CLAUDECODE`, so a run inside an agent's session reaches none of it.

`HOME` stays the person's. `ssh-keygen` reads the key through it, and with `--agent` Claude Code reads its sign-in through it. A throwaway `HOME` would hide both, and the XDG folders already hold each tool's state.

The names in the run are the example's own: the person `you`, the repository `example/shop`, the claim `the-readme-greets-its-reader`. None is ours (`our-fleets-names-appear-only-on-measurement-and-field-note-pages@286cacecad76`).

### 3. The repository and its gate

The folder holds `origin.git`, a bare repository whose `HEAD` names `main`, and `shop`, made with `git init`, whose `origin` is it. The first commit holds:

```toml
# .config/flume.toml
[profiles]
place = "git-worktree"
merge_queue = "sluice"

[kinds.greet]
title = "Greet the reader"
lands = true

[kinds.greet.regions.main]
initial = "greet"

[kinds.greet.regions.main.states.greet]
machine = "command"
params = { command = ["bin/greet"] }
transitions = [{ when = { final = "passed" }, to = "passed" }]

[kinds.greet.regions.main.states.passed]
final = true
```

```toml
# .config/sluice.toml
[tests]
runner = "command"
command = "grep -q '^Hello, reader' README.md"

[branches.main]
remote = "origin"
```

with `.config/bin/greet`, which writes `Hello, reader.` into `README.md` and commits it, and a `README.md` that does not greet. The script pushes the commit to the origin's `main` and sets `refs/remotes/origin/HEAD`, since Flume reads the default branch from it alone. The exact keys follow Flume's and sluice's documentation at their pinned tags.

### 4. Each step, in order

1. **Claim.** `boom init` (touch 1), then `boom --json propose invariant the-readme-greets-its-reader "The README greets its reader." --provenance <the script's words>`, which gives the version, then `boom accept` (touch 2).
2. **Plan.** A draft of one bolt, `greet-the-reader`, in `example/shop`, and one unit, `greet`, of the kind `greet`, with 1 point and the claim `the-readme-greets-its-reader@<version>`. `rollway --json propose <draft>` gives the proposal; `rollway approve` (touch 3); `rollway --json plan` gives the unit queued.
3. **Launch.** The script starts `flume host --every 2s` and `sluice daemon` in the background, as a host's service manager runs them, then runs `flume launch` with the unit's kind, name and words from the plan, its words as the brief and `you` as the recipient. It prints that Rollway takes this step itself once it asks Flume to run each unit. It reads the stage's session, `main.greet#1/1`, and its printed line from `flume status greet--greet --json`, and runs the line in the foreground.
4. **Merge.** `flume wait <place> --stage <session>` until the stage is delivered, then `flume wait <place> --submission` until sluice has landed it (`a-landing-is-never-a-persons-act@8915e4e81ed3`). The script prints `git log` of the origin's `main` and the README it holds.

Each step prints a heading, `Claim`, `Plan`, `Launch` or `Merge`, and the command it runs, so the output reads as the four steps that the change's name gives.

### 5. The stage: a command by default, Claude Code with `--agent`

By default the stage is the command stage above: no agent, no account and no tokens. With `--agent`, the kind's stage is an agent's, `machine = "stage"` with one agent, the deliverable `commits` and a prompt file of the repository that asks for the README to greet its reader as the claim says. Flume's settings in the folder hold one pool of one account, `{ name = "you", program = "claude" }`, with no `CLAUDE_CONFIG_DIR`, so the agent runs in Claude Code's default home, the person's sign-in. The printed line runs Claude Code in the foreground, where the person answers its folder-trust question.

Considered options: herdr or Rex as the terminal, which adds a program and a session of the person's to the run; Flume's stand-in for Claude Code, which ships in no release of the set.

### 6. The run's end

A trap on `EXIT`, `INT` and `TERM` stops `flume host` and sluice's host process, which the run started, and removes the folder and sluice's scratch of the run's repository unless `--keep` is given. Each command but the stage's run is a child that the script waits for, so an interrupt reaches the trap at once. With `--keep` the script prints the folder's path. A failed step exits 1 and names the step and the words its command gave. A refusal before the folder exists exits 2. The run's end exits 0.

### 7. The project, its gate and its test

`examples` is a moon project (`each-part-is-a-moon-project@561ca40fb85c`), one task for each check (`one-task-per-check@1c550fb50c1d`):

| Task | Command | Tags |
|---|---|---|
| `format` | `shfmt -d -i 2` over the script, its test and `mac-sh.sh`, as `treefmt.nix` lays them out | `check-fast`, `check-static` |
| `lint` | `shellcheck --shell=sh` over the three | `check-fast`, `check-static` |
| `typecheck` | `sh examples/mac-sh.sh`, which runs `"$BOOMDRIVE_MAC_SH" --posix -n` once over the script and once over its test, macOS's `/bin/sh` reading each (`the-gate-reads-each-mac-script-with-macos-bin-sh@e8994d669e83`), as `nix/mac-sh.sh` does for the flake's Mac scripts, since `sh -n` reads only its first file | `check-fast`, `check-static` |
| `test` | `sh examples/check-claim-to-main.sh` | `check-fast` |

`devenv.nix` puts shellcheck and shfmt on the shell's `PATH`, each version asserted, and `treefmt.nix` runs the same packages (`tools-at-their-pinned-versions@274efe1244ff`).

The test, modeled on `check-install.sh`, runs the script on a scratch home whose `PATH` holds real `git` and stubs of `boom`, `rollway`, `flume` and `sluice`, and no `ssh-keygen`. Each stub logs its arguments and its environment, and gives the answers of its pinned tag's JSON. The Flume stub's `host` stays up until `TERM` and records its process, its `status` prints a line that the script runs, and its wait for the submission pushes a commit to the origin's `main`, as sluice does. The test runs each scenario under the shell's `sh` and under `BOOMDRIVE_MAC_SH`. The command line's answers are one table of cases, `examples/cases/usage/`, each case its arguments, its exit and its words, compared byte for byte (`wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`). `treefmt.nix` excludes `examples/cases/**` by name. Each wait in the test is bounded, and the test fails where a process that the run started is left (`a-leaked-child-fails-its-test@ca837ece1755`).

Considered options: no test, which leaves the cleanup, the environment and the order of acts unproved; the real tools with a software key, which is option 2 of decision 1. The stubs sign nothing, so the test holds to the person's ruling that no test task signs.

The page shows its own copy of the help, which the case `the-help` holds (`an-example-a-test-checks-is-a-file-of-its-own@9fe991f68f2c`). No task reads the page or the README (`no-task-reads-markdown@a25dda6425d7`): where the repository's OpenSpec rule asks each scenario to be proved by a task, the README's link is the writers' to keep, as the claim says.

### 8. The flake's component holds the example

`.config/timber.toml` adds `examples/**` to the flake's paths, so a change to the example is in a version's notes. The script runs the commands that the flake's set pins, so it belongs with the set (`boomdrives-version-is-git-cliffs-from-its-conventional-commits@9ca7954f63fd`). Excluding it as the site is excluded would leave a change of the example in no release's notes.

### 9. The ruling is a claim

The person's ruling is the decision `the-familys-example-signs-with-the-persons-security-key-and-no-task-signs@3efbd12f4af2`, proposed to Boom with their words in its provenance. Decisions 1 and 7 carry it out.

## Risks / Trade-offs

- [The test proves the script's logic, not the tools' real answers.] → The stubs give the answers of each tool's pinned tag, cited in the research. The person's hand run is the proof of the whole (`a-units-proof-is-its-gate-and-its-preview@435021c2821a`), and the script prints each tool's version.
- [A pin move changes a command's shape, and only a hand run finds it.] → The script names each step and the words of a command that fails. A move of boom's or Rollway's pin to the SSH-key fallback changes no step of the script.
- [A key that requires verification asks for its PIN at each touch.] → The help and the page say so.
- [sluice keeps its checkouts' scratch under the host user's `/tmp/sluice-<uid>`, outside the folder.] → The script removes the folder of its own repository there at its end, which it names as sluice does. It sets no `SLUICE_USER_SCRATCH`, which the pinned sluice reads for its tests alone, and whose socket would pass the length of a socket's path under macOS's `TMPDIR`.
- [With `--agent`, Claude Code asks whether to trust the place's folder.] → The printed line runs in the foreground, where the person answers it, and the page says so.
- [The key handle is missing and the key is not in the agent.] → `ssh-keygen` fails at touch 1, and the script names the step and `ssh-keygen`'s words.
