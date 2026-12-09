# Design

## Context

See proposal.md, Why. The runner's keeping pass and its control passes run apart, each on its own timer. The keeping pass, `keep` in `crates/boomdrive/src/pass.rs`, finds a configured repository's clone among those `clone::find` gives. A folder of `repositories/<owner>/` is found as the runner's clone only where its bare repository records `boomdrive.address` and that address is the folder's own, ignoring case. Where no clone is found and a folder stands at the container, the pass says `<address>: left: <container> is not a clone the runner made, so none is made` and goes on. It records nothing of that folder, and it says the same words whether the folder records no address or records another repository's. Where a clone cannot be made, the pass says `<address>: not cloned: <why>` and keeps the entry in `<data>/status.json`'s `not_cloned`, which `boomdrive status` prints.

A control pass, `Carrier::carry` in `crates/boomdrive/src/carry.rs`, reads the clones through `Clones`, which `run.rs` builds at each pass as `Configured` from `Keeper::found` and the configuration. The hello names each drive's repositories whose clone is made (`drives`) and each drive's target (`targets`). It names nothing of a repository whose clone is not made. crew's implementation keeps the latest hello's `drives` and `targets`, and writes `repositories.rec` and `drive.rec` from them at every write of `<label>/runner/<host>`. The hosted implementation takes only some fields of the hello into its protocol's hello.

Claims this design relies on:

- `the-runner-reports-each-repository-it-leaves-and-why`: the decision this change carries out. The runner names, in its hello and on its runner branch, each repository of its drives that it does not keep, with why. It still leaves the folder as it is, and follows no move.
- `the-runner-names-each-view-it-leaves-and-boomdrive-status-lists-them`: the runner keeps what it leaves in its status, which the pass writes whole and `boomdrive status` prints. A left folder joins the views and the clones not made there.
- `a-connected-host-clones-each-repository-registered-to-its-drives`: a repository registered to a drive is kept as a configured one is, so it is named unkept as a configured one is.
- `flume-host-keeps-only-the-repositories-its-drives-name` and `flume-hosts-clone-is-the-hosts-one-clone-of-a-repository`: the runner makes no clone over a folder it did not make, and touches no such folder.
- `reads-go-through-the-resident` and `a-host-has-no-runner`: the runner keeps no socket. A reader of what the runner left reads the runner's own record of it: its status on the host, or its branch.
- `a-tools-file-is-written-only-by-its-own-module-by-hand-or-by-a-local-layer`: the runner writes its own status and its own branch, and no file of another tool's.
- `no-drive-delays-another-drives-work`: each part reads the status in its own pull, and no part waits on the keeping pass or another part for it.
- `one-accounts-connection-carries-only-that-accounts-work`: the hosted hello stays as it is.
- `the-crew-control-plane-runs-crews-command-after-a-report`: that command runs only where a write changes a `Place`, so a change of `unkept.rec` alone runs nothing.
- `a-code-comment-says-its-point-or-names-a-claim`: each comment this change adds names the decision by its name.

The design makes no decision beyond `the-runner-reports-each-repository-it-leaves-and-why`. The choices below say how it is carried out, and are cheap to change.

## Goals / Non-Goals

**Goals:**

- A reader of a crew partition's runner branch reads each repository of the partition's drive that the runner does not keep, and why, as the runner said it.
- The pass's line, `boomdrive status` and the hello name one unkept repository in the same words.
- A folder that holds a clone of a moved repository says so.

**Non-Goals:**

- Following a moved repository, or changing the folder the runner leaves. The person removes the repository and adds it again.
- The hosted protocol. Its hello does not carry `unkept`, and its version does not change.
- crew's reading of `unkept.rec` and its bolts naming the repository. crew holds the descriptor and reads the file in a change of its own.
- A repository whose clone has not yet been tried. The runner has not left it, and the next keeping pass makes its clone.

## Decisions

### Decision 1: The keeping pass records the folder it leaves in its status, and the control pass reads the status

