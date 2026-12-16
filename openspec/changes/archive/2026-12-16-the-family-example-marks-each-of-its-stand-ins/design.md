# Design

## Context

See proposal.md for why. `examples/claim-to-main.sh` runs four steps, `Claim`, `Plan`, `Launch` and `Merge`, each under its heading, with the `boom`, `rollway`, `flume` and `sluice` that the set pins: boom `v0.39.0`, Rollway `v0.2.2`, Flume `v0.55.0` and sluice `v0.133.0`. Today the run's one mark of a stand-in is the line under `Launch`, "Rollway takes this step itself once it asks Flume to run each unit. Until then, the run takes it by hand.", which the test reads by its words.

What the four stand-ins stand in for, at those tags:

- **The drive.** boom and Rollway take their drive from `--drive`, else their variable, else `local`. The accepted rule is `--drive`, else the variable, else the drive that keeps the repository, else the host's default drive (`a-tool-takes-the-named-drive-else-its-repositorys-else-the-default@cd4a7477c082`, from `a-drive-is-the-same-with-or-without-the-cloud@055d3dfccbb2`: no drive is special).
- **The key.** `boom init` takes `--key` always, and `boom accept` and `rollway approve` take it or read the key of each tool's own settings (`boom-keeps-the-persons-key-in-its-own-settings@f39b91a12bda`, `rollway-keeps-the-members-key-in-its-own-settings@4396454e2f57`). The accepted rule for the whole system is that every command signs a person's act with the key that timber's key store holds for the person, and no tool keeps a list of a person's keys of its own (`timbers-key-store-decides-which-key-signs@3c79a1fb881d`).
- **The draft.** The run writes a draft of one bolt and one unit and hands it to `rollway propose`. A planning run plans new work in one reasoning session from the claims that are due (`a-planning-run-plans-new-work-by-reasoning-and-changed-work-by-cheap-packets@d65d32e41037`).
- **The launch.** The run calls `flume launch` with the plan's kind, name and words. Rollway asks Flume to run a unit from a branch that it names (`flume-never-names-a-bolt@a9ad73ec942e`).

## Goals / Non-Goals

**Goals:**

- A person who runs the example sees, at each stand-in, that it stands in, what replaces it and the claim that the replacement follows.
- A person who reads the script or the page finds the same four marks there.
- The test proves the four lines and where each falls.

**Non-Goals:**

- No step, command, flag, store or exit of the run changes. Only the lines that it prints change.
- The help and the case `the-help` stay as they are. The help's `Launch` line already names Rollway's step, and the help says what the run shows and needs, not how each step is built.
- The script's other citations, of the key and the gate, stay as they are.
- No stand-in is replaced here: each replacement is the work of the tool that the claim binds.

## Decisions

### 1. One line of output for each stand-in, where the run first takes it

The run prints each stand-in once, as one line that starts `stand-in: `, under the heading of the step that first takes it and before the command that it marks:

| Stand-in | Heading | Printed before |
|---|---|---|
| `--drive local` | `Claim` | the first touch line, before `boom init` |
| `--key` | `Claim` | the first touch line, after the drive's line |
| the draft handed to `rollway propose` | `Plan` | the draft's lines and `rollway propose` |
| `flume launch` by hand | `Launch` | `flume launch`, the line just before it |

The lines' words, each one line, each ending with the claim's name in parentheses:

```text
stand-in: each boom and rollway command names --drive local. Once each tool takes the host's default drive, the run names no drive (a-tool-takes-the-named-drive-else-its-repositorys-else-the-default).
stand-in: each act that your key signs names it with --key. Once each tool signs with the key that timber's key store holds for you, you name your key there once and no command takes --key (timbers-key-store-decides-which-key-signs).
stand-in: the run hands rollway propose a draft of the plan. Once a planning run proposes the plan from the accepted claims, the run hands Rollway no draft (a-planning-run-plans-new-work-by-reasoning-and-changed-work-by-cheap-packets).
stand-in: the run launches the unit with flume launch by hand. Once Rollway asks Flume to run each unit, Rollway takes this step itself (flume-never-names-a-bolt).
```

The launch's line takes the place of the line "Rollway takes this step itself once it asks Flume to run each unit. Until then, the run takes it by hand.", and moves from just under the heading to just before `flume launch`, the command it marks; `flume host` and `sluice daemon` run as a host's service manager runs them, which is no stand-in of the four.

`stand-in` is written in lowercase at the line's start, as the script's own `claim-to-main: ` lines are, so a reader can search the output for it.

Considered options:

1. A line before each command that carries a stand-in: nine lines for `--drive local` and `--key` alone, repeated on the same words.
2. One list of the four at the run's start, apart from the steps that take them.
3. One line for each stand-in where the run first takes it (chosen). The drive's and the key's lines say "each boom and rollway command" and "each act that your key signs", so they cover the commands under `Plan` too.

