# Design

## Context

See proposal.md, Why. The runner chooses each launch's drive at the offer's turn in `crates/boomdrive/src/carry.rs`: `Clones::drive_of` gives the configured drive that keeps the launch's repository, `Links::cloud_drive` gives its `cloud_id` or its link, and `attached::target_in` gives `Target::Cloud` where an attachment read now names that id, else `Target::Unattached` or `Target::Local`, whose `id()` is `local`. `Unattached::read` says the line of an unattached `cloud_id` once while it stands. Nothing of the choice leaves the runner but the `--drive` of each `flume launch`.

At each pull the runner hands the control plane its hello. The hello's `drives` names each drive of the configuration with its kept repositories. crew's implementation keeps the latest hello's `drives` and writes the partition's drive's repositories in `repositories.rec` at every write of `<label>/runner/<host>`. The hosted implementation takes only some fields of the hello into its protocol's hello, and `drives` is not among them.

Claims this design relies on:

- `a-launch-goes-to-the-cloud-drive-its-repositorys-drive-names`: the rule that chooses each launch's drive. This change reports the rule's result and changes the rule in nothing.
- `a-places-drive-is-the-one-its-launch-names` and `a-host-that-is-not-attached-serves-one-drive-named-local`: a place's drive is the id its launch names, `local` among them, so the id the launch names is the whole answer to where a drive's places go.
- `a-tools-file-is-written-only-by-its-own-module-by-hand-or-by-a-local-layer`: the runner writes its own branch and no file of another tool's. Another tool reads the runner's report, and the runner writes nothing for that tool.
- `no-drive-delays-another-drives-work`: each part reads the targets in its own pull, and no part waits on another for them.
- `one-accounts-connection-carries-only-that-accounts-work`: the hosted hello stays as it is, so no account's connection carries another account's drives.
- `the-crew-control-plane-runs-crews-command-after-a-report`: that command runs only where a write changes a `Place`. A change of `drive.rec` alone runs nothing.

The design makes one decision, which it proposes to Boom as the claim `the-runner-reports-the-drive-each-of-its-drives-launches-go-to`: the runner reports, in its hello and on each partition's runner branch, the drive that each drive's launches go to, and another tool reads it there and chooses no drive of its own.

## Goals / Non-Goals

**Goals:**

- A tool that reads a crew partition's runner branch reads the drive that the partition's launches go to, exactly as the runner's launches name it.
- The hello and a launch read the target by one function, so they cannot drift apart.

**Non-Goals:**

- A change to the rule that chooses the drive, to the links, or to the lines that the runner says of a link or of an unattached `cloud_id`.
- The hosted protocol. Its hello does not carry the targets, and its version does not change.
- crew's reading of `drive.rec`. crew holds the descriptor and reads the file in a change of its own.
- Each launch's drive in the report. A drive's target is the drive's, and a drive with no launch has a target too.

## Decisions

### Decision 1: The hello carries each drive's target, and crew's implementation writes it on the branch

The runner reports the target through the one interface it reaches a control plane by (the control-plane-interface spec). The hello gains `targets`, a map from each configured drive's name to the id that its launches name: a cloud drive's id, or `local`. The hello is the runner's whole word to its control plane at each pull, and it already names each drive's repositories, so the target of each drive sits beside them.

Considered and not taken:

1. crew's implementation reads the configuration, the links file and `host.toml` and applies the rule itself. The implementation would make a second choice, which is the thing the brief removes. It would also reach past the interface into the runner's own state.
2. The report names each launch's drive. A drive with no launch would name none, and a reader would collect a drive's target from its launches.
3. A file in the runner's data directory. A tool on another host, such as crew reading the state repository, cannot read it.

### Decision 2: One reading gives a drive's target, for the launch and for the hello

`carry.rs` gains one function that gives a configured drive's `Target` from the drive, its `cloud_id`, the `Links` and the attachments read once: `Links::cloud_drive`, then `attached::target_in`. The offer's turn calls it for the launch's drive, as it reads the target today. The pull calls it for each drive of the configuration, over the attachments it reads at the pull, and puts each `Target::id()` in `hello.targets`. `Clones` gains `configured()`, each drive of the configuration with its `cloud_id`, in the configuration's order, from `Configured` and from the tests' `FakeClones`.

The hello's reading says no line of an unattached `cloud_id`. `Unattached::read` stays at the launch alone, so the lines of the work-into-flume requirement "A cloud id no attachment names is said once while it stands" are said as before. A link that the hello's reading makes says its line, once, as every link does.

The pull reads the attachments once, and each launch reads them again at its turn. An attach between the two can make one pass's hello name `local` and its launch name the cloud drive. The next pull's hello names the cloud drive. Reading the attachments once for the whole pass was not taken, since an attach made while the runner runs reaches the next launch today (work-into-flume, "An attachment made while the runner runs").

