# Design

## Context

See proposal.md for why.

**The launch today.** `crates/boomdrive/src/carry.rs` reads, at each offer's turn, `Clones::cloud_drive(repository)`: the name of the configured drive that keeps the repository and its `cloud_id`, or none where the drive names no `cloud_id`. `Attachments::target` (`crates/boomdrive/src/attached.rs`) gives `Target::Cloud` where an attachment names the id, `Target::Unattached` where none does, and `Target::Local` where there is no id. `attached::Unattached` says the line for an unattached id once while it stands. `Attachments::drives` reads each `host.toml` of flume's accounts folder through `weir_attach::read_attachment` and keeps only each drive's `id`. `weir_attach::Drive` also holds `name: Option<String>`, the drive's name in the cloud, which `flume host attach` writes and flume host keeps the same as the account's (`flume-host-keeps-each-attachments-drives-the-same-as-its-accounts`).

**The configuration.** A drive's name is 1 to 32 lower-case letters, digits and `-`, and it is given once on the host, across every account and both layers (configuration, "An account's and a drive's name is of one form, and a drive's is given once on the host"). So a drive's name alone keys a link. A drive's `cloud_id` is read from either layer, the local layer's winning (`config::Drive::cloud_id`).

**The runner's passes.** `Runner::keep` (`crates/boomdrive/src/run.rs`) reads the configuration again at each keeping pass, on the loop's thread, and runs the keeper's pass. Each part of a control plane runs its control passes on a thread of its own, each pass reading the configuration again. `Runner::once` makes one keeping pass and one control pass of each part. The runner holds its data directory, `config::data_dir`, under one lock, so only one runner writes there (`lock` in `run.rs`).

**flume host.** The runner reaches flume host only by its socket (`residents-ask-each-other-by-socket`): `flume_host.rs` finds the socket, says its hello, takes the answer only where it names `PROTOCOL`, 4, and asks `status` or `subscribe`. Only a runner that carries a part connects today. The tests' `StubHost` (`crates/boomdrive/tests/fakes/mod.rs`) answers the hello with protocol 4, records each ask's line, and answers `status` and `subscribe`. flume host has no ask that takes a drive's repositories at the set's flume, v0.42.0. flume's change `a-connected-host-keeps-its-drives-and-reports-their-repositories`, in construction beside this one under the bolt `a-connected-host-reports-its-drives-repositories`, adds that ask to flume host's socket: flume host takes the repositories that the runner gives each drive, and sends them to each drive that a `host.toml` names, when it connects and when they change.

**What binds this design.** It carries out the accepted decision `a-launch-goes-to-the-cloud-drive-its-repositorys-drive-names` (points 2 to 9 are new here; point 1, `cloud_id`, stands) and the accepted invariant `a-connected-host-registers-the-repositories-its-configuration-gives-each-drive` (point 1, the runner's part), as the accepted narrative `where-each-drives-work-goes` explains them. It relies on these accepted claims: `a-tools-file-is-written-only-by-its-own-module-by-hand-or-by-a-local-layer`, `residents-ask-each-other-by-socket`, `one-resident-per-tool`, `a-hosts-attachment-lies-in-flumes-configuration-folder`, `a-hosts-attachment-is-host-toml-alone`, `a-places-drive-is-the-one-its-launch-names`, `a-host-that-is-not-attached-serves-one-drive-named-local`, `flume-host-keeps-only-the-repositories-its-drives-name`, `a-drives-repositories-are-the-ones-registered-to-it`, `each-release-names-each-tools-least-version`, `an-upgrade-of-flume-or-sluice-starts-with-no-state`, `a-release-that-changes-a-kept-field-names-the-hosts-move-in-its-notes`, `logic-is-tested-as-units-and-few-tests-run-the-binary`, `a-rule-over-every-input-is-one-property-test`, `a-gate-test-asserts-no-real-time-bound`, `no-private-text-or-real-host-name-in-the-repository` and `names-use-the-domains-terms`. It departs from no claim, and proposes none: each decision below carries out a point of the decision, the invariant or the narrative, or is the runner's own and cheap to change.

## Goals / Non-Goals

**Goals:**

- A drive whose name matches one attached drive's sends its places to that drive, with no id copied by hand.
- A link outlives a rename in the cloud and a restart of the runner.
- flume host holds, at each keeping pass, the repositories that the configuration gives each drive that names a cloud drive.

**Non-Goals:**

- Sending a drive's repositories to the cloud, and which of them the cloud registers. Those are flume host's and the cloud's (the invariant's points 2 to 4).
- A command that shows, makes or removes a link. A person reads a link from the line the runner says, overrides it with `cloud_id`, and removes it from the runner's file with the runner stopped (README).
- Linking a drive from the hosted control plane or crew's records. Neither names a drive in the cloud.
- `boomdrive setup` and the Nix module. Neither writes a link, and `cloud_id` is unchanged.

