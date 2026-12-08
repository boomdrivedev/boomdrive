# Design

## Context

See proposal.md for why.

**What flume host writes.** At each `v3.DriveRepositories` from the cloud (`flume-hosts-socket-version-3-carries-each-drives-registered-repositories`), flume host writes the drive's registered repositories into the account's `host.toml`, in the top-level table `registered_repositories`: one key for each drive's id, each the array of that drive's `<owner>/<name>`, each once and sorted. A drive with no key is one whose repositories the cloud has not sent, and an empty array is a drive with none. flume host keeps a key only for a drive that the file's `drives` names, and drops it in the write that drops the drive. This is flume's `registered-repositories` spec, on flume's main, and the proposed decision `flume-host-keeps-each-drives-registered-repositories-in-host-toml`. A `host.toml` holds:

```toml
format = "weir-attachment/1"
host_id = "hst-21fe31dfa154a261626bf854046fd227"
account_id = "acct-1"
cloud_origin = "https://cloud.example"

[[drives]]
id = "drv-a"
name = "Home"

[[drives]]
id = "drv-b"
name = "Fubar"

[registered_repositories]
drv-a = ["agentplot/flume", "example/crew"]
drv-b = ["example/openmob"]
```

**What the runner reads today.** `attached.rs` walks flume's accounts folder and reads each `<account>/host.toml` through `weir_attach::read_attachment`, at the runner's pin of weir, 5d17713 (`a-hosts-attachment-lies-in-flumes-configuration-folder`). `Attachment::tools` already holds every top-level key that is not weir's, `registered_repositories` among them, so no move of weir's pin is needed. The runner keeps only each drive's id and names (`Attachments::named`). A file that does not read names no drive.

**The configuration.** `config::read_layers` reads the managed layer and the local layer over it (`the-hosts-configuration-is-a-managed-layer-with-a-local-layer-over-it`). The local layer may add repositories to a drive, and declare a drive and an account; a local layer that is not taken holds back every let go and every workspace (`pass::holds_back`). `Config::repositories()`, `drives()` and `drive_of()` are what the keeper (`pass.rs`), the workspaces (`code_workspace.rs`), a control pass's clones (`carry::Configured`) and `boomdrive forge-token` read.

**The links and the give.** Each keeping pass first links each configured drive that names no `cloud_id` to the one attached drive of its name (`links.rs`), then gives flume host the repositories that the configuration gives each drive with a `cloud_id` or a link (`given.rs`; `the-runner-gives-flume-host-each-drives-repositories-by-one-ask`). flume host sends them to the drive, and the cloud registers them as the host's (`a-connected-host-registers-the-repositories-its-configuration-gives-each-drive`). So the registered repositories that come back to the host hold the host's own configured ones too.

**What binds this design.** It carries out the runner's part of the accepted invariant `a-connected-host-clones-each-repository-registered-to-its-drives`, and the user's words of 2026-12-07 on it: "The whole point is that adding configuration like this was supposed to sync to a local configuration that got merged with the Boomdrive config. Boomdrive already clones, sets up a bare repo, and all of that". It relies on these accepted claims: `a-connected-host-registers-the-repositories-its-configuration-gives-each-drive`, `the-runner-gives-flume-host-each-drives-repositories-by-one-ask`, `flume-hosts-socket-version-3-carries-each-drives-registered-repositories`, `flume-host-keeps-only-the-repositories-its-drives-name`, `a-tools-file-is-written-only-by-its-own-module-by-hand-or-by-a-local-layer`, `the-hosts-configuration-is-a-managed-layer-with-a-local-layer-over-it`, `a-hosts-attachment-lies-in-flumes-configuration-folder`, `each-key-of-host-toml-names-what-it-holds`, `a-launch-goes-to-the-cloud-drive-its-repositorys-drive-names`, `flume-host-keeps-one-vs-code-workspace-for-each-drive-where-asked`, `flume-hosts-clone-is-the-hosts-one-clone-of-a-repository`, `the-hosts-clones-hold-only-what-is-made-again`, `the-runner-names-each-view-it-leaves-and-boomdrive-status-lists-them`, `no-drive-delays-another-drives-work`, `names-use-the-domains-terms`, `logic-is-tested-as-units-and-few-tests-run-the-binary`, `a-rule-over-every-input-is-one-property-test`, `a-gate-test-asserts-no-real-time-bound` and `no-private-text-or-real-host-name-in-the-repository`. It relies on the proposed decision `flume-host-keeps-each-drives-registered-repositories-in-host-toml` for the table's form, which flume's main already writes. It departs from no claim. Its decisions 2 to 6 are proposed to Boom as one decision, `the-runner-keeps-each-drives-registered-repositories-as-a-layer-over-its-configuration`.