### Decision 3: `drive.rec` holds one `Drive` record for the partition's drive

crew's implementation writes `drive.rec` at every write of the runner's branch, as it writes `repositories.rec`: at a report, from the targets of the partition's latest pull, and at a pull that claims or withdraws, from the hello it was handed. The file holds one `Drive`: the partition's label as `Drive`, and the hello's target of that drive as `Target`. Where the hello names no drive by the label, or no target of it, the file is the descriptor alone. The descriptor, which this repository proposes for crew to hold, as it proposes `previews.rec`'s and `unleased.rec`'s:

```
%rec: Drive
%doc: The drive of the runner's configuration that the branch's label names, and the drive its launches go to: a cloud drive's id where an attachment of the host names it, else local.
%key: Drive
%mandatory: Drive Target
%allowed: Drive Target
```

A write's commit names `drive <label>` where it adds, changes or removes the record, after `repositories` and before `previews` in the order that `write::what` names the files. `read::FILES` names `drive.rec`, so each write compares the file with the tip's, and a branch without the file gains it at the first write after the upgrade.

Considered and not taken:

1. A `Drive` field in `runner.rec`, or a `Target` field in each `Repository` of `repositories.rec`. Both descriptors are crew's own, byte for byte, and crew's reader holds them. A new file changes nothing that crew reads today.
2. Every drive of the hello on every branch. A branch is its partition's drive's, as `repositories.rec` names only that drive's repositories. Another drive's target is on that drive's own branch.
3. Writing `drive.rec` only where a target is or was, as `previews.rec` is. A branch whose drive goes to `local` would then hold nothing, and a reader could not tell `local` from a runner of an earlier release.

### Decision 4: The interface's version stays 1

`targets` is read as none where a hello's JSON lacks it, and is written always, as `drives` and `repository_statuses` were added. No implementation refuses a hello by its fields, so the version stays 1.

### Decision 5: The README says it

"Carrying the control plane's work" says that the hello names each drive's target and that crew's implementation writes `drive.rec`, with its record and its descriptor, beside `repositories.rec`.

### Decision 6: The runner's lock check takes hyper as an HTTP client

The bolt's base moves the weir crates to `5d17713`, whose `weir-attach` takes `reqwest`, and with it `hyper`, `hyper-util` and `hyper-rustls`, each with its client alone. `tests/no_listener.rs` holds `no-connection-comes-in-to-a-host` by the lock, which records no crate's features. It names no crate that only serves, `axum` and the others, and it finds each package of the lock that takes a hyper crate and is no HTTP client: a crate that serves through hyper takes hyper itself, so it is found. The rule does not change.

Considered and not taken:

1. Reading hyper's features with `cargo metadata` in the test. The test would run cargo, which needs the registry or a vendored copy wherever the suite runs, the flake's build among them.
2. Dropping hyper from the check. A crate that serves through hyper would then pass.

### Decision 7: The runner's parts test moves its clock only once a pass has set when its next is due

The whole checks find `tests/parts.rs`'s `each_part_on_its_own_timer` waiting out its patience under load. The test moved the paused clock as soon as `work`'s report was taken, but `work`'s pass sets its next pass from its end, which it reads after the report: under load it read its end after the clock had moved, and its hastened pass fell past the five seconds the test moved. Its lease also expired eight seconds on by the wall clock, which a start that slow lapses. The test now holds `home`'s first pull until `work`'s pass has ticked its inbox, which a control pass does once it has set when its next pass is due, and moves the clock only then. The lease expires an hour on and `poll_interval` is two hours, so `work`'s next pass comes by half an hour and `home`'s at two hours. The runner does not change (`a-gate-test-asserts-no-real-time-bound`).

Considered and not taken:

1. A signal in the runner that a part waits. The tick already follows the setting of the due, and the runner would carry the signal for a test alone.
2. A real-time wait before the clock moves. A load can outlast any such wait, which is the bound the claim forbids.

## Risks / Trade-offs

- [crew does not read `drive.rec` until it holds the descriptor] → The file is the runner's report and is ready for crew to read. Until crew's change lands, crew reads the branch as before.
- [Every runner branch gains one commit at the first report after the upgrade] → The commit names `drive <label>` alone, and no `Place` changes, so crew's command does not run for it.
- [A pass's hello and its launch can differ while an attach is made between them] → The next pull's hello agrees with the launch. A reader reads the target of the latest report, as it reads the places.

## Migration Plan

No host takes a step by hand. The upgrade's first report writes `drive.rec` on each partition's branch. A rollback leaves the file on the branch as last written, and crew reads none of it.