## Decisions

### 1. Each attached drive is read with its name

`Attachments` gains `named()`: each drive id that the attachments name, once, sorted, with each name that a `host.toml` gives it, read through `weir_attach::read_attachment` as `drives()` reads ids. A drive that a file names with no name has none. `drives()` stays, as the ids of `named()`.

Not taken: reading the names apart from the ids, in a second walk of the folder. One read keeps the id and the name of one moment together.

### 2. A drive is linked once, by its name, where exactly one attached drive matches

A new module, `crates/boomdrive/src/links.rs`, holds `Links`, which the runner makes at its start and shares with the loop and every part's thread behind one `Mutex`. `Links::cloud_drive(drive, cloud_id, named, say)` gives the launch's `CloudDrive`:

1. Where the drive names a `cloud_id`, that id. No link is made or read (the decision's point 4).
2. Where the drive has a link, the link's id.
3. Otherwise, the ids of `named` whose name matches: a name matches where, in lower case and with each space and each `_` read as `-`, it is the drive's name (the decision's point 2). Where exactly one id matches, the runner links the drive to it, keeps the link (Decision 3), says `boomdrive: the drive <drive> is linked to the cloud drive <id>, which host.toml names <name>`, and gives it. Where two or more ids match, it links none, and says `boomdrive: the drive <drive> matches the cloud drives <id> (<name>), <id> (<name>), so it is linked to none: name one as its cloud_id`, the matches in order of id, where the matches differ from the ones last said for that drive. Where one id or none matches, it forgets what it last said of the drive. Where no id matches, it gives none.

An id that two files name with two names matches where either name matches. `Clones::cloud_drive` becomes `Clones::drive_of(address)`, the configured drive that keeps the address, by its name with its `cloud_id`, which `Configured` and the tests' `FakeClones` give. At each offer's turn, `carry.rs` reads `drive_of`, then `Links::cloud_drive` over `attachments.named()`, then `Attachments::target`, as before. Each keeping pass, in `Runner::keep` and `Runner::once`, runs `Links::cloud_drive` for every drive of the configuration that it read, before the keeper's pass, so a drive is linked once a `host.toml` names its match, with no launch.

The lines name no part: a link is the host's, and the shared `Links` says each line once whichever thread meets it first.

Not taken:

- Matching again at each launch (the decision's Option 4 alone). A rename or a second drive of the same name would move the places.
- Linking only at a launch. A drive with no work would not be linked, and its repositories would not reach flume host.
- A fuzzier match, such as one that drops every character but letters and digits. The decision names the rule, and a wrong link sends places to another drive's store.
- Saying the two-match line once per run. A third match, or a match gone and back, would say nothing.

### 3. The links are kept in `<data>/drive-links.json`

`Links` reads `<data>/drive-links.json` at the runner's start: `{"links":{"<drive>":"<id>"}}`, each drive by its name with the id it is linked to. It writes the file whole at each new link, through a file beside it renamed over it, so a stop leaves the old file or the new one. The links are kept only by the runner: no file of the configuration and none in flume's folders is written (`a-tools-file-is-written-only-by-its-own-module-by-hand-or-by-a-local-layer`). A link of a drive that the configuration no longer names is kept, and is taken again if a drive of that name comes back.

Where the file is there and does not read as links, the runner says `boomdrive: the links in <file> cannot be read (<why>), so no drive is linked` once at its start, links nothing in that run, and writes nothing to the file, so a person can mend it. A drive with a `cloud_id` is not touched by this. A missing file is no links, and is written only at the first link.

Not taken:

- The local layer, `config.local.toml`. The runner writes no file of its configuration, which a person or a control plane writes.
- Flume's accounts folder or `host.toml`. They are flume's.
- Keying a link by account and drive. A drive's name is given once on the host, and a drive that moves between accounts is the same drive.
- Reading the file again at each pass. Only the runner writes it while it runs, under its data directory's lock; a person removes a link with the runner stopped (README).
- A rec file, as crew's records are. The file is the runner's own state, read by nothing else, and `report.json` is JSON too.

### 4. Each keeping pass gives flume host the repositories, whole

After it links, each keeping pass gives flume host one ask on its socket: each id that a configured drive names by its `cloud_id` or its link, each id once in order, with the address, `owner/name`, of every repository that the configuration gives each drive naming it, in the configuration's order, each once. A repository whose clone is not made is given; a drive that names no cloud drive gives nothing. An id that no attachment names is given too: flume host sends only to a drive that a `host.toml` names (the invariant's point 2), so the runner keeps no second copy of that rule.

