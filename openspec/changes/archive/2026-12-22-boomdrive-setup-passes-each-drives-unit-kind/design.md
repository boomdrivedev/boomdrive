# Design

## Context

- `drive_set` in `crates/boomdrive-crew/src/setup.rs` builds every argument setup gives `crew drive set`, and `set_up` is its only caller outside tests. Setup sets up one drive a run, so a flag put there reaches each drive set up.
- `crew drive set` takes `--unit-kind` once, required and with no default: `change`, or a kind's identity, `<source>/<name>@<version>`. It writes the value as `unit_kind` in the drive's entry. crew's teams file stays at version 6, the version `held` reads.
- `held` reads back from crew's file the answers a person gives setup: the blueprints, each role's runs and the review. The unit kind is not one of them.

## Goals / Non-Goals

**Goals:**

- Every drive set up by `boomdrive setup` has an entry that names its unit kind.

**Non-Goals:**

- A choice of another kind through setup.
- The entries that crew's host module or a machine's own configuration writes, which each names itself.
- A check of crew's version before crew runs.

## Decisions

### 1. `drive_set` puts the flag, from one constant

`drive_set` puts `--unit-kind` and `change` right after `--review` and before each `--repositories`, where crew's own usage names it. The value is a constant, `UNIT_KIND`, beside `STANDING` and `REVIEW`, whose comment names `crew-launches-each-unit-as-the-kind-its-drive-entry-names`. The entry then says what crew launched before the key existed, so no drive's work changes.

Not taken: a field of `Settled`, since nothing asked or held settles the value.

### 2. Setup always passes `change`, whatever crew's file holds

The value is setup's own at every run, as the host, the session and the folder are. No setup flag names another kind, so there is no answer to keep. A drive that is to launch another kind is a change of its own, which gives setup the flag and has `held` read it.

Not taken: reading `unit_kind` back as `--runs` is. It would keep a value that setup has no way to give.

### 3. crew's refusal of the flag is carried as any other

A crew older than the flag refuses it as an argument it does not take. Setup already refuses with crew's words, writes no runner file and loads no agent (the setup spec, "crew is never given --flume, and its answer is carried"), so nothing is added for it.

### 4. No claim is proposed

The change carries out an accepted claim and makes no rule that guides other work (`boom-holds-an-invariant-or-a-decision-only-where-it-guides-other-work`).

## Risks / Trade-offs

- [A crew that requires the flag beside a runner that does not pass it, or the reverse, refuses every setup] → The two ship in one set: crew's flake pins the runner it gives (`boomdrives-flake-builds-the-runner-for-crews-flake`), so it takes this runner's release with the crew that takes the flag.
- [A `unit_kind` edited by hand in crew's file is `change` again after the next setup] → Accepted: on such a Mac `crew drive set` writes the entry from setup's flags, and setup names one kind.

## Migration Plan

A Mac set up before this change has an entry that names no `unit_kind`. Setup run again there, with the release that holds both, writes it. Rolling back is taking the earlier set, its crew and its runner together.