## Goals / Non-Goals

**Goals:**

- A repository picked for a drive on the page is cloned, with its view, at the host's next keeping pass, with no edit of any file by hand.
- A drive made on the page reaches the host with its repositories, also where the runner's configuration does not name it.
- The configuration's own repositories, and what the runner gives flume host, are as they were.

**Non-Goals:**

- Moving the set's flume to the release that writes `registered_repositories`. The runner is in crew's flake, not the set's (`a-host-has-no-runner`), and the set's tag of flume moves by a chore of its own once flume releases the change (`the-flakes-set-is-each-tool-at-a-release-tag`).
- A switch that turns the registered repositories off. A host that wants no clone of a drive's repositories does not name the drive in `host.toml` (`flume-host-keeps-only-the-repositories-its-drives-name`).
- Fetches of a repository that was cloned and then lost its access. A fetch that fails is named as before; the status's new entry is for a clone that could not be made.
- crew's setup asking no repository on an attached Mac (`crews-setup-takes-an-attached-macs-repositories-from-its-drive`). That is crew's change, and this one makes it possible.

## Decisions

### 1. The runner reads `registered_repositories` from each host.toml, as it reads the drives

A new module, `crates/boomdrive/src/registered.rs`, declared in `lib.rs`, reads the registered layer. `attached.rs` gains one walk of the accounts folder, `attachments_in(folder)`, that gives each `host.toml`, in order of its folder's name, with its `Attachment` or why it does not read. `named_in` reads it, and so does `registered::read(folder)`, so the drives and their repositories come from one read of each file. `Attachments::registered()` reads the folder as it stands, as `named()` does.

`registered::read` gives a `Registered`:

- each drive id that a file's `drives` names and its `registered_repositories` keys, with the names its files give it and its repositories as `config::Address`, each once, in order of address, a drive two files name taking every repository each gives it;
- each file that does not read through weir, or whose `registered_repositories` is not a table, or whose value of a drive it names is not an array of strings, with its why;
- each entry that is not an address of the configuration's form, with its file and its drive.

A key of a drive that the file's `drives` does not name is passed over and said nothing of: between an attach again and the next connection, flume host's table may name a drive that the file no longer names, and flume's own spec has the reader take only a named drive.

Not taken:

- Asking flume host on its socket. flume host keeps the table in `host.toml` so that every tool of the host reads it, with the crate it reads the drives with.
- Reading flume's state folder. It is flume's own, and every other tool would read a file of another tool's.

### 2. The registered repositories are a layer over the configuration, in memory

`registered::over(config, &registered, &linked) -> Config` reads the registered layer over the configuration that `config::read_layers` gave, with `linked`, each configured drive's link by its name (`Links::linked()`). It writes no file, and keeps no copy: each read reads each `host.toml` again (`a-tools-file-is-written-only-by-its-own-module-by-hand-or-by-a-local-layer`).

`config::Drive` gains `registered: Vec<Address>`, the repositories it keeps for the registered layer beyond its own `repositories`, empty where the files are read alone, and `Drive::kept()`, its `repositories` then its `registered`. `Config` gains `attached_drives: Vec<Drive>`, the drives that only the attachments give (Decision 4), and `registered: RegisteredLayer`, how the layer was read: `Unread` where the files are read alone, `Read`, or `NotRead { files }`, each file with its why. `Config::configured_drives()` gives the accounts' drives alone. `Config::drives()` gives them, then `attached_drives`. `repositories()` and `drive_of()` read each drive's `kept()`.

The registered layer adds repositories and takes none away. The managed layer's `pin` holds none of it: a pin holds keys of the local layer, and the registered repositories are no key of any file. The user's words name a local configuration merged with the runner's; this layer is read as the local layer's `repositories` are, added to a drive's own.

Not taken:

- Writing the registered repositories into `config.local.toml`. The claim lets a tool write its own file from a control plane's local layer, but that file is the operator's too: a write would fight a hand edit, and a copy would outlive a registration whenever the runner stops.
- Adding them to `Drive::repositories`. The give reads that list (Decision 5), and a separate list keeps the configuration's own repositories in a type of their own.
- Holding drives only the attachments give under an account of their own. An account is what a runner enrolls with a control plane, and such a drive is served by no control plane of the runner's.

### 3. Each registered repository goes to the drive that names its cloud drive

`over` reads the registered drives in order of id. For each, its repositories in order of address:

1. A repository that a drive of the configuration keeps, in either layer, stays where the configuration keeps it, and nothing is said. This is the usual case: the host registers its configured repositories, and the cloud sends them back.
2. Else, it is added to `registered` of the first drive, in the configuration's order, that names the cloud drive by its `cloud_id` or, naming none, by its link.
3. Else, it is added to the drive of the attachments' own for that cloud drive (Decision 4).

A repository that an earlier drive already keeps, registered there or configured, is not kept twice: a repository belongs to one drive.

### 4. A drive that only the attachments give is kept as a drive of its own, named from host.toml

A cloud drive that an attachment names, with registered repositories, and that no configured drive names by `cloud_id` or link, is kept as a `Drive` of `attached_drives`, in order of id, with `cloud_id` its id, no `repositories`, and its repositories in `registered`. A launch in one of them names its id, since `drive_of` gives the drive with its `cloud_id` (`a-launch-goes-to-the-cloud-drive-its-repositorys-drive-names`).

Its name is its first name in `host.toml`, read as a link reads it (`links::reading`: in lower case, each space and each `_` read as `-`), where that reading is of the configuration's name form (`config::in_form`) and neither a configured drive nor an attached drive of a smaller id has it. Else it is `drive-` and the first eight letters and digits of its id, in lower case, then `-2`, `-3` and on where that is taken. The name is in form, so its workspace is kept and taken by the rules a configured drive's is (`flume-host-keeps-one-vs-code-workspace-for-each-drive-where-asked`), and each clone records it.

`registered::Lines`, kept across a run's keeping passes as `attached::Unattached` is, says `boomdrive: the cloud drive <id> is kept as the drive <drive>, for the repositories registered to it` for each attached drive whose name is not the one last said for its id. A cloud drive whose name changes moves its workspace by the rules for a drive that leaves and one that comes.

Not taken:

- Naming the drive by its id. A workspace file named by a UUID tells a person nothing, and ids that start with a digit are not of the name form.
- Leaving such a drive with no name and no workspace. Its repositories would be the only ones on the host with no workspace.

### 5. The give reads the configured drives' own repositories alone

`given::drives` reads `Config::configured_drives()` and each drive's `repositories`, never `registered` and never `attached_drives`. The runner links and gives before it reads the registered layer, as today, and `Runner::link` reads `configured_drives()` too.

The cloud registers what the host gives as the host's registration, and a repository stays a drive's while any registration of it stands (`a-connected-host-registers-the-repositories-its-configuration-gives-each-drive`, point 4). A registered repository given back would become the host's registration, and a member's removal on the page would never take it off the drive.

### 6. A registered repository that leaves is let go, unless the layer did not read

A registered repository that leaves its drive's registration, or whose drive leaves every `host.toml`, and that no layer keeps, is a dropped repository at the next keeping pass: `pass::pass` lets it go by the rules that exist, left while a worktree, a place the runner launched or work the forge lacks holds it, and removed with its view once nothing does.

`pass::holds_back` holds back while the local layer is not taken, and now also while `config.registered` is `NotRead`: a file that does not read could name the repositories, so a pass keeps what it reads, lets go of nothing, and sets and takes no workspace. An entry that is no address holds nothing back, since no clone was ever kept for it.

The invariant lets a host leave a repository taken off a drive as a clone that it no longer fetches. Not taken: keeping it so. Its workspace would list it, its clone would grow stale, and a person would remove it by hand; the dropped repository's rules already keep any work in it.

### 7. Each read that serves a repository reads the layer

- **The keeping pass.** `Runner::once` and `Runner::keep` read the configuration, link, give, then read the registered layer over it, `registered::over(config, &self.attachments.registered(), &self.links.linked())`, and hand that to the keeper. `Runner::landed` reads it the same way before `keep_one`.
- **The control pass.** Each part's read of the configuration in `Host::carry_on` and `Runner::once` reads it the same way, so `carry::Configured` finds a registered repository's clone and drive.
- **`boomdrive forge-token`.** `forge_token::main` reads it over both layers, with the attachments of its environment and no links: only the set of served addresses matters there.