The keeping pass is the one place that decides a repository is left. It records that finding in `<data>/status.json`, beside the clones not made, and the control pass reads the status at each pull. The hello reports the keeping pass's finding and makes no finding of its own.

`Status` gains `folders_left`, each a `FolderLeft`: `address`, `folder`, the container's path, and `clone_of`, the address the folder's clone records, where it records another. Like `not_cloned`, it is left out of the file where it is empty and read as none where the file lacks it, so a status written before reads.

The keep sets the entries:

- A folder left at the container sets its `folders_left` entry and removes its `not_cloned` entry.
- A clone that is found, made or not made removes its `folders_left` entry, whatever its fetch's outcome, since a folder found as the runner's clone of the repository is no folder left.
- A repository the configuration no longer keeps loses its entry at the end of a pass, in `forget_dropped`, as its other entries do.

`Cloned` in `pass.rs` gains `FolderLeft(FolderLeft)` and a variant for a clone found whose fetch failed, so that `with_not_cloned` and a new `with_folder_left` each take what the keep found.

Considered and not taken:

1. The control pass reads the file system itself, finding each configured repository's container and reading what its bare repository records. It would run git in every pull, and it would make a second finding beside the keeping pass's, which can differ from it.
2. A file of its own beside `status.json`. The status is already the runner's record of what it leaves, and `boomdrive status` already prints it.

### Decision 2: A folder's clone of another repository is named by the address it records

`clone.rs` gains a read of the address that a folder's bare repository records under `boomdrive.address`, where it parses and is not the folder's own, ignoring case. The read takes the one call that `records` makes, `git config --local -z --get-regexp ^boomdrive\.`, and reads a failure of the call as no address. Where it gives an address, the line is `<address>: left: <folder> is a clone the runner made of <other>, so none is made`. Where it gives none, the line stays as it is: `<address>: left: <folder> is not a clone the runner made, so none is made`. A link, a file or an empty folder at the container gives none.

`status.rs` gives each entry's words once: `FolderLeft`'s, `left: <folder> is …, so none is made`, and `NotCloned`'s, `not cloned: <why>`. The pass's line, `boomdrive status`'s line and the hello's `why` are each `<address>: <words>`, or the words alone. So the three never name one repository differently.

Considered and not taken:

1. Reading origin's URL from the folder's config. The runner fetches over https by its own URL and records the address it made the clone for, so `boomdrive.address` is the record that says whose clone a folder is.
2. One word for both causes. A moved repository is the case that the decision names, and a reader acts on it differently: the person removes the repository and adds it again.

### Decision 3: The hello's `unkept` names each drive's repositories from the status, read at the pull

`Hello` gains `unkept`, a `BTreeMap<String, Vec<UnkeptRepository>>`: each drive of the configuration, by its name, with each repository it names that the runner does not keep, in the configuration's order. `UnkeptRepository` holds `address`, as the configuration writes it, and `why`, the words. A drive that names none is named with none, as `drives` names a drive with no clone made.

`Clones` gains `unkept()`. `Configured` gives it from its drives, its clones and the status that it is given: for each address that a drive keeps and whose clone is not made, the status's `folders_left` entry, else its `not_cloned` entry, of that address, compared as GitHub compares addresses, with the entry's words. `run.rs`'s `carry` reads `status::read` of its data directory once for the pass and gives the status to `Configured`. A status that is missing or does not read is given as none, and the pull names no repository unkept. The keeping pass names such a status at its next pass, and writes it whole. The control pass says no line of it, so a status that does not read gives one line for each keeping pass and none for each pull.

`FakeClones` in `tests/fakes/mod.rs` gives each unkept repository that a test sets.

Considered and not taken:

1. A list of addresses with no drive, as `repositories` and `draining` are. crew's implementation writes only the partition's drive's repositories on its branch, as `repositories.rec` does, and it would find each repository's drive again from `drives`, which names no repository whose clone is not made.
2. A `why` as a kind and its words apart. The runner carries each tool's words as the tool gave them, and crew's bolts name the words. A kind can be added beside the words later, read as none where a hello lacks it.
3. Leaving the clones not made out of `unkept`. A repository whose clone the forge refuses leaves its bolts unlaunched as a left folder does, and the decision names each repository of the drives that the runner does not keep.

