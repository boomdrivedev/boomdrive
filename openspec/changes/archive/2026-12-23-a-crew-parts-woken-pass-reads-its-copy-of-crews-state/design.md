# Design

## Context

See proposal.md for why, with the counts. What shapes the approach:

- `Store::tip` (`crates/boomdrive-crew/src/read.rs`) fetches one branch, then reads it. Everything a pass reads goes through it: `Store::main`, `Store::runner` for each host that `Store::hosts` lists by `git ls-remote`, and the first step of `write::write`. Each file read is one `git cat-file`: 4 for `<label>/main` and 7 for each runner's branch.
- A pass that claims reads every other runner's branch a second time, between the claim's write and what it gives.
- `Bell::wait` (`crates/boomdrive/src/run.rs`) answers `Rang::Due` both for the timer and for a change heard, and `carry_on` times the next pass from the start of whichever ran. So a change heard every 15 seconds puts the timer off without end.
- `ControlPlane::pull` takes the hello and the report, and nothing says why the pass runs.
- weir-branch at the pinned `d9d6029e` gives `Remote::fetch(names, prefixes)`, one call for many branches that also prunes the deleted, `Remote::branches(prefix)`, which lists them from the copy, and `write`, which forms on the copy's tip, pushes, and leaves the copy at its commit.
- The runner holds its data directory's lock, and each partition has a cache of its own, so nothing but the part's own fetches and writes moves its copy.

Claims relied on: `sluice-host-alone-fetches-and-only-when-an-act-asks`, `a-host-fetches-only-for-an-act-even-under-load`, `weir-branch-reads-its-copy-and-a-write-fetches-only-after-a-refused-push`, `no-drive-delays-another-drives-work`, `no-try-of-a-git-call-to-a-remote-runs-past-thirty-seconds`, `the-runners-processes-go-through-weir-residents-child-call`, `the-runtime-flavour-is-chosen-in-main-and-tests-pause-tokios-clock` and `the-crew-control-plane-runs-crews-command-after-a-report`. The design departs from none of them and proposes no new one: what it decides is this change's alone.

## Goals / Non-Goals

**Goals:**

- One fetch of crew's state at each pass of the timer, and none at any other, but after a refused push.
- No process at a woken pass that has nothing to push.
- Two runners never launch one request, as today.

**Non-Goals:**

- The processes a control pass starts outside crew's implementation: the hello's three `--version` calls, millpond's ticks and sluice's reads.
- Any change to crew, to weir or to the files on a runner's branch.
- A bound on `poll_interval`: a configuration that sets `10s` fetches each 10 seconds, as its person chose.

## Decisions

### D1. The pull is told why its pass runs

`ControlPlane::pull` takes a third argument, an enum of `boomdrive-control` with two values: a change of Flume's status alone made the pass due, or anything else did. `Rang::Due` carries it out of `Bell::wait`, where both facts are known: the part's own wake or the due instant wins over a change heard. `Carrier::carry_pass` takes it and hands it on, and `Carrier::pass`, which `run --once` uses, passes the other value.

Not taken:
- crew keeping a clock of its own and fetching once a minute has passed. The runner owns the timer, two clocks drift apart, and a woken pass would then fetch.
- A second trait method for a woken pull. Every implementation would hold two entries to one act, and a default would hide which one an implementation chose.
- A field of the hello. The hello goes over the hosted protocol, which this must not change.

### D2. A woken pass leaves the timer alone, and the timer keeps the floor after it

`carry_on` keeps the start of the last pass that no change made due. The timer's instant is that start plus `poll_interval`, and, after a woken pass, no sooner than that pass's start plus the part's floor. `next_due` takes this instant in place of a start and an interval, and still brings it forward for a lease.

So a fetch comes 60 to 75 seconds after the one before under any load, and never two within a minute. No two passes begin within 15 seconds, so any minute holds four at most, as `a-host-fetches-only-for-an-act-even-under-load` counts them.

Not taken:
- Leaving the timer's pass at its instant, which gives five passes in some minutes.
- Holding a change until the timer's pass where the two are close, which makes a status wait up to 30 seconds in place of 15.
- Timing from the due instant and not from the start, which can put two fetches 55 seconds apart.

The rule is the same for a hosted part, whose floor is zero: a lone change there no longer puts the timer off, so it can cost one pass more in a minute. A rule for each kind of part would save that pass and cost a second meaning of the timer.

### D3. One fetch, then the readings are kept in memory

The store gets one fetch for a partition: `Remote::fetch(&["<label>/main"], &["<label>/runner/"])`. `Store::tip` reads the copy only. `Store::hosts` becomes `Remote::branches` under the prefix, so `git ls-remote`, its limit, its words, `REDIRECTS` and the store's child call go. The crew keeps its child call for crew's own command.

`Crew` keeps, for each partition, what it last read: `<label>/main`, each other runner's reading or why it can't be read, and its own branch's files, each with its tip's commit. The timer's pass fetches, resolves each branch, and reads the files only of a branch whose commit moved. A runner's branch holds only the runner's own files, so `Tip::files("")` reads it in two processes, not seven. A woken pass reads memory alone.

