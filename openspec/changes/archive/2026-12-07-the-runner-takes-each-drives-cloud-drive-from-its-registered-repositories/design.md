# Design

## Context

See proposal.md for why.

**What stands on this branch.** The registered layer is built: `registered::read` reads each `host.toml`'s `registered_repositories` for the drives its `drives` names, and `registered::over(config, &registered, &linked)` reads it over the two layers in memory. A registered repository that a configured drive keeps stays there; else it goes to the first configured drive that names its cloud drive by `cloud_id` or by its link in `linked`; else to a drive of the attachments' own, `Config::attached_drives`, named from `host.toml`. `registered::Lines` says the layer's lines once each way, and `config.registered` (`RegisteredLayer`) holds back every let go while a file does not read. Every read that keeps or serves a repository reads the layer: the keeping pass, a landing, each control pass and `boomdrive forge-token`.

**The link by name.** `crates/boomdrive/src/links.rs` keeps `Links`: a configured drive that names no `cloud_id` is linked, once, to the one attached drive whose name in `host.toml` reads as its key (`links::reading`: lower case, each space and `_` read as `-`), the link kept by id in `<data>/drive-links.json`, read at the start (`Runner::links_unread` says a file that does not read). `links.rs` also holds `ConfiguredDrive`, the drive `carry::Clones::drive_of` gives. Three places read a link:

- the keeping pass, `Runner::once` and `Runner::keep`: `self.link(config)`, then `self.give(config)` by `given::drives(config, &links)`, then `self.registered_saying(config)`, which reads the layer with `links.linked()`;
- a launch, `carry.rs`: `links.cloud_drive(&drive.name, drive.cloud_id, &named, say)`, then `attached::target_in(&named, cloud)`;
- the layer, `registered::over`'s `linked`.

**What binds this design.** It carries out the amended unit, which the user approved (proposal 248), as proposal.md quotes it. It relies on these accepted claims: `a-connected-host-clones-each-repository-registered-to-its-drives`, `a-connected-host-registers-the-repositories-its-configuration-gives-each-drive` (its point 4: a repository stays a drive's while any registration of it stands), `the-hosts-configuration-is-a-managed-layer-with-a-local-layer-over-it`, `a-tools-file-is-written-only-by-its-own-module-by-hand-or-by-a-local-layer`, `a-places-drive-is-the-one-its-launch-names`, `flume-host-keeps-only-the-repositories-its-drives-name`, `no-drive-delays-another-drives-work`, `names-use-the-domains-terms`, `a-code-comment-says-its-point-or-names-a-claim`, `logic-is-tested-as-units-and-few-tests-run-the-binary`, `a-rule-over-every-input-is-one-property-test`, `a-gate-test-asserts-no-real-time-bound` and `no-private-text-or-real-host-name-in-the-repository`; and on the proposed `flume-host-keeps-each-drives-registered-repositories-in-host-toml` for the table's form, and the proposed `the-runner-keeps-each-drives-registered-repositories-as-a-layer-over-its-configuration`, which the archived part of this unit carries out.

It departs from the accepted decision `a-launch-goes-to-the-cloud-drive-its-repositorys-drive-names@6a5a95484541`: its points 2, 3 and 5, the link made once by name, kept by id in the runner's state, and the two matches that link none, go, because the amended unit has the runner match no drive by name and drops `drive-links.json`. Its points 1, 4, 6 to 9 stand. A new version of it is proposed to Boom, saying Before and Now (`a-decision-that-changes-a-rule-says-before-and-now`). It also reads `the-runner-gives-flume-host-each-drives-repositories-by-one-ask@48bab8e53873`, "every drive it links", as every drive that names or takes its cloud drive, and proposes a new version of it with those words; and it proposes a new version of `the-runner-keeps-each-drives-registered-repositories-as-a-layer-over-its-configuration` holding Decisions 1 to 4.

## Goals / Non-Goals

**Goals:**

- A configured drive's cloud drive comes from the two layers or from `host.toml`, read at each pass, never from a name and never from a file of the runner's.
- A host whose drives the earlier runner linked keeps each drive's cloud drive, its registration and its launches' drive across the upgrade, where its flume writes `registered_repositories`.
- No registration is withdrawn because a file did not read or a drive's cloud drive is not clear.

**Non-Goals:**

- Writing `config.local.toml`. The cloud id comes down as the repositories do, in memory, as if the local layer set it; the archived design's reasons stand (the file is the operator's too, and a copy outlives a registration).
- Removing a `drive-links.json` that an earlier runner left. The runner reads it no more; a rollback to the earlier runner still finds its links.
- A drive of the attachments' own for a cloud drive with no repository to keep. A drive with nothing to clone, launch or list in a workspace is not made, as before.
- The report of the drive each drive's launches go to (`the-runner-reports-the-drive-each-of-its-drives-launches-go-to`, proposed on another bolt). It is not on this branch; where it lands, it reads `Drive::cloud()`.

