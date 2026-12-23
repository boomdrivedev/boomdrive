# family-example Specification

## Purpose
The family's example: one script that a person runs by hand to see boom, Rollway, Flume and sluice work together on a throwaway repository, from a claim accepted to its unit's commit merged on `main`, signed by the person's own security key (`boomdrive-is-the-familys-distribution@5620bc5d4d8f`).

## Requirements

### Requirement: The example is one script with its page beside it

`examples/claim-to-main.sh` SHALL be one script that `/bin/sh` runs, macOS's bash 3.2.57 among them, with its page `examples/README.md` beside it. The script SHALL read no file of boomdrive's tree, so a copy of the script alone runs. It SHALL run each step with the `git`, `boom`, `rollway`, `flume` and `sluice` that the person's `PATH` gives, the released commands of boomdrive's set, and print the version of each before its first step.

#### Scenario: A copy of the script alone

- **WHEN** `examples:test` copies the script alone into a scratch folder and runs it there, with stubs of boom, Rollway, Flume and sluice first on the `PATH`, under the shell's `sh` and under `BOOMDRIVE_MAC_SH`
- **THEN** each run ends with exit 0, having run each step, and its output names the version that each stub gave

#### Scenario: A command that the PATH lacks

- **WHEN** `examples:test` runs the script with a `PATH` that lacks `rollway`, and with `--agent` a `PATH` that lacks `claude`
- **THEN** the script exits 2, names each command that it lacks, makes no folder and runs no stub

### Requirement: The command line takes a key, the agent and the keep

The script SHALL take `--key <path to a public key>`, by default `~/.ssh/id_ed25519_sk.pub`, `--agent` and `--keep`. `--help` SHALL print its help on standard output and exit 0. A word that is not the script's, a flag given twice or `--key` with no value SHALL print the refusal and the usage on standard error and exit 2. A refusal or the help SHALL make no folder and run no command of the set.

#### Scenario: The command line's answers

- **WHEN** `examples:test` runs the script with each case of `examples/cases/usage/`, one case for each kind of refusal and one for `--help`
- **THEN** each answer is the case's exit code and words, byte for byte, and the run makes no folder and runs no stub

### Requirement: The script signs only with the person's security key

The script SHALL take the key that `--key` names only where the path ends in `.pub`, the file reads, and the key's type is `sk-ssh-ed25519@openssh.com` or `sk-ecdsa-sha2-nistp256@openssh.com`. Otherwise it SHALL exit 2 before it makes anything, naming the path and the two types. It SHALL make no key, write nothing to the key's files, and pass no other key to any command (`timbers-key-store-decides-which-key-signs-and-an-ssh-key-is-the-fallback@c47c0f04b190`).

#### Scenario: A key that the script refuses

- **WHEN** `examples:test` runs the script with each key case of `examples/cases/usage/`: a path that does not end in `.pub`, a file that does not read, and a public key of the type `ssh-ed25519`
- **THEN** each run exits 2 with the case's words, which name the two security-key types where the key is of another type, and makes no folder

#### Scenario: The key's files after a run

- **WHEN** `examples:test` runs the script to its end with a public key of the type `sk-ssh-ed25519@openssh.com`
- **THEN** the key's folder holds the same files, byte for byte, as before the run

### Requirement: Each act that boom or Rollway signs asks for one touch

The script SHALL pass the key to `boom init`, `boom accept` and `rollway approve` alone, as the key's path without `.pub`, the file that boom and Rollway hand to `ssh-keygen`. So one run asks for three touches, as a person's act does. Before each of the three, the script SHALL print that the key waits for a touch and what the touch signs.

#### Scenario: The run's signed acts

- **WHEN** `examples:test` runs the script with the stubs, whose `PATH` holds no `ssh-keygen`
- **THEN** the stubs' log holds `--key` with the key's path without `.pub` on `boom init`, `boom accept` and `rollway approve`, on no other command, and the output names a touch before each of the three

### Requirement: The run keeps everything it makes in one throwaway folder

The script SHALL make one new folder with `mktemp -d`, and keep in it boom's, Rollway's, Flume's and sluice's stores and settings, git's configuration, the repository and its origin. Each command that it runs SHALL take the folder's `XDG_CONFIG_HOME`, `XDG_DATA_HOME`, `XDG_STATE_HOME` and `XDG_CACHE_HOME`, git's configuration of the folder alone, and no variable of a caller's session that starts with `FLUME_`, `SLUICE_`, `BOOM_`, `ROLLWAY_`, `HERDR_`, `REX_` or `CLAUDE_CODE_`.

#### Scenario: Each command's environment

