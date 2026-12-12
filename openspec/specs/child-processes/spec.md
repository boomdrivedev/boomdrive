# child-processes Specification

## Purpose
How the runner starts each process that it starts, git among them: in a process group of its own with its record, under the runner's bound, to its limit where it calls a remote, and ended with its owner, so that no process of the runner's outlives it.

## Requirements

### Requirement: Each process the runner starts runs in a group of its own with its record

Each process that boomdrive starts SHALL go through weir-resident's child call. It SHALL run as the leader of a process group of its own. Its record SHALL be written in `children/` of the runner's data directory before its program runs, naming its owner and the word for the program, and SHALL be removed once its group has ended. A process whose record cannot be written SHALL not run its program, and its call SHALL fail with words that name the folder.

#### Scenario: A git call runs in a group of its own with its record

- **WHEN** the runner's git runs a call through the runner's children, and the call's program holds until the test lets it go
- **THEN** the program's process group is its own and not the runner's, `children/<pid>` of the data directory names the runner's pid and the word `git`, and once the call has ended the record is gone

#### Scenario: A child whose record cannot be written

- **WHEN** `children/` of the data directory cannot be written, and the runner's git runs a call
- **THEN** git does not run, and the call fails with words that name `children/` of the data directory

### Requirement: The runner ends the groups an earlier runner left when it starts

`boomdrive run` SHALL own its children on its data directory once it holds the data directory's lock. Before its first child, it SHALL end each process group that a record names, where the record's runner has ended and the group's leader still runs as recorded, and remove that record. It SHALL remove each other record of a runner that has ended, and SHALL send no signal to any other process.

#### Scenario: A group left by a runner that was killed

- **WHEN** a runner is killed by `SIGKILL` while a child that it started still runs, and a runner then starts on the same data directory
- **THEN** that child's group is ended before the new runner starts its first child, and its record is gone

#### Scenario: A record whose pid another process now has

- **WHEN** `children/` holds a record of a runner that has ended, and the pid it names is a process that started long after the record was written
- **THEN** the runner sends that process no signal, and removes the record

#### Scenario: A second runner on the same data directory

- **WHEN** a runner holds the data directory, one of its children runs, and another runner starts on the same data directory
- **THEN** the second runner is refused, and the first runner's child runs on with its record

### Requirement: The runner runs at most 64 children at one time

`boomdrive run` SHALL run at most 64 children at one time. A call past the bound SHALL wait until a child has ended. A call that still waits when the runner stops SHALL start no process, and SHALL fail with words that say the runner stops.

#### Scenario: The runner's bound

- **WHEN** `boomdrive run` owns its children
- **THEN** their bound is 64

#### Scenario: A call past the bound waits for a place

- **WHEN** the runner's children are owned with a bound of 2 that a test gives, two children hold, and a third call is made
- **THEN** the third call starts its process only once one of the two has ended

#### Scenario: A call that waits for a place when the runner stops

- **WHEN** the runner's children are owned with a bound of 1 that a test gives, one child holds, a second call waits, and the runner stops
- **THEN** the second call starts no process and fails with words that say the runner stops

### Requirement: A call to a remote ends with its whole group at its limit

Each git call of the runner's to a remote, a clone's fetch and crew's listing of the runner branches, SHALL take weir-bounded's limit, 30 seconds, as its child call's limit. At the limit, its whole group SHALL be sent `SIGTERM`, given 2 seconds, then sent `SIGKILL`, and the call SHALL fail with weir-bounded's words for a call stopped at its limit. A git call that reaches no remote SHALL take no limit.

#### Scenario: What a call to a remote starts ends with it

- **WHEN** a call to a remote, run through the runner's children under a limit of 300 ms that a test gives, starts a process that starts another, and neither ever ends
- **THEN** at the limit both processes are ended, the call fails with the limit's words, and its record is gone

#### Scenario: The limit is thirty seconds

- **WHEN** the runner's git makes a call to a remote
- **THEN** its child call's limit is 30 seconds and its grace 2 seconds, and a call that reaches no remote has no limit

### Requirement: The runner's halt ends each call to a remote in flight

At the runner's halt, which its stop sets, each git call to a remote and each run of crew's command that is in flight SHALL be ended as at its limit, its whole group given its grace, and SHALL fail with weir-bounded's words for a halted call. A call begun once the halt is set SHALL start no process and write no record. Every other child SHALL run to its end.

#### Scenario: A fetch in flight at the halt

- **WHEN** a fetch whose remote never answers runs through the runner's children under a limit of 60 seconds, and the runner's halt is set 200 ms in
- **THEN** the fetch fails within five seconds with the halted call's words, its limit not reached, its group ended and its record gone

#### Scenario: A fetch begun after the halt

- **WHEN** a fetch begins with the runner's halt already set
- **THEN** it fails with the halted call's words alone, no git runs, and no record is written

#### Scenario: A launch in flight at the stop runs to its end

- **WHEN** `boomdrive run` is sent `SIGTERM` while a `flume launch` that it started holds for one second
- **THEN** the launch is sent no signal and runs to its end, and the runner exits after it

### Requirement: No child of the runner outlives it

When `boomdrive run` or `boomdrive run --once` ends, it SHALL end each of its children that still runs, its whole group given its grace, and SHALL wait for each before it exits. Once it has exited, `children/` of its data directory SHALL hold no record of it.

#### Scenario: run --once leaves no child and no record

- **WHEN** `boomdrive run --once` keeps a repository and carries a part, then exits
- **THEN** no process that it started still runs, and `children/` of its data directory holds no record of it

### Requirement: A command with no runtime starts its processes through the child call

`boomdrive setup`, `boomdrive enroll` and `boomdrive forge-token` SHALL start each process through weir-resident's child call for a process with no runtime, on the runner's data directory, which they SHALL make where it does not stand. Each process SHALL run in a process group of its own with its record, removed once its group has ended.

#### Scenario: Enroll keeps the key through the child call

- **WHEN** `boomdrive enroll home` keeps the partition's key through a stand-in of the host's credential store, on a host with no data directory
- **THEN** the data directory and its `children/` are made, the stand-in ran as the leader of a process group of its own, and `children/` holds no record once enroll has exited

### Requirement: A preview's ask runs in a group of its own and is interrupted at the patience

sluice's ask of a preview SHALL run through the runner's children, in a process group of its own, its output and its errors written to files that the runner reads once its group has ended. At the runner's patience the runner SHALL send `SIGINT` to the ask's leader alone, and await its end. Once the leader has ended, what is left of its group SHALL be ended.

#### Scenario: An ask held past the patience

- **WHEN** sluice's ask of a preview, a stand-in that starts a process of its own and holds, is awaited under a patience of 300 ms that a test gives
- **THEN** at the patience only the stand-in is sent `SIGINT`, and once it exits the process it started is ended and the ask's record is gone

### Requirement: A terminal's relay runs in a group of its own

Flume's relay of each open terminal SHALL run through the runner's children, in a process group of its own with its record, its input, its output and its errors piped to the runner. Closing the terminal SHALL close the relay's input and await its end. Once the relay's leader has ended, what is left of its group SHALL be ended.

#### Scenario: A terminal that closes ends its relay's group

- **WHEN** a terminal is open on a launch, its stand-in relay has started a process of its own, and the terminal is closed
- **THEN** the relay's input is closed, the relay ends, the process it started is ended, and the relay's record is gone