Memory is a true copy here because nothing else moves the cache. A start has nothing in memory, and its first pass is never a woken one, so it fetches.

Not taken: reading the cache with git at each woken pass. It asks the remote for nothing too, but costs 2 processes for each branch at the least, to learn that nothing moved.

### D4. A write compares in memory, and pushes only a change

`write::write` forms the files against the own branch's files in memory and ends there, starting nothing, where they are equal. Otherwise it calls `weir_branch::write`. Its closure takes the files from memory where the tip's commit is the one held, and reads the tip only where weir replays on a moved branch. A landed write's commit and files become the ones held. A failed write leaves held the tip it was last formed on, with its files, so the next woken pull starts no process to read them. Only a landed push or a fetch moves the copy, and the closure reads a tip whose commit is not the one held, so a held branch that is behind the copy is never written over. The timer's next pass reads it again where it moved.

Where the timer's pass can't read the own branch from the copy, the crew keeps the words, and each woken pull holds the branch unread by them and reads nothing. The part says them once, as it says each line that stays true. Its write reads the branch again, since it can form nothing without it.

Not taken: dropping the files at a failed write. Each woken pass would then start `rev-parse`, `ls-tree` and `cat-file` for as long as pushes fail.

With one file changed this is 10 processes: `rev-parse`, `recfix`, `read-tree`, `ls-files`, `hash-object`, `update-index`, `write-tree`, `commit-tree`, `push` and `update-ref`. Each further file changed adds 2.

The answers that `collect` sends between passes go through the same report, so they fetch nothing either.

### D5. A claim is checked by the timer's next pass

A claim is safe when a runner reads the others' branches after its own claim has landed. The timer's next fetch does that, and the code already gives a claim it finds standing and unanswered at a later pull. So the re-reading within the pass goes, with its hook. The part keeps the claims made since its last fetch that succeeded, and gives nothing for them. A fetch that succeeds clears the set before the claims are weighed. After a restart the set is empty and the first pass fetches, so a claim found on the branch is checked by that fetch.

Two runners that claim before either checks each see the other's claim at their next timer's pass. The later claim lands before its own maker's next fetch, so at least one always sees both, and withdraws. If one has withdrawn before the other fetches, the other finds no answer against its claim and gives the launch, and it alone does.

A woken pass claims and withdraws nothing, and `again`, which counts pulls, counts the timer's alone, since only those can claim.

The cost is time: a launch naming no host starts at the pass after its claim, up to 75 seconds later than today, and one that waited for room is claimed up to 75 seconds after room comes back. A launch naming its host is given at the pass that fetches it, as today.

Not taken: one more fetch in a pass that claims. It keeps today's speed, but it is a second fetch within the minute, which the plan's outcome excludes: the part fetches at its pass each minute and at no other time.

### D6. A failed fetch leaves the woken passes unread

A pass of the timer whose fetch, or whose reading of `<label>/main`, fails gives `Unread`, as today. The crew keeps the words, and each woken pass gives them again until a pass of the timer reads. Carrying on from the older copy would have the runner say that its control plane is read again and then, a minute later, that it is not, over and over. It would also try a push at each changed status against a remote that does not answer.

### D7. The counts

- `crates/boomdrive/tests/wakes.rs` is new: the held runner of `tests/held`, on its paused clock, carries crew's own part over the scratch state repository that `boomdrive-crew`'s tests use, as `tests/pass.rs` already borrows it. It hears 100 changes in one minute and counts the passes and the calls. It is a file of its own since `tests/parts.rs` starts no process. `boomdrive:test` runs it, tagged `check-fast`, which every branch's gate requires.
- `crates/boomdrive-crew/tests/calls.rs` is new and holds the proposal's table for `r` of 0, 1 and 2.
- Both count by one helper beside the crate's scratch state: a folder first on `PATH` with a `git` and a `recfix` that append their arguments to a log and then run the real one. It counts what the code under test starts, whichever crate starts it, and changes no code to be counted. nextest runs each test in a process of its own, so the `PATH` is that test's alone.

## Risks / Trade-offs

- [A launch naming no host starts later, D5] → Named in the proposal as a change a person can notice. A request can name its `Host` to be taken at once.
- [`boomdrive run --once` claims a launch naming no host and ends] → The next run finds the claim on the branch and gives it. Nothing is lost.
- [Another runner's answer is read up to 75 seconds late] → Only claims depend on it, and D5 checks each after a fetch. A role's wait on another host's place is read a minute late at most.
- [The branch in memory differs from the state repository's, as where a person moved it] → The leased push is refused, weir fetches and replays, and the closure reads the new tip.
- [A push that lands but whose answer is lost] → The write fails, the files held stay the copy's, and the next write's push is refused and replayed on the landed tip. A report that turned back to the files held is written once the timer's pass has fetched that tip.
- [The fetch's pattern also brings a branch whose name only starts with `<label>/main`] → It lies in the cache and is read for nothing.

## Migration Plan

None. The cache of a partition stands as it is, and its first fetch brings the runner branches under the same names. Going back is the release before: it fetches each branch into the same cache.
