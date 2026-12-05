# Design

## Context

See proposal.md for why.

**The configuration today.** `crates/boomdrive/src/config.rs` reads two layers. The managed layer's drive, `[accounts.<account>.drives.<drive>]`, holds only `repositories` (`accounts`, the refusal "a drive holds only `repositories`"), read into `config::Drive { name, repositories }`. The local layer, `config.local.toml`, may set only the keys that `local_keys` lists: each drive's `repositories` and each key that a control plane's implementation lists. `over` reads it over the managed layer: a key that a `pin` holds is passed over, each drive's repositories are added by `add_drives`, and a control plane's key replaces the managed layer's. A key that the local layer may not set, or a value that the reading refuses, leaves the local layer not taken, and the managed layer is read alone. The runner reads both layers at every pass.

**The launch today.** At each offer's turn, `carry.rs` reads `Carrier::attachments.drive()`: the drives that every account's `host.toml` names, read through `weir_attach::read_attachment`. It names the one drive, else `local`, and `attached::Several` says one line where they name several (`crates/boomdrive/src/attached.rs`). The pass reads the repositories through `Clones`, which `Configured` gives from the configuration and the clones found at each pass. `Clones::drives` already gives each configured drive with its kept repositories, for the hello.

**weir's form of a drive's id.** `weir-attach` at `4ab932d`, the revision that the runner and the set's flume take, reads a drive's `id` in `host.toml` as a string that is not empty, and refuses no other form. The cloud gives UUIDv7 ids today, and the runner's tests name drives `drv-a` and `drv-b`.

**flume's side.** `flume launch --drive <id>` gives the place that drive where an attachment of the host names it, and `local` otherwise. flume host serves `local` and each drive that an attachment or a held place names, one store for each (`flume-host-serves-each-drive-an-attachment-or-a-held-place-names`).

**The Nix module.** `nix/modules/options.nix` declares a drive's `machine`, `stream` and `repositories`. A key that it does not declare fails evaluation. `nix/modules/accounts.nix`'s `fileOf` writes each drive's table of the runner's file as `{ repositories = <addresses>; }`. `nix/tests/file.nix` holds each value of `nix/tests/settings.nix` to its rendered file under `nix/tests/files`, byte for byte. `crates/boomdrive/tests/module_files.rs` reads each of those files with the runner's own reader.

**What binds this design.** It carries out the accepted decision `a-launch-goes-to-the-cloud-drive-its-repositorys-drive-names`, which supersedes `the-runner-launches-into-the-one-drive-its-host-is-attached-to`, as the accepted narrative `where-each-drives-work-goes` explains it. It relies on these accepted claims: `a-places-drive-is-the-one-its-launch-names`, `a-host-that-is-not-attached-serves-one-drive-named-local`, `a-hosts-attachment-lies-in-flumes-configuration-folder`, `a-hosts-attachment-is-host-toml-alone`, `flume-host-serves-each-drive-an-attachment-or-a-held-place-names`, `a-store-syncs-with-its-object-while-host-toml-names-its-drive`, `a-drives-repositories-are-the-ones-registered-to-it`, `flume-runs-a-launch-as-planning-gave-it`, `a-tools-file-is-written-only-by-its-own-module-by-hand-or-by-a-local-layer`, `each-tools-module-writes-its-own-file-from-one-option-per-key`, `no-drive-delays-another-drives-work`, `a-release-that-changes-a-kept-field-names-the-hosts-move-in-its-notes`, `each-release-names-each-tools-least-version`, `logic-is-tested-as-units-and-few-tests-run-the-binary`, `a-gate-test-asserts-no-real-time-bound`, `no-private-text-or-real-host-name-in-the-repository`, `no-credential-in-the-repository` and `names-use-the-domains-terms`.

It departs from `wrong-input-is-one-table-of-cases-for-each-input`, as the configuration's reader does today: the configuration's refusals are unit tests of their own, with no table of cases. The new refusals go beside them, and moving the configuration's refusals into one table is a change of its own. It proposes no new claim: each decision below carries out a point of the accepted decision or of the narrative.

## Goals / Non-Goals

**Goals:**

- Each drive of the configuration names its drive in the cloud, from the Nix module or from `config.local.toml`.
- Each place goes to the cloud drive that its own drive names where an attachment names it, and to `local` otherwise.
- A person sees, once, why the places of a drive that names a cloud drive stay on the host.

**Non-Goals:**

