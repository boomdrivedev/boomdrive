# One claim from Boom to main

`claim-to-main.sh` shows the tools of boomdrive's set at work together,
in one run on a throwaway repository. boom keeps a claim, Rollway plans a
unit of work on it, Flume launches the unit, and sluice lands its commit
on `main`. Your own security key signs your part, with a touch for each
act. You run it by hand: no gate runs it, since no gate can touch a key.

    sh examples/claim-to-main.sh

The script reads no other file of this repository, so a copy of it alone
runs too.

## What the run shows

The run makes one folder, and keeps all it makes there: each tool's
settings and stores, git's settings, a repository `shop` and its origin,
a bare repository on disk. The repository's first commit holds Flume's
settings, which declare the unit's kind, `greet`, and sluice's, whose
gate on `main` is one check that the README greets its reader. The run
prints the version of each command it takes, then runs four steps, each
under its heading. In four places the run stands in for a piece of the
family not yet built: it prints a line that starts `stand-in: ` at each,
and the table under **What stands in for what is not built yet** lists
them.

**Claim.** boom proposes the claim `the-readme-greets-its-reader` as an
agent, with its provenance and no key, and your key accepts the version
that boom names. Its store is on the drive `local`, which syncs nothing.
`--drive local` and `--key` are stand-ins, here and in each Rollway
command of the run: once each tool takes the host's default drive, the
run names no drive, and once each signs with the key that timber's key
store holds for you, you name your key there once and no command takes
`--key`.

    boom --drive local init --person you --key <your key>
    boom --json --drive local propose invariant the-readme-greets-its-reader "The README greets its reader." --provenance <the script's words>
    boom --drive local accept the-readme-greets-its-reader@<version> --key <your key>

**Plan.** Rollway takes a draft of one bolt, `greet-the-reader`, in
`example/shop`, with one unit, `greet`, of the kind `greet`, which names
the claim. Your key approves the proposal that Rollway names, and the
plan gives the unit queued. The draft is a stand-in: once a planning run
proposes the plan from the accepted claims, the run hands Rollway no
draft.

    rollway --json --drive local propose <the draft>
    rollway --drive local approve <proposal> --key <your key>
    rollway --json --drive local plan

**Launch.** The run starts its own `flume host`, attached to no cloud,
and sluice's host process, as a host's service manager runs them. Flume
launches the unit by the kind, name and words that the plan gives. The
launch by hand is a stand-in: once Rollway asks Flume to run each unit,
Rollway takes this step itself. Flume makes the place ready and
prints the line that runs its stage, and the run runs the line in your
terminal.

    flume host --every 2s &
    sluice daemon &
    flume launch --kind greet --name greet --brief <the unit's words> --recipient you
    flume status greet--greet --json

**Merge.** Flume waits for the stage to deliver its commit and for the
place's submission, which sluice lands on `main` through the gate's one
check. The run prints the origin's `main`, with the unit's commit on it,
and the README that greets its reader.

    flume wait greet--greet --stage 'main.greet#1/1' --recipient you --confirm --timeout 10m
    flume wait greet--greet --submission --recipient you --confirm --timeout 10m

At its end the run stops the processes it started and removes its
folder, and the scratch that sluice keeps of the run's repository under
`/tmp/sluice-<uid>`. `--keep` keeps both, and prints the folder's path.
A step that fails ends the run with exit 1, naming the step and its
command's words.

## What stands in for what is not built yet

Four things the run does stand in for steps of the family that no tool
of the set takes yet. The run marks each where it first takes it, with
the step that replaces it and the claim in Boom that the step follows.

| Stand-in | Steps that take it | The step that replaces it | Claim |
|---|---|---|---|
| `--drive local` on each boom and Rollway command | Claim, Plan | each tool takes the host's default drive | `a-tool-takes-the-named-drive-else-its-repositorys-else-the-default` |
| `--key` on each act that your key signs | Claim, Plan | each tool signs with the key that timber's key store holds for you, which you name there once | `timbers-key-store-decides-which-key-signs` |
| a draft of the plan handed to `rollway propose` | Plan | a planning run proposes the plan from the accepted claims | `a-planning-run-plans-new-work-by-reasoning-and-changed-work-by-cheap-packets` |
| `flume launch` by hand | Launch | Rollway asks Flume to run each unit | `flume-never-names-a-bolt` |