`registered::Lines` also says the layer's other lines, once each way: `boomdrive: <file>: the registered repositories are not read, so nothing is let go: <why>` for each file whose why differs from the last said of it; `boomdrive: the registered repositories are read again` once every file reads after one did not; and `boomdrive: <file>: the cloud drive <id> registers <entry>, which is no repository's address, so it is passed over` once while that entry stands. Only the keeping pass says them, so a control pass and a landing say nothing twice.

### 8. The status names each clone that could not be made

`status::Status` gains `not_cloned: Vec<NotCloned>`, each `{ address, why }`, serialized only where it is not empty, read as empty where it is absent, so every status the runner wrote before still reads and its JSON is the same where nothing fails. `keep_configured` sets the address's entry where `keep` names `<address>: not cloned: <words>`, `why` being those words, and removes it where the clone stands after the keep. A pass drops each entry of a repository no longer kept, as it drops `left`'s. A fetch that fails leaves the entry as it was. `boomdrive status` prints `<address>: not cloned: <why>` for each, after the views' lines.

This makes the invariant's "says which repository and why in its status" true for the runner, for every kept repository, configured or registered (`the-runner-names-each-view-it-leaves-and-boomdrive-status-lists-them`).

### 9. The README

"The configuration" gains a paragraph after the local layer's: the registered repositories, where the runner reads them, where each goes, the drive of the attachments' own and its name, that nothing is written, and that the managed layer's `pin` holds none. "Running on a host" names their lines and the status's `not_cloned`. "Carrying the control plane's work" says the give holds the configuration's repositories alone.

### 10. hyper in the lock as a client's is no server

`tests/no_listener.rs` holds the runner to `no-connection-comes-in-to-a-host` by its sources and by the workspace's `Cargo.lock`, and it refused `hyper` wherever the lock held it. Since flume v0.46.0, the runner's pin of weir gives `weir-attach`, which makes its four calls to the cloud with `reqwest`, and `reqwest` builds on `hyper` and `hyper-util` as an HTTP client: cargo enables their `client` and `http1` features and not `server`. So the lock holds `hyper`, and `main` fails the test with no server in the runner.

The test refuses each server crate as before, and refuses `hyper` and `hyper-util` only where a package of the lock that depends on them is not one of the HTTP clients that build on them, `reqwest`, `hyper-rustls` and `hyper-util`. A crate of the workspace that takes `hyper` itself, or a server framework, still fails it, and a server needs a listening socket, which the sources' check refuses. The running spec's "the crate depends on no HTTP or WebSocket server" stands as written.

The test could instead read cargo's resolved features with `cargo metadata` and refuse `hyper`'s `server`. That is exact, but it runs cargo inside a test and reads the whole graph each run. Moving weir's pin, or a weir without `reqwest`, is not this change's: no task moves the pin of weir.

## Risks / Trade-offs

- [A `host.toml` that stays broken holds back every let go on the host] → The line names the file and why, once while it stands. A broken `host.toml` also keeps every launch of its drives on `local`, so a person mends it soon.
- [A drive renamed in the cloud moves its workspace] → The workspace is taken by the rules for a departed drive, and the new one made; a person's own members of the old file are not carried over. Only a drive that the configuration does not name has a name from the cloud: a person names the drive in the configuration to fix its name.
- [A drive with many registered repositories makes a long first pass] → Each repository is kept on its own and the landings told meanwhile are kept between them, as for configured repositories (`no-drive-delays-another-drives-work`). The cloud caps a drive's set at 512.
- [A clone the App cannot reach is tried at every pass] → It is tried as a configured repository is, named in the pass's line and in the status, and stops no other repository.
- [Two hosts' configurations name one repository in different drives] → The cloud registers it to both drives. Each host keeps it where its own configuration keeps it, and a host whose configuration names neither keeps it in the first drive by id.

## Migration Plan

Nothing moves by hand. A runner of this change reads `registered_repositories` where a host's flume writes it, and none where it does not. A host's first pass of this change clones each registered repository its configuration did not name. Rollback is the earlier runner: it keeps only the configuration's repositories and lets the others go as dropped repositories, by the rules that keep any work in them.