### 2. The claim that each mark follows

| Stand-in | Claim |
|---|---|
| `--drive local` | `a-tool-takes-the-named-drive-else-its-repositorys-else-the-default@cd4a7477c082` |
| `--key` | `timbers-key-store-decides-which-key-signs@3c79a1fb881d` |
| the draft | `a-planning-run-plans-new-work-by-reasoning-and-changed-work-by-cheap-packets@d65d32e41037` |
| `flume launch` by hand | `flume-never-names-a-bolt@a9ad73ec942e` |

- **The draft.** The unit's words cite `a-planning-run-is-one-kind-whose-stages-climb-the-ladder@af07e2abcd40`, which `a-planning-run-plans-new-work-by-reasoning-and-changed-work-by-cheap-packets@d65d32e41037` supersedes, and only an accepted version binds work. The mark follows the accepted one.
- **The key.** The unit's words cite no claim for the key. The mark follows `timbers-key-store-decides-which-key-signs@3c79a1fb881d`, the accepted rule for the whole system: the person's key is named once, in timber's key store, and every command signs with it. Not taken: `boom-keeps-the-persons-key-in-its-own-settings@f39b91a12bda` with `rollway-keeps-the-members-key-in-its-own-settings@4396454e2f57`. Each tool's own settings are built at the pinned tags, so they are no piece not yet built; they name the key once for each tool, not once; and `boom init` takes `--key` whatever boom's settings name.

The script and the page name each claim by its name alone, with no version, as a comment in code names a rule (`a-code-comment-says-its-point-or-names-a-claim@78105795d12c`), so a line stays true when a claim takes a new version.

### 3. The marks in the script

One function prints a stand-in's line:

```sh
# Prints the line that marks a step of the run that stands in for a
# piece of the family not yet built: what the run does, the step that
# replaces it, and the claim that the step follows.
stand_in() {
  echo "stand-in: $*"
}
```

Each of the four calls has a comment above it that says what the run does in place of what, the step that replaces it, and the claim by its name. The comment above the `Plan` step says that its `rollway` commands take `--drive local` and `--key` as the stand-ins marked under `Claim`. The script's head comment says that four of the run's steps stand in for pieces of the family not yet built, and that the run says so at each.

### 4. The page

`examples/README.md` gains:

- under **What the run shows**, before the steps, one sentence: four of the run's steps stand in for pieces of the family not yet built, the run prints a `stand-in: ` line at each, and the table below lists them;
- in **Claim**, a sentence that `--drive local` and `--key` are stand-ins, for each boom and Rollway command of the run;
- in **Plan**, a sentence that the draft is a stand-in;
- in **Launch**, the sentence that the launch by hand is a stand-in, which Rollway takes itself once it asks Flume to run each unit, in place of the sentence "Rollway takes this step itself once it asks Flume to run each unit: until then, the run takes it by hand.";
- a section after **What the run shows**, **What stands in for what is not built yet**, with one table of the four: the stand-in, the steps that take it, the step that replaces it, and the claim it follows, by name.

The page says in its own words what each line says. It shows no copy of the lines, since an example that a test checks is a file of its own that a page copies (`an-example-a-test-checks-is-a-file-of-its-own@9fe991f68f2c`), and the test reads the lines' marks, not their words. No task reads the page (`no-task-reads-markdown@a25dda6425d7`).

### 5. The test

`examples/check-claim-to-main.sh` gains the scenario "The run's stand-ins", under each shell as every scenario runs. It runs the script with the stubs and reads, from the output in order, each heading line, each `stand-in: ` line with the claim in its closing parentheses, the first touch line, `$ rollway --json --drive local propose` and `$ flume launch`, and compares the whole sequence with:

```text
Claim a-tool-takes-the-named-drive-else-its-repositorys-else-the-default
Claim timbers-key-store-decides-which-key-signs
touch
Plan a-planning-run-plans-new-work-by-reasoning-and-changed-work-by-cheap-packets
propose
Launch flume-never-names-a-bolt
launch
```

So a fifth line, a missing one, a wrong claim or a line out of place fails it. The claim is read whole from its parentheses, since `timbers-key-store-decides-which-key-signs` begins the name of the claim it superseded.

The scenario "The launch's commands" reads Rollway from the line just before `$ flume launch`, which starts `stand-in: `, in place of the words "Rollway takes this step itself" anywhere in the output.

## Risks / Trade-offs

- [A stand-in's replacement is built and the mark stays.] → Each mark names the claim that its replacement follows, so the change that builds the replacement into the example finds the mark by the claim's name, and the test's sequence fails once the line goes.
- [Four more lines in a run's output.] → One line for each stand-in, at its step, where the reader meets it.
- [The key's mark follows a rule that the pinned boom and Rollway do not carry yet.] → That is what a stand-in marks: the line names the step that replaces `--key` and the claim, and the run signs as it does today.