- A drive named by an offer. No version of the runner's protocol, and no record of crew's, names a drive.
- A call to the cloud to find a drive. `host.toml` names no repositories, and the runner reads no store.
- `boomdrive setup` taking a cloud id. A host that it set up names a drive's `cloud_id` in `config.local.toml`.
- A crew partition or a hosted partition naming a cloud drive. A partition is a control plane's, and the drive already names it (the decision's Option 2).
- The launcher, Flume's streams and crew's drives. None of them reads a drive's cloud id.

## Decisions

### 1. A drive's `cloud_id` is a string that is not empty, read as weir reads a drive's id

`config::Drive` gains `cloud_id: Option<String>`. The managed reading takes `cloud_id` in a drive beside `repositories`, and its refusal of another key says "a drive holds only `repositories` and `cloud_id`". A `cloud_id` that is not a string, or is empty, is refused, naming `accounts.<account>.drives.<drive>.cloud_id` and the line, as each refusal of the configuration does. A drive with no `cloud_id` names none. Two drives may name one `cloud_id`.

weir-attach owns the form of a drive's id in `host.toml`, and the runner matches `cloud_id` against the ids that weir-attach reads. So the runner refuses only what weir-attach refuses, an empty id, and holds no form of its own (the family's rule: where two tools do one thing, one owner).

Not taken:

- A UUID form. The cloud's ids are UUIDv7 today, but `host.toml`'s form is weir's, which takes any id that is not empty, and a second form would refuse ids that a host's attachment names.
- Refusing two drives that name one `cloud_id`. No claim maps one cloud drive to one drive of the host. A person may split one cloud drive's repositories over two drives of the host, each with its own stream, and each place still goes to a drive that its own drive names. This is cheap to change later.
- Naming the cloud drive by its name in `host.toml`. The name is optional there, and a member can rename a drive (the decision's Option 4).

### 2. The local layer sets `cloud_id` only on a drive that the managed layer names

`local_keys` lists `accounts.<account>.drives.<drive>.cloud_id` beside `repositories`. `over` takes the local layer's `cloud_id` units apart from its repositories. After `add_drives`, each `cloud_id` unit is set on the managed layer's drive of that name under that account, and replaces the managed layer's `cloud_id`, or names one where the managed layer names none. The lookup is in the managed layer alone, so a drive that only the local layer's repositories declare does not take it. Where the managed layer names no such drive under that account, or the value is not a string that is not empty, the local layer is not taken, and the fault names the key by its dotted path and the drive. A `pin` holds `cloud_id` as it holds any key that the local layer may set: `accounts`, `accounts.<account>.drives.<drive>` and `accounts.<account>.drives.<drive>.cloud_id` each pass it over, since `pins` accepts a key that `local_keys` lists, and `over` passes over each unit under a pin.

The narrative `where-each-drives-work-goes` gives the rule: "The local layer sets `cloud_id` only on a drive that the managed layer names." A host's managed layer declares the drives whose work the host's owner meant to connect, and a drive that a control plane's local layer declared cannot be pointed at a cloud drive by the same layer.

Not taken:

- `cloud_id` on any drive that the two layers name together. It lets the local layer alone, which a control plane can write, declare a drive and send its places to a cloud drive.
- Passing over a `cloud_id` on a drive that the managed layer does not name, and taking the rest of the local layer. A fault of the local layer leaves it not taken everywhere else in the configuration, and one rule is easier to read.

### 3. A launch names its drive from its repository's configured drive and the attachments

`Clones` gains `cloud_drive(address) -> Option<(drive, cloud_id)>`: the name and the `cloud_id` of the configured drive that keeps the address, where that drive names a `cloud_id`, and none otherwise. `Configured` keeps each drive's `cloud_id` beside its addresses, from the configuration of the pass. The fake clones of the tests, `FakeClones`, give a drive's `cloud_id` where a test sets it.

`attached.rs` replaces `Drive` and `Several`:

- `Attachments::target(cloud_drive) -> Target`, read now: `Target::Cloud { drive, id }` where the drive's `cloud_id` is one of `Attachments::drives`; `Target::Unattached { drive, id }` where it is none of them; `Target::Local` where the launch's drive names no `cloud_id`. `Target::id` is the id for `Cloud`, and `local` for the other two.
- `Unattached`, kept across a part's passes beside its `Least`, as `Several` is: for each drive, the `cloud_id` it last said. It says `boomdrive: <label>: the drive <drive> names the cloud drive <id>, which no attachment of the host names, so each place of it goes to the drive local` where a `Target::Unattached` names an id other than the one last said for that drive. It forgets the drive at a `Target::Cloud` of it, so the line is said again once an attachment has named the id and then names it no more.

At each offer's turn, `carry.rs` reads `clones.cloud_drive(repository)`, then `attachments.target(..)`, hands it to `Unattached::read` with the pass's lines, and gives `target.id()` to `launch_args`. The configuration is read at every pass and the attachments at each launch, so a `cloud_id` written into either layer is taken at the next pass, and an attach made while the runner runs is taken at the next launch. A launch in a repository that no drive names cannot be offered, since an offer is taken only for a repository the runner keeps. Where one were reached, `cloud_drive` gives none, and the launch names `local`.

The runner keeps flume's rule for the target: flume gives a place `local` where no attachment names its drive. The runner names `local` itself in that case, so the place's drive is the one the launch names, and the line says why. One part's line is said apart from another's, each with its label, as each part's lines are.

Not taken:

- Naming `--drive <cloud_id>` whatever the attachments say, and leaving flume to give `local`. flume would give the same drive, but the runner would say nothing, and a person would not see why the drive's places stay on the host.
- Refusing the launch where the `cloud_id` is not attached. Work would stop until a person attaches the host, and the decision gives `local`.
- Giving the line once per drive for the whole run. A drive that loses its attachment would then say nothing.
- Reading the attachments once per pass. An attach made during a pass would wait for the next pass, and a read is a listing of one folder and a few small files.

### 4. The Nix module writes `cloud_id` where the host sets it

`options.nix`'s drive gains `cloud_id = unset types.nonEmptyStr "<its description>"`, null by default. `accounts.nix`'s `fileOf` writes each drive's table as `{ repositories = <addresses>; }`, with `cloud_id` where it is not null, so the runner's file holds the key only where the host sets it (`each-tools-module-writes-its-own-file-from-one-option-per-key`). `drivesOf` is unchanged: the launcher, Flume's streams and crew's drives read no cloud id.

`nix/tests/settings.nix` gains a value `cloud`, the account `own` with the drive `home`, keeping `agentplot`'s `flume` and naming `cloud_id = "drv-a"`, and the drive `garden`, keeping `example`'s `crew` and naming none. `nix/tests/files/cloud.toml` is its rendered text. `file.nix` holds it to that file, and holds a drive's `cloud_id = ""` to fail evaluation. `module_files.rs` lists `cloud.toml` among the rendered files and reads it with the runner's reader, `home` naming `drv-a` and `garden` naming none.

Not taken: the key in `settings.accounts`. `settings` names no accounts, and evaluation fails where it does.

### 5. The README, and the host's move in the release's notes

`README.md` names `cloud_id` in the configuration's drive and in its local layer, `services.boomdrive.accounts.<account>.drives.<drive>.cloud_id` in the install with nix, and the drive that each launch names in the control pass, with the line for a `cloud_id` that no attachment names. It drops the words for several attached drives.

The commit that changes the launch carries one `Host-move:` footer: write each drive's id in the cloud as `cloud_id` on its drive, in `services.boomdrive.accounts.<account>.drives.<drive>.cloud_id` or in `config.local.toml`, and a drive that names none keeps each new place on the host. A host attached to one drive sent every place to it before, and without this step its places stay on the host (`a-release-that-changes-a-kept-field-names-the-hosts-move-in-its-notes`).

## Risks / Trade-offs

- [A host that upgrades without writing `cloud_id` keeps every new place on the host.] → The release's notes name the move. Each launch of a drive that names no `cloud_id` names `local`, which the place's status shows as its `drive`.
- [A host that writes `cloud_id` and then runs an older runner has its configuration refused, since that runner reads no `cloud_id`.] → To roll back, remove `cloud_id` from both layers first. The release's notes name the move forward alone.
- [A `cloud_id` with a typing error never matches an attachment.] → The line names the drive and the id once while it stands, and each place stays on the host rather than in another drive's store.
- [A place already held in a drive's store keeps it after the drive's `cloud_id` changes.] → A place's drive is the one its launch named, and flume keeps serving it (`flume-host-serves-each-drive-an-attachment-or-a-held-place-names`). Only new launches take the new id.

## Migration Plan

1. Release the runner with this change. Its notes carry the `Host-move:` step.
2. On each host, write each connected drive's `cloud_id`, through the Nix module and a rebuild, or in `config.local.toml` with no rebuild. The next pass takes it.
3. To roll back, remove each `cloud_id` from both layers, then run the earlier release.