- **WHEN** `examples:test` runs the script with `FLUME_AGENT`, `SLUICE_PLACE`, `BOOM_DRIVE`, `ROLLWAY_DRIVE`, `HERDR_ENV` and `CLAUDE_CODE_ENTRYPOINT` set
- **THEN** each stub's logged environment holds the four XDG folders under the run's folder and none of the six variables

#### Scenario: The person's git configuration

- **WHEN** `examples:test` runs the script with a home whose git configuration signs each commit with a program that fails
- **THEN** each commit of the run is made, and the run ends with exit 0

### Requirement: boom and Rollway run on the drive local

Each `boom` and `rollway` command that the script runs SHALL run on the drive `local`, which syncs nothing and reads no network.

#### Scenario: The drive of each command

- **WHEN** `examples:test` runs the script with `BOOM_DRIVE` and `ROLLWAY_DRIVE` naming another drive
- **THEN** each boom and Rollway command in the stubs' log runs on the drive `local`

### Requirement: The run's repository lands on a bare origin on disk

The script SHALL make a repository with `git init` and a bare origin on disk whose `HEAD` names `main`, and push its first commit to the origin's `main`. The first commit SHALL hold Flume's settings, which bind the place profile `git-worktree` and the merge queue `sluice` and declare the unit's kind, and sluice's settings, whose gate on `main` is one quick check that the README greets its reader.

#### Scenario: The repository that a kept run leaves

- **WHEN** `examples:test` runs the script with `--keep`
- **THEN** the run's folder holds a bare origin whose `HEAD` names `main`, and the first commit of its `main` holds `.config/flume.toml` with the two profiles and the kind, and `.config/sluice.toml` whose runner is `command` with the one check

### Requirement: boom proposes the claim as an agent and the person accepts it

The script SHALL make boom's store with `boom init`, which registers the person's key under the name `you`. It SHALL propose the invariant `the-readme-greets-its-reader` as an agent, with its provenance and no key, and accept the version that boom names with the person's key.

#### Scenario: The claim's commands

- **WHEN** `examples:test` runs the script with the stubs
- **THEN** the stubs' log holds `boom init`, then `boom propose invariant the-readme-greets-its-reader` with `--provenance` and no `--key`, then `boom accept the-readme-greets-its-reader@<version>` with the version that the propose stub gave

### Requirement: Rollway plans one bolt with one unit that names the claim

The script SHALL propose to Rollway one bolt in the repository `example/shop` with one unit of the kind that Flume's settings declare, whose claims name the accepted version. It SHALL approve the proposal that Rollway names with the person's key, and read the unit from `rollway --json plan`.

#### Scenario: The plan's commands

- **WHEN** `examples:test` runs the script with the stubs
- **THEN** the stubs' log holds `rollway --json propose` with a draft of one bolt and one unit whose claims are `the-readme-greets-its-reader@<version>`, then `rollway approve <proposal>` with the proposal that the stub gave, then `rollway --json plan`

### Requirement: The script launches the unit with Flume, as Rollway does

The script SHALL start its own `flume host`, attached to no cloud, and launch the unit with `flume launch`, by the unit's kind, name and words from Rollway's plan. Its stand-in line for the launch SHALL say that Rollway takes this step itself once Rollway asks Flume to run each unit (`flume-never-names-a-bolt@a9ad73ec942e`). It SHALL run the line that Flume prints for the stage's run, in the foreground of the person's terminal.

#### Scenario: The launch's commands

- **WHEN** `examples:test` runs the script with the stubs
- **THEN** the stubs' log holds `flume host`, then `flume launch` with the kind, name and words that the plan stub gave, then the run of the line that the status stub printed, and the output's `stand-in: ` line before `flume launch` names Rollway

### Requirement: The unit's stage is a command by default and Claude Code with --agent

By default, the kind's one stage SHALL be a command stage that writes the greeting into the README and commits it, so the run starts no agent and spends no tokens. With `--agent`, the stage SHALL be an agent's stage, and Flume's settings in the folder SHALL hold one account, `claude` in the person's own Claude Code home.

#### Scenario: The default stage

- **WHEN** `examples:test` runs the script with `--keep`
- **THEN** the kind's one stage in the first commit is a command stage, and Flume's settings in the folder name no account

#### Scenario: The agent's stage

- **WHEN** `examples:test` runs the script with `--agent` and `--keep`
- **THEN** the kind's one stage is an agent's stage, and Flume's settings in the folder hold one account whose program is `claude` and whose variables give no `CLAUDE_CONFIG_DIR`

### Requirement: The script shows the unit's commit merged on main

The script SHALL wait with `flume wait` until the stage is delivered and the place's submission has landed, which sluice does through the gate's one check. Then it SHALL print the origin's `main`, with the unit's commit on it, and the README that it holds, and exit 0.

#### Scenario: The merge