The ask goes at every keeping pass, whatever was given before, so a flume host that starts again holds the drives at the next pass, and flume host, not the runner, sends to the cloud only what changed. The whole set goes each time, so a repository or a drive that the configuration no longer gives is absent from it. Where no drive names a cloud drive, no ask goes, so a host with no cloud drive makes no connection; but the first keeping pass with none, after a pass of the same run that gave drives, gives one ask naming no drive.

The ask runs on the loop's thread, on a connection of its own: hello, the ask, flume host's answer, close, each wait bounded as a status ask's is. A pass whose ask is not taken goes on with its keeping. `Given`, kept across passes, says `boomdrive: flume host did not take the drives' repositories: <why>` where the why differs from the last said, and `boomdrive: flume host takes the drives' repositories again` at the first ask taken after one that was not (core.22, core.23).

Not taken:

- Giving only on a change. A flume host that started again would hold nothing until the configuration changed, and the runner would have to know when flume host started.
- Giving from a part's control pass. A runner with no control plane keeps drives too, and the invariant holds for every connected host with a runner.
- Holding the connection open, as the subscription does. The ask is one line at each keeping pass.
- Writing the drives into a file that flume host reads. It is a file of the runner's that another tool reads in place of an ask, and the decision's words are that the runner gives them.

### 5. The ask, its protocol and the least Flume are flume's change's

flume host owns its socket, so the ask's form, the words of its answer and the protocol that flume host names in its hello are those of flume's change `a-connected-host-keeps-its-drives-and-reports-their-repositories`, at the first flume release that carries it. The runner takes them as that release's `command-line` spec gives them; where this design and that spec differ in form, the spec wins, and the behavior that this change's specs give stands.

The set moves to that release: `flake.nix`'s input `flume` names its tag and `flake.lock` locks it, `nix/least-versions.nix` raises flume's least to it, since the runner relies on the ask (`each-release-names-each-tools-least-version`), `flume::LEAST` names it, and `flume_host::PROTOCOL` is its flume host's protocol. `StubHost` answers the hello with that protocol, takes the ask in its form, records it, and can be told to refuse it. Where that release asks a host to reset flume's state, the commit that moves the set carries the `Host-move:` footers that the README's "Moving a host" gives for it (`an-upgrade-of-flume-or-sluice-starts-with-no-state`).

The tasks build the link first, which needs no new flume, and move the set and give the repositories after it. The code stage stops short where no flume release carries the ask when it reaches that task.

Not taken:

- Writing the ask's form here for flume to follow. Two changes would each own it, and flume host is its owner.
- Keeping the set at flume v0.42.0 and asking an ask it does not have. Every ask would be refused, and the runner would say so at each start.
- Accepting both protocol 4 and the new one. A runner and a flume host of one set speak one protocol.

### 6. The README

`README.md`'s "The configuration" says that a drive with no `cloud_id` is linked once, by its name, to the one attached drive that matches, how names match, that `cloud_id` wins, and that two matches link none. "Running on a host" names `<data>/drive-links.json`, what it holds, and that a person removes a link from it with the runner stopped, or overrides it with `cloud_id`. "Carrying the control plane's work" says that a launch names the drive's `cloud_id` or link, and that each keeping pass gives flume host each such drive's repositories, with its lines; the words that name protocol 4 and Flume 0.41.0 name the new release and its protocol.

## Risks / Trade-offs

- [A drive links to the wrong cloud drive, because a drive of the same name is in another cloud account.] → The link's line names the id and its name. A `cloud_id` overrides it, and the README says how to remove it. Two matches link none.
- [A cloud drive renamed after the link keeps receiving the configured drive's places.] → That is the decision's point 3. A person who wants another drive sets `cloud_id`.
- [This change's code waits on flume's release.] → The link is built first and needs no new flume. The code stage stops short at the move of the set where the release is not out, naming it.
- [flume's ask differs in form from what this design describes.] → flume's spec wins on form (Decision 5); the specs here describe the behavior, which the stub's records prove whatever the form.
- [A flume host holds the runner's last repositories after the runner stops.] → flume host owns what it keeps; the runner gives the whole set again at its next keeping pass.
- [A `drive-links.json` that a person breaks stops every link.] → The line names the file at the start, the file is left as it is, and every drive with a `cloud_id` goes on as before.

## Migration Plan

1. Release the runner with this change, its set at the flume release of Decision 5. The release's notes carry that release's `Host-move:` steps, where it asks any.
2. On each host, a drive whose name matches one attached drive's is linked at the first keeping pass, and its new places go to that drive. Each drive with a `cloud_id` is as before.
3. To roll back, run the earlier release; it reads no `drive-links.json`, and the file can stay.