### Decision 4: `unkept.rec` holds one `Unkept` for each repository of the partition's drive

crew's implementation writes `unkept.rec` at every write of the runner's branch, as it writes `repositories.rec` and `drive.rec`: at a report, from the `unkept` of the partition's latest pull, and at a pull that claims or withdraws, from the hello it was handed. `Crew` keeps the latest hello's `unkept` beside its `drives` and `targets`. The file holds one `Unkept` for each repository that the hello names unkept in the drive that the partition's label names, in the hello's order. Where the hello names none, or no drive has the label, the file is the descriptor alone. The descriptor, which this repository proposes for crew to hold, as it proposes `drive.rec`'s, `previews.rec`'s and `unleased.rec`'s:

```
%rec: Unkept
%doc: A repository of the drive the branch's label names that the runner does not keep on its host, and why, in the words the runner said it with.
%key: Repository
%mandatory: Repository Why
%allowed: Repository Why
```

An example of the file on a host where a repository moved:

```
%rec: Unkept
%doc: A repository of the drive the branch's label names that the runner does not keep on its host, and why, in the words the runner said it with.
%key: Repository
%mandatory: Repository Why
%allowed: Repository Why

Repository: example/app
Why: left: /Users/someone/.local/share/boomdrive/repositories/example/app is a clone the runner made of elsewhere/app, so none is made
```

A write's commit names `unkept <address>` for each record that it adds, changes or removes, after `drive` and before `previews` in the order that `write::what` names the files. `read::FILES` names `unkept.rec`, so each write compares the file with the tip's, and a branch without the file gains it at the first write after the upgrade. `Texts::unkept` is written at every write, after `drive.rec` in `by_path`.

Considered and not taken:

1. Writing `unkept.rec` only where a repository is or was unkept, as `previews.rec` is. A reader could not then tell a runner that keeps every repository from a runner of an earlier release.
2. A field in `repositories.rec`. Its descriptor is crew's own, byte for byte, and crew's reader holds it. A new file changes nothing that crew reads today.
3. Every drive's unkept repositories on every branch. A branch is its partition's drive's, as `repositories.rec` is.

### Decision 5: The interface's version stays 1

`unkept` is read as none where a hello's JSON lacks it, and is written always, as `drives`, `targets` and `repository_statuses` were added. No implementation refuses a hello by its fields, so the version stays 1. The hosted plane's v7 hello takes nothing of it.

### Decision 6: The README says it

"Running on a host" says the left folder's two causes and `folders_left` in the status, and `boomdrive status`'s line for each. "Carrying the control plane's work" says that each pull's hello names each drive's unkept repositories, and that crew's implementation writes `unkept.rec`, with its descriptor and an example, beside `drive.rec`.

## Risks / Trade-offs

- [The hello names what the last keeping pass found] → A folder the person removes shows as unkept until the next keeping pass, which makes its clone, and a clone made since is never named, since `Configured` drops each entry whose clone it finds made.
- [The `why` holds the data directory's path, which reaches crew's state repository] → `repositories.rec` already names each clone's folder on the same branch. No other host's or person's path goes there.
- [crew does not read `unkept.rec` until it holds the descriptor] → The file is the runner's report and is ready for crew to read. Until crew's change lands, crew reads the branch as before.
- [Every runner branch gains one commit at the first report after the upgrade] → The commit names no `Place`, so crew's command does not run for it.
- [An earlier release reads a status that holds `folders_left` as not the runner's] → Only on a rollback. It names the file and writes it whole again at its next pass, as it does any status it cannot read.

## Migration Plan

No host takes a step by hand. The upgrade's first keeping pass records each folder it leaves in the status, and its first report writes `unkept.rec` on each partition's branch. A rollback leaves the file on the branch as last written, and crew reads none of it.