- **WHEN** `examples:test` runs the script with a Flume stub whose wait for the submission pushes a commit to the origin's `main`
- **THEN** the output holds that commit's subject and the README's greeting from the origin's `main`, and the script exits 0

### Requirement: The run stops what it started and removes its folder

The script SHALL stop each process that it started, `flume host` and sluice's host process, at its end, at a failed step and at an interrupt. It SHALL remove its folder unless `--keep` is given, and with `--keep` print the folder's path. A step that fails SHALL end the run with exit 1, naming the step and the words that its command gave.

#### Scenario: A run to its end

- **WHEN** `examples:test` runs the script to its end with no `--keep`
- **THEN** the run's folder is gone and no process that the run started is running

#### Scenario: A kept run

- **WHEN** `examples:test` runs the script with `--keep`
- **THEN** the output names the folder, the folder stays, and no process that the run started is running

#### Scenario: A failed step

- **WHEN** `examples:test` runs the script with a Rollway stub whose `approve` exits 1 with words
- **THEN** the script exits 1, names the step and the stub's words, removes its folder, and leaves no process that it started running

#### Scenario: An interrupt

- **WHEN** `examples:test` sends `TERM` to the script while the Flume stub waits for the stage
- **THEN** the script ends, removes its folder, and leaves no process that it started running

### Requirement: The help and the page name the touches

The script's help SHALL say what the run shows, what it needs, each flag, and that the run asks for three touches of the key, one for each of `boom init`, `boom accept` and `rollway approve`. `examples/README.md` SHALL show its own copy of the help, and say what the run reads of the person's: the key alone, and with `--agent` their Claude Code home, Anthropic's service and the tokens that it spends.

#### Scenario: The help

- **WHEN** `examples:test` runs the case `the-help` of `examples/cases/usage/`
- **THEN** the script exits 0 with the case's words, which name the three touches and the command that asks for each

### Requirement: boomdrive's README links to the example

boomdrive's `README.md` SHALL link to `examples/README.md` and say in one sentence what the example shows. Its writers keep what the page and the README say, since no task reads a Markdown file of the tree (`no-task-reads-markdown@a25dda6425d7`).

#### Scenario: The README's link

- **WHEN** a reader opens boomdrive's `README.md`
- **THEN** it links to `examples/README.md` with one sentence on what the example shows

### Requirement: The example is a moon project of its own

`examples` SHALL be a project of `.moon/workspace.yml` with its own `moon.yml` (`each-part-is-a-moon-project@561ca40fb85c`). Its `format`, `lint` and `typecheck` SHALL be tagged `check-fast` and `check-static`, and its `test` `check-fast` alone, each one command. No task SHALL sign, since a gate cannot touch a key, and a software key that sets the presence flag is the false mark that `timbers-key-store-decides-which-key-signs-and-an-ssh-key-is-the-fallback@c47c0f04b190` forbids.

#### Scenario: The project's tasks

- **WHEN** the boomdrive crate's rules test reads `examples/moon.yml`
- **THEN** `examples:format` runs shfmt, `examples:lint` shellcheck and `examples:typecheck` `BOOMDRIVE_MAC_SH -n`, each over the script and its test, tagged `check-fast` and `check-static`, and `examples:test` runs the script's test, tagged `check-fast` alone

### Requirement: The run marks each step that stands in for a piece not yet built

The script SHALL mark each of its four stand-ins where it takes it, with a comment and one line of output that starts `stand-in: `, each naming the step that replaces it and the claim it follows: `--drive local` and `--key`, under `Claim` before the first touch; the draft handed to `rollway propose`, under `Plan` before that command; and `flume launch` by hand, under `Launch` before that command.

#### Scenario: The run's stand-ins

- **WHEN** `examples:test` runs the script with the stubs
- **THEN** the output holds four lines that start `stand-in: ` and no other: the drive's, naming `a-tool-takes-the-named-drive-else-its-repositorys-else-the-default`, then the key's, naming `timbers-key-store-decides-which-key-signs`, under `Claim` before the first touch; the draft's, naming `a-planning-run-plans-new-work-by-reasoning-and-changed-work-by-cheap-packets`, under `Plan` before `rollway propose`; and the launch's, naming `flume-never-names-a-bolt`, under `Launch` before `flume launch`

### Requirement: The page marks each stand-in

`examples/README.md` SHALL mark each of the four stand-ins at the step that takes it, list the four in one table, each with the step that replaces it and the claim it follows, and say that the run prints a `stand-in: ` line at each. Its writers keep what the page says, since no task reads a Markdown file of the tree (`no-task-reads-markdown@a25dda6425d7`).

#### Scenario: The page's stand-ins

- **WHEN** a reader opens `examples/README.md`
- **THEN** the steps `Claim`, `Plan` and `Launch` each mark the stand-ins that they take, and one table lists the four, each with the step that replaces it and its claim