## Decisions

### 1. A drive that names no cloud id takes the cloud drive that registers the most of its repositories

`registered::over(config, &registered) -> Config` loses `linked`, and first gives each configured drive whose layers name no `cloud_id` the cloud drive it takes:

- For each drive of `registered.drives`, count the drive's own `repositories`, both layers', that it registers, addresses compared without case as `Address` compares them.
- Where one cloud drive's count is above every other's, and above none, the drive takes it: `Drive::registered_cloud_id = Some(id)`.
- Where two or more share the greatest count, the drive takes none: `Drive::tied` holds their ids, in order.
- Where none registers one, it takes none and ties for none.

`config::Drive` gains `registered_cloud_id: Option<String>` and `tied: Vec<String>`, both empty where the files are read alone, and `Drive::cloud() -> Option<&str>`, its `cloud_id`, else its `registered_cloud_id`. A `cloud_id` that a layer sets wins, and a drive that names one takes none and ties for none. A drive of the attachments' own keeps its `cloud_id` as before.

Then each registered repository goes as before, with `cloud()` in place of `cloud_id` or link: a repository a drive keeps stays there; else the first configured drive whose `cloud()` is its cloud drive; else that cloud drive's drive of the attachments' own. A tied drive's cloud drives are named by no `cloud()`, so their other repositories go to another drive that names them or to their own drive.

This is "bring each drive's cloud id down with them": the repositories that a configured drive keeps and the cloud registers carry their cloud drive's id to it. The earlier runner registered each linked drive's repositories to its cloud drive through the give, so the cloud gives them back in `host.toml`, and the drive takes the drive it was linked to, with no name read.

Not taken:

- The cloud drive whose name reads as the drive's key, at each read, as the local layer's keys meet the managed layer's. It matches by name, which the amended unit ends, and a rename in the cloud would move a drive's work.
- Any cloud drive that registers one of the drive's repositories, none where two do. A member who picks one of the drive's repositories for a second drive would then send the whole drive to `local`, and the give, then holding none of it, would withdraw its registration from the first, so the drive would move to the second at the next pass.
- Holding the last cloud drive a drive took in the runner's state. It is the link's file again under another name.

### 2. The give reads the layer, and holds back

Each keeping pass reads the registered layer first, then gives. `Runner::once` and `Runner::keep` call `registered_saying(config)` and hand its result to `give`; `Runner::link` goes.

`given::drives(config: &Config) -> Vec<GivenDrive>` reads `config.configured_drives()` and each drive's `cloud()` with its own `repositories`, never `registered` and never `attached_drives`, as before. A drive that takes its cloud drive gives its own repositories to it, so the registration it took it from stands (`a-connected-host-registers-the-repositories-its-configuration-gives-each-drive`), and the take is stable across passes.

`given::holds_back(config: &Config) -> bool` is true while `config.registered` is `NotRead` or a configured drive's `tied` is not empty. `Runner::give` then asks flume host nothing, not even the ask naming no drive, and `Given` keeps what it held. A file that does not read could hold the registration a drive takes its cloud drive from, and a tied drive takes none: either way, giving would withdraw a registration only because the runner could not read or choose. flume host keeps the last ask whole in its state folder (`the-runner-gives-flume-host-each-drives-repositories-by-one-ask`), so holding back changes nothing in the cloud.