## What it needs

- The set's `boom`, `rollway`, `flume` and `sluice` on your `PATH`, and
  git. A host with the set has them. Anywhere with Nix, a shell gives
  them for one run:

      nix shell github:boomdrivedev/boomdrive#boom github:boomdrivedev/boomdrive#rollway github:boomdrivedev/boomdrive#flume github:boomdrivedev/boomdrive#sluice

- OpenSSH's `ssh-keygen` with security-key support, which boom and
  Rollway sign with.
- A security key with an `sk-` key on it, of the type
  `sk-ssh-ed25519@openssh.com` or `sk-ecdsa-sha2-nistp256@openssh.com`.
  `--key` names its public key, by default `~/.ssh/id_ed25519_sk.pub`.
  boom and Rollway take no other key, and each of their signatures
  carries the touch.
- With `--agent`, Claude Code, `claude`, signed in.

## Its help

    usage: claim-to-main.sh [--key <path>] [--agent] [--keep]

    Shows boom, Rollway, Flume and sluice take one claim to main, on a
    throwaway repository, with the commands of boomdrive's set on your PATH:

      Claim   boom proposes the claim the-readme-greets-its-reader as an
              agent, and you accept it.
      Plan    Rollway plans one unit that names the claim, and you approve
              the plan.
      Launch  Flume launches the unit and runs its stage. Rollway takes this
              step itself once it asks Flume to run each unit.
      Merge   sluice lands the unit's commit on main through the gate's one
              check.

    It needs git, boom, rollway, flume and sluice on your PATH, OpenSSH's
    ssh-keygen with security-key support, and a security key with an sk- key
    on it. With --agent, it needs Claude Code, claude, signed in.

    Your key signs three acts. Each asks for one touch, and for the key's PIN
    where the key asks for one:

      1. boom init         registers your key in the run's own Boom store
      2. boom accept       accepts the claim
      3. rollway approve   approves the plan

    Flags:
      --key <path>  the public key of your security key, of the type
                    sk-ssh-ed25519@openssh.com or
                    sk-ecdsa-sha2-nistp256@openssh.com
                    (by default ~/.ssh/id_ed25519_sk.pub)
      --agent       Claude Code makes the change in the unit's stage, and
                    spends tokens; by default a command makes it
      --keep        keeps the run's folder and prints its path
      --help        prints this help

    The run reads nothing of yours but the key, and with --agent your Claude
    Code home. It keeps all it makes in one folder, which it removes at its
    end.

## The three touches

Your key signs three acts of the run, and each asks for one touch. A key
that requires verification asks for its PIN at each touch too. Before
each, the run says that the key waits for a touch and what the touch
signs.

| Step | Command | What the touch signs |
|---|---|---|
| Claim | `boom init` | the first entry of the run's Boom store, which registers your key as the person `you` |
| Claim | `boom accept` | your accept of the claim |
| Plan | `rollway approve` | your yes on the plan's proposal |

`boom propose` and `rollway propose` run as an agent's, with no key.

## What the run reads of yours

The run reads nothing of yours but the key: it makes no key, writes
nothing to the key, and reads no other key, store, settings, forge or
network of yours. Each command takes the run's own XDG folders and git's
settings of the run's folder alone, and none of your session's
variables of Flume, sluice, boom, Rollway, herdr, Rex or Claude Code.
Your home stays yours, since `ssh-keygen` reads the key through it.

By default a command makes the unit's change, so the run starts no
agent and spends no tokens. With `--agent`, Claude Code makes it, in
your own Claude Code home:

- it reads your Claude Code home and its sign-in, and sends the stage's
  prompt to Anthropic's service;
- it spends the tokens of the stage's session on your account;
- it runs in your terminal, where Claude Code first asks whether you
  trust the place's folder, a folder of the run's; once it has committed
  the greeting, end its session, and the run goes on to the merge.
