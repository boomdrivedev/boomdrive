# Each tool is tested on what the other tool prints

The tools of the set call each other and read the JSON that comes back.
When a tool changes what it prints, a test tells the tools that read it,
before a person finds out. This page holds the recipe, how to run the
check, and the list of who reads what.

## The recipe

1. **The tool that prints keeps its answers.** Its repository holds a
   folder `answers/`, one file for each answer that another tool reads,
   refusals too. Each file holds the bytes that the command printed and
   nothing else. Its own code makes the files, and its own test fails
   when a file and the code differ. sluice's `crates/sluice/tests/docs/check/`
   has this form today.

   ```text
   answers/
     sends/two-notes.json          the command exited 0
     sends/refused.exit-2.json     it exited 2
     wait/accepted.json
     wait/dropped.exit-4.json
   ```

2. **The tool that reads uses its real reader.** Its test takes that
   folder from its pinned input, never a copy, and gives each file to the
   function that reads the answer in the program. A refusal reads where
   the reader gives back the reason that the file holds.
3. **This repository tests the set.** Before a set of versions goes to a
   computer, `boomdrive-answers:test` gives the answers of the tools that
   `flake.lock` pins to the readers that it pins. A move of either pin
   runs it again. A failure names the reader, the file, the tool and the
   field:

   ```text
   page 1.2.0 does not read sends/two.json of boom 0.48.0, at the field sends[].mood: unknown field `mood`, expected `entry` or `person`
   ```

The check finds the field by a trial: it takes each field out of the
answer in turn, and names the one without which the reader reads it. A
field that the tool no longer prints can't be found so. The check then
names the field that the reader's own words name, as serde's "missing
field `head`" does, and says so where they name none. So a reader keeps
serde's words in its refusal.

## Run it

```sh
sluice exec main -- moon run boomdrive-answers:test
```

## Add a pair

1. Write `nix/<reader>-reads-<tool>.rs`, a program inside the reader's own
   crate that calls its real reader, as `nix/flume-reads-boom.rs` does. It
   takes the folder and the tool's version, and prints one line for each
   file: `{"file": "sends/none.json", "refused": null}`, or the reader's
   words in `refused`.
2. Build it from the reader's pinned source, as `nix/flume-programs.nix`
   does, and give its path in `devenv.nix` as
   `BOOMDRIVE_SET_<READER>_READS_<TOOL>`.
3. Add its test to `tests/set.rs`, with each command that the reader
   reads, and the variable to the `test` task's inputs in `moon.yml`. A
   command with no answer in the folder fails the test.

The pair that stands is Flume over Boom: `query`, `sends` and `wait`, the
commands that the set's Flume reads. The set's Boom keeps no `answers/`
yet, so `tests/common/boom.rs` makes the same folder: it writes the
example ledgers that Boom publishes in `examples/` into a scratch store,
and the set's own Boom answers from it. Once Boom keeps the folder, the
test takes it, and that file's other half goes.

## Who reads what

Read from the code of each repository's `main` on 2026-12-30: boom
`99d87b0ca1ed`, flume `e09af80ebbfa`, sluice `7e81c1adf603`, timber
`92278227545d`, millpond `8ec798d97c56`, rollway `8e0ac593a4ed`,
headwater `4d0d7faaec97`, weir `fdcd883c917d`. A line number is of that
commit. `--json` is left out of each call below, and each has it unless
the row says otherwise.

### Boom's answers

| Reader | Call | Where it asks, and where it reads |
|---|---|---|
| Flume | | `crates/flume/src/profiles/claims/boom/mod.rs` |
| | `boom --version`, one line of text | asks :284, reads `version_of` :309 |
| | `boom query` | asks :748, reads `Queried` :366 |
| | `boom wait --origin`, `boom wait -- <version>` | ask :763, :777, read `round_of` :647 |
| | `boom sends --after` | asks :833, reads `sends_of` :485 |
| | `boom intents` | asks :842, reads `IntentsAnswer` :504 |
| | `boom intent show` | asks :849, reads `IntentAnswer` :518 |
| | `boom show <version>` | asks :703, :791, reads `Proposed` :583, `ShowAnswer` :575 |
| | `boom withdraw` | asks and reads from :798 |
| | a refusal of each | `reason_of` :353 |
| Millpond | `boom intents` | `crates/millpond/src/intents.rs`: asks :73, reads `read` :81 |
| | `boom intent propose` | the same file, :120: reads its exit and its refusal, not its answer |
| | `boom sends --after` | `crates/millpond/src/notes.rs`: asks :162, reads `read` :171 |
| Rollway | | `crates/rollway-command/src/boom.rs`, each read where it is asked |
| | `boom show <claim>`, `boom show <version>` | :111, :324, :334, :423, :439, :480, :486, :576; `commands/ask.rs:445` |
| | `boom intent show` | :342 |
| | `boom log` | :374 |
| | `boom repo show` | :631; `commands/ask.rs:578` |
| | `boom query --repository` | :640; `commands/ask.rs:437` |

Flume also puts the text of `boom rules` into an agent's context, as a
repository's `.config/flume.toml` asks, and reads no field of it.

### Flume's answers

