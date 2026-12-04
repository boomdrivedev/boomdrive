# Design

## Context

See proposal.md for why.

**The runner and Flume today.** The set pins flume `v0.38.3` (`flake.nix`, `flake.lock`). The runner reaches Flume two ways (`crates/boomdrive/src/flume_host.rs`): its status, by flume host's socket, where the runner says `{"hello":"boomdrive/<version>"}` and takes the answer only where it names `protocol` 1 (`PROTOCOL`); and every act and launch by Flume's command line (`crates/boomdrive/src/flume.rs`, `Cli`). A launch is built at its offer's turn in the pass (`carry.rs`, `launch_args`) and run on a thread of its own. The least Flume the runner launches with is 0.21.0 (`flume::LEAST`), read from the hello's `flume --version` (`carry.rs`, `Least`).

**flume v0.41.0.** flume host keeps a store for each drive it serves: `flume_local`, each drive that an attachment names, and each drive that a held place names (flume's design of `a-place-goes-to-the-store-of-the-drive-its-launch-names`, Decision 3). `flume launch --drive <id>` gives the place that drive where an attachment of the host names it, and `local` otherwise; status gives each place's `drive` and `store_id`; `flume store --json` gives each store's places (flume's `site/src/content/docs/reference/commands.md` at `v0.41.0`, the sections `flume launch`, `flume host` and `flume store`, and `state.md`). flume host's socket speaks protocol 4, whose `status` and `subscribe` asks, with `repositories`, are the ones the runner asks today. Every command of flume's that builds its core reaches flume host first, and is refused where none answers ("flume host first"). flume hands work to no sluice before 0.114.0 (flume's `openspec/specs/merge-queue-profile/spec.md` at `v0.41.0`, "No work is handed to a sluice too old to merge it by itself"). flume v0.41.0 pins herdr 0.9.5 and Rex 0.1.0-preview.14, as the set does. Its nix modules are those of `v0.38.3`.

**The host's attachments.** `flume host attach` writes one `host.toml` for each account, at `$XDG_CONFIG_HOME/flume/accounts/<account id>/host.toml`, else under `~/.config/flume/accounts`. Each names the drives its account held at the attach, by id. weir owns the file's form, and each tool reads it through `weir-attach` (`a-hosts-attachment-lies-in-flumes-configuration-folder`). flume reads the drives a launch can take as each drive that a file that reads names, each once, in order of its id; a file that does not read names no drive (flume's `host::attach::attached_drives`). The runner pins weir at `5e3f128` for `weir-signals`, `weir-capture`, `weir-branch` and `weir-bounded`, moved together. `weir-attach` is first on weir's main after it. flume v0.41.0 takes every weir crate at `4ab932d`.

**What binds this design.** It relies on these accepted claims: `a-places-drive-is-the-one-its-launch-names`, `a-submissions-drive-is-the-one-its-caller-names`, `each-tool-keeps-its-own-store-for-each-drive`, `a-store-of-a-drive-is-named-by-its-store-and-its-drive`, `a-host-that-is-not-attached-serves-one-drive-named-local`, `an-unattached-host-keeps-one-drive-of-its-own-named-local`, `a-hosts-attachment-is-host-toml-alone`, `a-hosts-attachment-lies-in-flumes-configuration-folder`, `weir-attach-takes-the-calls-words-the-path-and-the-machine-from-its-caller`, `flume-host-serves-each-drive-an-attachment-or-a-held-place-names`, `a-store-syncs-with-its-object-while-host-toml-names-its-drive`, `no-open-source-tool-needs-the-cloud`, `an-upgrade-of-flume-or-sluice-starts-with-no-state`, `a-release-that-changes-a-kept-field-names-the-hosts-move-in-its-notes`, `residents-ask-each-other-by-socket`, `reads-go-through-the-resident`, `one-resident-per-tool`, `the-service-manager-starts-each-resident`, `clients-never-fetch-or-start-a-tool`, `a-tools-file-is-written-only-by-its-own-module-by-hand-or-by-a-local-layer`, `the-flakes-set-is-each-tool-at-a-release-tag`, `the-gate-proves-the-flakes-set-with-its-own-binaries`, `each-release-names-each-tools-least-version`, `tools-at-their-pinned-versions`, `logic-is-tested-as-units-and-few-tests-run-the-binary`, `a-gate-test-asserts-no-real-time-bound`, `a-leaked-child-fails-its-test`, `an-agent-ends-only-the-processes-it-started`, `no-private-text-or-real-host-name-in-the-repository` and `no-credential-in-the-repository`.

It proposes one decision, `the-runner-launches-into-the-one-drive-its-host-is-attached-to` (Decision 2). It departs from no accepted claim.

## Goals / Non-Goals

**Goals:**

- The runner launches, acts and reads status with the set's flume v0.41.0, and keeps its link to flume host.
- Each place the runner launches goes to the store of the drive the host is attached to, or to `flume_local`.
- The runner holds no code for its record of the places of an earlier flume.

**Non-Goals:**

- A drive named by an offer. No version of the runner's protocol, and no record of crew's, names a drive. A later change can carry one.
- Telling the control plane a place's drive. The runner carries a place's status as Flume gives it, `drive` and `store_id` among it. The hosted copy of a place's status is cut by version 7's closed schema, which names neither, so neither goes up there.
- Any read of flume's stores by the runner. The runner reads a place by its status, which flume host gives from the store of the place's drive.
- An attach, a key or a sync of the runner's. flume host attaches the host and syncs each store.

## Decisions

### 1. The set takes flume v0.41.0, and the runner's least is 0.41.0

`flake.nix`'s input `flume` names `github:boomdrivedev/flume/v0.41.0`, and `flake.lock` locks it, by `nix flake update flume`. Nothing else of the set moves: flume v0.41.0's herdr and Rex are the set's, its modules take the options the set gives them, and the set's sluice, 0.116.3, is newer than 0.114.0. The devenv shell's `BOOMDRIVE_SET_FLUME` follows the lock, so the runner's tests of the set run flume v0.41.0 (`the-gate-proves-the-flakes-set-with-its-own-binaries`).

`flume::LEAST` is `(0, 41, 0)`, and its words name the first Flume whose launch takes a drive and whose flume host speaks protocol 4 (`each-release-names-each-tools-least-version`). An older Flume would refuse `--drive` as a usage error, and its flume host would give the runner no status. So below 0.41.0 the runner launches nothing, as it does below its least today.

Not taken: launching with no `--drive` below 0.41.0. It keeps a path for a release the set does not carry, and its flume host gives no status to a runner that speaks protocol 4.

### 2. Each launch names the one drive the host's attachments name

At each launch the runner reads the drives that the host's attachments name, by the rule flume reads them by: each `host.toml` of the accounts folder that `weir-attach` reads, each drive once, in order of its id. A launch names:

- the drive, where the files name one;
- `local`, where they name none, as on a host with no attachment (`a-host-that-is-not-attached-serves-one-drive-named-local`);
- `local`, where they name more than one, and the runner says one line naming them.

It names `--drive local` explicitly where it names no attached drive, so each launch names its drive, as flume names `local` to sluice (flume's merge-queue-profile, "Submitted through sluice with no wait").

The runner is flume's caller, and a place's drive is the one its caller names (`a-places-drive-is-the-one-its-launch-names`). No offer names a drive, so the runner names the one drive the host is attached to. Where the host is attached to more than one, the runner has nothing to tell which drive a launch is of, and guesses none: the place goes to the host's own drive, as a launch that names no drive of `host.toml` does. The line says so, once while the drives stand, so a person sees why such a host's places do not reach a drive's store. This is the decision the design proposes to Boom, `the-runner-launches-into-the-one-drive-its-host-is-attached-to`.

The attachments are read at each launch, on the pass's thread, as its offer's arguments are built. So an attach made while the runner runs is taken at the next launch, as flume host takes it (`flume-host-serves-each-drive-an-attachment-or-a-held-place-names`). A read is a listing of one folder and a read of a few small files.

Not taken:

- Refusing each launch on a host attached to more than one drive. No offer can tell the runner which drive, so every launch of such a host would be refused until a person detaches it; flume gives such a place `local` too.
- The first drive in order of its id. It guesses, and the guess fails once a host serves two drives, the reason flume's decision gives against Option 3.
- Matching the runner's drive of a repository, `[accounts.<account>.drives.<name>]`, to an attached drive by its name. No claim makes the runner's names the cloud's, and a drive's name in `host.toml` is optional.
- Asking flume host `{"ask":"drives"}`. It gives each drive whose store is open, the drives of held places among them, and not the drives the host is attached to.

### 3. The attachments are read through weir-attach, and weir's crates move to 4ab932d

A new module, `crates/boomdrive/src/attached.rs`, holds the read:

- `Attachments`, the accounts folder: found at each read from the variables of the environment the runner started in, `$XDG_CONFIG_HOME/flume/accounts`, else `$HOME/.config/flume/accounts`, as `flume_host::Where::Env` keeps the variables it reads; or at a folder a test gives.
- `drives(&self) -> Vec<String>`: each drive id that `weir_attach::read_attachment` reads from `<folder>/<account>/host.toml`, the accounts in order of their folder's name, each id once, sorted. A missing folder, a folder that cannot be read and a file that does not read name no drive.
- `Drive::of(drives)`: the drive a launch names, `One(id)`, `None` or `Several(ids)`, and its id, `local` for the last two.
- `Several`, kept across passes beside the part's `Least`, says the line once while the drives it read stand: `boomdrive: <label>: the host's attachments name the drives <a>, <b>, so each place goes to the drive local`.

`Carrier` gains `attachments: &Attachments` and `several: &Several`, which `run.rs` builds from the runner's environment as it builds `Where`. `LaunchArgs` gains `drive: String`, and `launch_args` sets it from `Attachments::drives`. `Cli::launch` names `--drive <drive>` after `--name`.

The runner reads `host.toml` only through `weir-attach`, the crate whose form flume writes and reads (`a-hosts-attachment-lies-in-flumes-configuration-folder`). It writes nothing in the accounts folder (`a-tools-file-is-written-only-by-its-own-module-by-hand-or-by-a-local-layer`) and reads no key: `read_attachment` reads the file alone.

weir's crates move together, as `Cargo.toml`'s comment holds them, to `4ab932d`, the revision flume v0.41.0 takes, so the runner reads the form the set's flume writes. At `4ab932d`, every crate of the runner's workspace checks, and only `crates/boomdrive/tests/inboxes.rs` fails to build: `weir_capture::Capture` holds `facts`, and `weir_capture::Taken` holds `rule_move`. `nix/packages/git-crates.nix` gives each git crate of `Cargo.lock` the revision `4ab932dba7e9e4f0b9631b481fa0da7fd7dc59d3` and the hash `sha256-gFg8Dv2hCyjL8rcXwFJ5VHV2N4V6MSBH60zRlVyvx8A=`, the hash flume v0.41.0's own `git-crates.nix` holds for weir's tree there.

Not taken:

- `weir-attach` alone at `4ab932d`, the other four at `5e3f128`. `git-crates.nix` keys each crate by `<name>-<version>`, so `weir-bounded-0.0.0` at two revisions has no key, and the set's package would not build.
- The runner's own read of `drives` with `toml`. Each tool reads the file through `weir-attach`, so a second reader of weir's form would drift from it.

### 4. The runner speaks protocol 4 with flume host

`flume_host::PROTOCOL` is 4. The `status` and `subscribe` asks, their `repositories`, the documents and the refusal in a document are protocol 1's, so nothing else of `flume_host.rs` changes. An answer that names another protocol, as flume host 0.38.3's names 1, is refused as today, naming both. The runner asks none of the store asks of protocol 4: they are for flume's own processes, and a place's status is what the runner carries (core.11).

The runner reads each place back as it does today: its status by its location, through the subscription's listing and `flume status --repository <container> <place>`. flume reads it from the store of the place's drive, the one its launch named, so the place the runner launched into a drive is read from that drive's store, and its status names the drive.

### 5. No code reads the runner's record from before the upgrade

flume and sluice hold no code that reads, migrates or rewrites the state of an earlier release, and the state of the earlier release is reset at the upgrade (`an-upgrade-of-flume-or-sluice-starts-with-no-state`). That claim binds flume and sluice. The runner holds the same rule for its records of flume's places, for the claim's own reason: a place is work in flight, and once its work lands, its record is in git and in its drive's plan. The runner keeps two records of the places it launched. Its report names each place by its location (`<data>/control/report.json`, `answer.place_dir`) and carries its last status. Where its control plane is crew's, the runner's branch of the drive's state repository, `<label>/runner/<host>`, holds `places.rec`, `previews.rec`, `unleased.rec` and `answers.rec`, which name flume's places too (`crates/boomdrive-crew/src/read.rs`, `FILES`; `write.rs`). After the reset, no flume holds a place that either record of before names.

So the change adds no code that reads, migrates, rewrites or refuses those records. Its move is a host's, by hand, named in the release's notes (`a-release-that-changes-a-kept-field-names-the-hosts-move-in-its-notes`), as one `Host-move:` footer for each step, the first four on the commit that moves the set to flume v0.41.0 and the last two on a later commit of the bolt, which the notes list under `Moving a host` in that order. The last two are the ones every change that moves sluice's or Flume's version names (README, Moving a host):

> Host-move: Wait until no work is in flight: the control plane carries no launch, act or preview of the host's. Then stop the runner and flume host.
>
> Host-move: Remove flume's state, as flume v0.41.0's release asks.
>
> Host-move: Remove the runner's records of flume's places. On each `<label>/runner/<host>` branch of the drive's state repository, remove `places.rec`, `previews.rec`, `unleased.rec` and `answers.rec` in one commit. Push it without force while the runner is stopped. Move `<data>/control/report.json` aside.
>
> Host-move: Switch the host to this release. Then start flume host, then the runner.
>
> Host-move: Before you remove flume's state, see that no submission is queued and no place is open on the host.
>
> Host-move: Move every host that serves the same repositories through sluice to this release with this one, by the same steps.

The runner then starts with no record of a place, and reads none of flume's earlier places. With no work in flight, the control plane has let go of each of the host's launches, so the share a part takes from its pull, where the report file is missing, holds no place either (work-into-flume, "A part the report file does not hold takes its share from its pull"). A runner's branch whose four files are missing reads as holding none of them.

Not taken:

- A report file of a new name. It reads nothing of before too, and leaves the old file on every host for no reason.
- Reading a launch's record only where it names a store. It reads the record of before to refuse it, the guard `a-release-that-changes-a-kept-field-names-the-hosts-move-in-its-notes` names as breaking it.

### 6. Where each behaviour is proven

- `attached.rs`'s units: one drive, none, two accounts naming one drive, two drives, a file that does not read, a missing folder, a file written between two reads, the folder found from `XDG_CONFIG_HOME` and from `HOME`, each over `host.toml`s that a test writes by `weir_attach::write_attachment` in a scratch folder. And `Several`, said once while the drives stand and again once they change.
- `flume.rs`'s units: `LEAST` and its words. `crates/boomdrive/tests/flume.rs`: the stub `flume`'s argv names `--drive`.
- The pass over the fake Flume, `crates/boomdrive/tests/offers.rs` and `bolts.rs`: each launch's `LaunchArgs` names the drive the bench's accounts folder gives, and the line for several drives is said once. The bench gives the carrier a scratch accounts folder.
- `crates/boomdrive/tests/flume_host.rs`: a stub flume host that answers protocol 4 is read, one that answers protocol 1 is refused, naming both. The binary's tests' stub flume host, `fakes::serve`, answers protocol 4.
- The set's own flume v0.41.0, `crates/boomdrive/tests/family.rs`, in a flume home of the test's own (below).

**Shown against flume v0.41.0.** `family.rs` already runs the set's flume on a scratch host: its state, configuration and socket folders are in the test's scratch folder, and the test starts the set's `flume host` there as a child in a process group of its own and ends it at its drop (`common::Resident`). It never reaches the host's own flume host or folders. Every family test that asks the set's Flume to launch, confirm or relay starts that flume host first, since each such command reaches flume host first. Two new tests:

- `a_place_the_runner_launches_goes_to_the_attached_drives_store`: the scratch home holds `.config/flume/accounts/acct-1/host.toml`, written by `weir_attach::write_attachment`, naming `drv-a` at `http://127.0.0.1:9`, where nothing answers. A scratch origin `example/widgets` declares, in its `.config/flume.toml`, a kind `note` that does not land, of one stage whose agent is the scratch pool's. The runner keeps its clone (`scratch.pass`). `attached::Attachments` over the scratch folder gives `drv-a`. `flume::Cli` over the set's Flume launches `note` named `x` there with that drive, as `launch_args` builds a launch. Then the set's `flume store --json` holds the place's `store_id` in `flume_drv-a` and in no other store, and `flume_host::status` over the set's socket, naming the clone's folder, gives the place with `drive` `drv-a` and that `store_id`, and the clone's folder under `repositories`. A trial of these steps by hand against flume v0.41.0's build, in a scratch home, launched the place into `flume_drv-a`, and its flume host answered the hello with `protocol` 4.
- `a_place_the_runner_launches_goes_to_flume_local`: the same with no accounts folder: the launch names `local`, and the place is in `flume_local` alone.
- `the_runners_link_to_the_sets_flume_host`: `flume_host::status` and a `Subscription` over the set's socket each read a document naming the clone's folder.

The store of `drv-a` asks its sync's token of the key kept under the scratch file's path, which no credential store keeps, so no connection is made and nothing leaves the host, as flume's own test of two drives runs (`a-store-syncs-with-its-object-while-host-toml-names-its-drive`).

## Risks / Trade-offs

- [weir's four crates move 432 commits, and `weir-signals` and `weir-capture` read millpond's inbox.] → Every crate checks at `4ab932d`. The task that moves the pin runs the inbox's tests, `crates/boomdrive/tests/inboxes.rs`, and `boomdrive-crew`'s tests, which take `weir-branch` and `weir-capture`, so a behaviour of weir's that changed is found there.
- [A host attached to two drives launches every place into `local`, so none reaches a drive's store.] → The runner says so, once while it stands. A later change can carry a drive in the offer.
- [A `host.toml` that does not read names no drive, so the host's places go to `local` without a word of the runner's.] → flume host says the file and why on its standard error, at the store's opening. The runner mirrors flume's read, so the two never disagree on a place's drive.
- [A host upgraded with work in flight keeps launches whose places no flume holds.] → The release's notes ask for no work in flight. Such a launch's status stays as last carried, and its acts are refused with Flume's words, as for any place Flume no longer stands. Its control plane lets it go.
- [The family tests read the user's credential store for a key under a scratch path.] → The key is never there, so nothing is read or written, as in flume's own test of two drives.

## Migration Plan

The release's notes name the host's move (Decision 5). No code moves anything, and the tree holds no code for the move. Rollback is the release before with flume 0.38.3, whose runner reads no record of the new release's places: the same move, the other way.