Not taken: giving a tied drive's repositories to each cloud drive it ties for. It registers a drive's repositories to a drive the person never chose.

### 3. A launch names its drive's `cloud()`

`ConfiguredDrive` moves from `links.rs` to `carry.rs`, and `Configured::drive_of` gives `cloud_id: drive.cloud()`. A launch's cloud drive is `CloudDrive { drive, id }` from it, then `attached::target_in(&named, cloud)` as before, so a cloud drive no attachment names at the launch's turn goes to `local` with the unattached line (`a-launch-goes-to-the-cloud-drive-its-repositorys-drive-names`, points 6 to 8). `Carrier` loses `links`.

A control pass reads the layer over its own read of the configuration (the archived Decision 7), so a launch reads the cloud drive its drive took at that read. A take made while the runner runs is read at the next pass that reads the configuration.

### 4. The lines

`registered::Lines` says, at the keeping pass alone, after the lines it says now:

- `boomdrive: the drive <drive> takes the cloud drive <id>, which registers its repositories`, for each configured drive whose `registered_cloud_id` is not the one last said of it;
- `boomdrive: the drive <drive> takes the cloud drive <id> no more`, for each drive that took `<id>` and now takes none and ties for none;
- `boomdrive: the cloud drives <id>, <id> register as many of the drive <drive>'s repositories, so it takes none and flume host is given nothing: name one as its cloud_id`, for each drive whose `tied` is not the one last said of it.

While `config.registered` is `NotRead`, it says none of the three and forgets nothing of them, as it keeps the names of the drives of the attachments' own: a file that does not read may hold what a drive took.

### 5. The link goes

`crates/boomdrive/src/links.rs` is removed and `lib.rs` declares it no more. `links::reading` moves to `registered.rs`, where it names a drive of the attachments' own; `links::matches` goes with the link. `run.rs` loses `Runner::links`, `Runner::links_unread`, `Runner::link` and the start's line of the links file. The tests of the link go with it: `links.rs`'s units, `tests/offers.rs`'s and `tests/cloud_drives.rs`'s tests of a link, each replaced by a test of the take where the specs give one a scenario. `tests/fakes/mod.rs`, `tests/pass.rs` and `tests/family.rs` build a carrier with no links.

### 6. The README

"The configuration" says that a drive with no `cloud_id` takes the cloud drive that registers the most of its repositories, none on a tie, never by its name, and that a `cloud_id` wins; its paragraph of the link goes. "Running on a host" names the three lines and the give held back, and drops `drive-links.json`, saying that a file an earlier runner left is read by none.

## Risks / Trade-offs

- [A host whose flume writes no `registered_repositories` loses each linked drive's cloud drive] → Its drives take none, launch into `local`, and the give withdraws their registration. The commit that removes the link carries a `Host-move` footer: move the host's flume to the release that writes the table first, or set each such drive's `cloud_id`.
- [A drive that keeps no repository the cloud registers launches into `local`, where the link sent it to its name's drive] → A person picks one of its repositories on the cloud drive's page, or sets its `cloud_id`; the take line says when it holds.
- [A broken `host.toml` or a tie holds back the give for every drive] → Each is said once while it stands, with what to do, and flume host keeps what it held, so nothing in the cloud changes meanwhile.
- [A member picks more of a drive's repositories for another cloud drive than its own drive registers] → The drive takes that cloud drive and gives its repositories there. The cloud's registrations decide, as the page shows them; a `cloud_id` holds a drive where a person wants it.

## Migration Plan

A host moves its flume to the release that writes `registered_repositories`, then the runner. Its first pass reads each linked drive's registration and gives the same repositories to the same cloud drive; nothing in the cloud changes. `<data>/drive-links.json` stays where it is, read by none. Rollback is the earlier runner: it reads its links file again, and links any drive it has no link for by name.