| Reader | Call | Where it asks, and where it reads |
|---|---|---|
| Millpond | | `crates/millpond/src/send.rs` |
| | `flume launch` | asks :58, :80; the refusal reads at `refusal` :109 |
| | `flume list --all` | `Places::read` :163 |
| | `flume status <place>` | `Places::of` :191 |
| | `flume clone` | asks :338, reads `clone_in` :348 |
| Rollway | | `crates/rollway-command/src/flume.rs`, each read where it is asked |
| | `flume launches --after` | :837, reads `Records` :67 |
| | `flume clone` | :855; `commands/ask.rs:661` |
| | `flume status <place>` | :892 |
| | `flume status <place> --line` | :922 |
| | `flume status --binding` | :946 |
| | `flume list` | :1076 |
| | `flume drop`, with no `--json` | :1105 |
| | `flume done` | :1118 |
| | `flume retry --submission` | :1128 |
| | `flume store` | :1202, :1240 |
| | `flume amend` | :1307 |
| | `flume merge` | :1348 |
| | `flume launch` | :1397; `commands/ask.rs:707` |

### sluice's answers

| Reader | Call | Where it asks, and where it reads |
|---|---|---|
| Flume | | `crates/flume/src/profiles/merge_queue/sluice/`, `mod.rs` unless named |
| | `sluice equip --at` | asks :1433, reads `equipped` :1447 |
| | `sluice branch create`, `sluice branch delete` | ask :2174, :2202 |
| | `sluice host`'s hello, on its socket | `ask.rs:100` |
| | the ask `submit` | asks `ask.rs:292`, reads `submitted` :1490 |
| | the ask `submit` with `status` | asks `ask.rs:343`, reads `request_of` :1082 |
| | the asks `claim`, `release-claim` | `ask.rs:349`, :354 |
| | the asks `inbox`, `confirm` | ask `ask.rs:362`, :374, read :1861, :1957 |
| | the ask `withdraw` | asks `ask.rs:393`, reads :1800 |
| | the ask `forecast` | asks `ask.rs:408`, reads `forecast_of` :858 |
| | the ask `overview` | asks `ask.rs:433`, reads `bases_of` :818, `copies_in` :836 |
| | the ask `status` | asks `ask.rs:438`, reads `outcome` :468, `key_held` :931, `state` :1271 |
| | the ask `subscribe` | asks `subscription.rs:301`, reads `reading` :109 |
| | the ask `refresh` | asks `ask.rs:424`, reads `../../fetcher/sluice/mod.rs:149`, :194 |
| Millpond | `sluice overview` | `crates/millpond/src/send.rs:378` |
| | `sluice status <branch> --all` | the same file, :396 |
| Rollway | `sluice withdraw` | `crates/rollway-command/src/sluice.rs:33` |
| | `sluice status <id>` | the same file, :53 |
| Timber | `sluice check` | `crates/timber-command/src/profiles/landing/sluice/asks.rs`: asks :71, reads `Document` :26, `Failure` :41 |

Timber also reads the signed run records that sluice writes under
`refs/sluice/` in git, `crates/timber-command/src/profiles/landing/sluice/records.rs`.
They are a stored form, and no command prints them.

### Timber's answers

| Reader | Call | Where it asks, and where it reads |
|---|---|---|
| Rollway | | `crates/rollway-command/src/timber.rs` |
| | the questions of `timber/drive-store.sock` | :37, read :272, :445 |
| | the same by command, `timber ledger entries` among them | :84, read :282 |
| | `timber ledger head` | :207, read :212 |
| Headwater | the question `versions` of `drive-store.sock` | `crates/headwater-lookups/src/timber.rs`: asks :207, reads `ok` :651, `one_form` :696, `head_of` :458, `notes_of` :713, `breaks` :731 |

Rollway holds a file of timber's answers to its reader today,
`crates/rollway-command/tests/timber/answers.json`, which timber's own
program made.

### Millpond's and headwater's answers

| Reader | Call | Where it asks, and where it reads |
|---|---|---|
| Flume | `millpond settings` | `crates/flume/src/profiles/inbox/millpond/mod.rs:182` |
| | `millpond status` | the same file, :199 |
| | `millpond settings --set` | the same file, :216 |
| Millpond | `headwater capture`, the lines of weir's capture contract | runs an adapter's declared command, `crates/millpond/src/run.rs`; the declaration is headwater's `plugins/boomdrive/adapter.toml:11` |

### Flume and the kinds of the other tools

Flume runs the commands that these kinds declare, `timber apply` and
`timber publish`, `rollway planning` and `headwater bump`. It keeps what
they print and reads their exit. No reader of a field of their output was
found.

### What was not found

- No call from Boom to another tool of the list.
- No reader in sluice of another tool's answer. sluice runs the push that
  its policy names, such as `timber push <folder>`, and no reader of what
  it prints was found.
- No call from weir to another tool. The tools share its crates.
- No reader of Rollway's answers in the seven other tools.
- No herdr plugin or Claude Code plugin that reads another tool's
  answers. Each reads its own.

The search was for each tool's program name and socket in the sources and
the plugins. A call whose program comes from a setting alone is found only
where its default names the tool.

`host.toml` is a file that Flume writes and the other tools read. The
runner's tests hold that pair, `crates/boomdrive/tests/host_toml.rs`. The
runner in this repository also reads `flume status`, `flume launch` and
`flume confirm` (`crates/boomdrive/src/flume.rs:375`, :398, :507),
sluice's `status` and `preview` (`crates/boomdrive/src/sluice.rs:225`,
:230) and `millpond tick` (`crates/boomdrive/src/millpond.rs:62`).
