# Verify

The work on `change/the-family-example-marks-each-of-its-stand-ins`, at
`eef4c084`, holds the change: the checks pass, OpenSpec reads every task
done and the change valid, and the work meets each requirement and
scenario of its spec.

## Checks

`sluice exec bolt/the-family-example-marks-its-stand-ins`, run once with
no command, read the bolt at `80f5d60` and ran the checks that the
head's changes affect:

| Task | Outcome |
|---|---|
| `examples:format` | passed |
| `examples:lint` | passed |
| `examples:typecheck` | passed, macOS's `/bin/sh` reads the example and its test |
| `root:format` | passed, 864 files, 0 changed |

sluice recorded the 4 results for `eef4c08`. The bolt's gate runs
`check-static` alone, so `examples:test` is in no gate. Its last run in
this place, from the apply stage, exited 0 at 01:25:44 on 2026-12-16,
with the script and test as `31d45ed0` holds them. Since then only
comments of `examples/claim-to-main.sh` (`30070dd5`) and
`examples/README.md` (`eef4c084`) changed, so no line that the test
reads changed.

## OpenSpec

- `openspec instructions apply --change the-family-example-marks-each-of-its-stand-ins --json`:
  state `all_done`, 3 of 3 tasks complete (1.1, 1.2, 2.1).
- `openspec validate the-family-example-marks-each-of-its-stand-ins --strict`:
  "Change 'the-family-example-marks-each-of-its-stand-ins' is valid".

## Requirements and scenarios

### The run marks each step that stands in for a piece not yet built

Met. `examples/claim-to-main.sh` gains `stand_in`, which prints
`stand-in: ` and its words, and calls it four times, each with a
comment above it that says what the run does in place of what, the step
that replaces it and the claim by its name:

- the drive's and the key's, under `heading Claim`, before
  `signed ... boom --drive local init`, whose line is the first touch;
- the draft's, under `heading Plan`, before the draft and
  `ask rollway --json --drive local propose`;
- the launch's, under `heading Launch`, just before
  `run flume launch`, with nothing printed between them.

Each line's words are design.md decision 1's, word for word, and each
ends with its claim's name in parentheses, with no version. The head
comment says four of the run's steps stand in and the run says so at
each; the `Plan` comment says its `rollway` commands take
`--drive local` and `--key` as the stand-ins marked under `Claim`.

**Scenario: The run's stand-ins.** Met. `examples/check-claim-to-main.sh`
gains it under each shell: it reads the headings, each `stand-in: `
line with its claim whole from its closing parentheses, the first touch
line, `$ rollway --json --drive local propose ` and `$ flume launch `,
and compares the whole sequence with design.md decision 5's, so a fifth
line, a missing one, a wrong claim or a line out of place fails it.

### The page marks each stand-in

Met. `examples/README.md` says under **What the run shows** that the run
prints a `stand-in: ` line in four places; **Claim** marks `--drive local`
and `--key`, for its commands and each Rollway command; **Plan** marks
the draft; **Launch** marks the launch by hand, in place of the old
sentence; and **What stands in for what is not built yet** lists the
four in one table, each with the steps that take it, the step that
replaces it and its claim by name, with no copy of the run's lines. The
page's copy of the help is unchanged.

**Scenario: The page's stand-ins.** Met, by reading the page.

### The script launches the unit with Flume, as Rollway does (modified)

Met. The old line under `Launch`, "Rollway takes this step itself once it
asks Flume to run each unit. Until then, the run takes it by hand.", is
gone, and the launch's stand-in line, just before `flume launch`, names
Rollway and `flume-never-names-a-bolt`. `flume host`, `flume launch` and
the stage's line run as before.

**Scenario: The launch's commands.** Met. The test reads the line just
before `$ flume launch ` and passes only when it starts `stand-in: ` and
names Rollway, beside the log's order of `flume host`, `flume launch`
and the stage's line.

## Claims

The four marks name claims that Boom holds accepted:
`a-tool-takes-the-named-drive-else-its-repositorys-else-the-default@cd4a7477c082`,
`timbers-key-store-decides-which-key-signs@3c79a1fb881d`,
`a-planning-run-plans-new-work-by-reasoning-and-changed-work-by-cheap-packets@d65d32e41037`
and `flume-never-names-a-bolt@a9ad73ec942e`. The script and page name
each by its name alone, as `a-code-comment-says-its-point-or-names-a-claim`
asks.
