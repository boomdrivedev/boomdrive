# Spec Delta

## ADDED Requirements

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

## MODIFIED Requirements

### Requirement: The script launches the unit with Flume, as Rollway does

The script SHALL start its own `flume host`, attached to no cloud, and launch the unit with `flume launch`, by the unit's kind, name and words from Rollway's plan. Its stand-in line for the launch SHALL say that Rollway takes this step itself once Rollway asks Flume to run each unit (`flume-never-names-a-bolt@a9ad73ec942e`). It SHALL run the line that Flume prints for the stage's run, in the foreground of the person's terminal.

#### Scenario: The launch's commands

- **WHEN** `examples:test` runs the script with the stubs
- **THEN** the stubs' log holds `flume host`, then `flume launch` with the kind, name and words that the plan stub gave, then the run of the line that the status stub printed, and the output's `stand-in: ` line before `flume launch` names Rollway
