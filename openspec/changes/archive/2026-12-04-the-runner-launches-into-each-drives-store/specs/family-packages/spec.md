## ADDED Requirements

### Requirement: The set's Flume runs in a flume home of the tests' own

Each runner's test that asks the set's Flume SHALL run it in a flume home of its own on the scratch host, its state, configuration and socket folders in the test's scratch folder, under a `flume host` of the set's that the test starts and ends. No such test SHALL reach the host's own flume host or flume's folders of the host.

#### Scenario: A flume host of the test's own

- **WHEN** a runner's test asks the set's Flume for its status, a launch, a confirm or a relay
- **THEN** the set's flume host that the test started answers on a socket in the test's scratch folder, and no process of it outlives the test

### Requirement: A place the runner launches through the set's Flume is in the store of the drive it names

On a scratch host whose attachment names a drive, a place the runner launches through the set's Flume, naming the drive its reader of the attachments gives, SHALL be in that drive's store alone. The runner's own readers SHALL read its status back through the set's flume host, naming that drive and the place's id in that store (`a-places-drive-is-the-one-its-launch-names`).

#### Scenario: A place in the attached drive's store

- **WHEN** the scratch host's `acct-1/host.toml` names the drive `drv-a` at a cloud origin where nothing answers, and the runner launches a place of a kind that does not land in its clone of a scratch repository through the set's Flume
- **THEN** its `flume launch` names `--drive drv-a`, the set's `flume store --json` holds the place in the store `flume_drv-a` and in no other, and the runner's status ask of the set's flume host gives the place with `drive` `drv-a` and the `store_id` that store gives it

#### Scenario: A place in the host's own store

- **WHEN** the scratch host has no attachment, and the runner launches a place there in the same way
- **THEN** its `flume launch` names `--drive local`, the set's `flume store --json` holds the place in the store `flume_local` alone, and the runner's status ask gives the place with `drive` `local`

### Requirement: The runner's link to the set's flume host holds

The runner's status ask and its subscription SHALL each take the set's flume host's answer to their hello, and read its document as Flume's status, naming the folder of the runner's clone.

#### Scenario: A status ask and a subscription of the set's flume host

- **WHEN** the runner asks the set's flume host for its status once, and subscribes, each naming the folder of its clone of a scratch repository
- **THEN** each takes the hello's answer, and each reads a document whose `repositories` names that folder

## MODIFIED Requirements

### Requirement: The runner's tests pass with the set's own tools

The runner's tests SHALL run the set's own Flume and sluice, the flake's packages of its lock, given to the runner's tests by their paths. Those tests SHALL check each program's version against its tag, and read the answers a scratch host gives with the runner's own readers. No test of the set SHALL run a Flume or a sluice found on the host's `PATH`.

#### Scenario: Each tool's version

- **WHEN** the runner's tests run
- **THEN** the set's Flume says `flume <Flume's tag without the v>` and its sluice says `sluice <sluice's tag without the v>`

#### Scenario: Flume's status of a scratch host

- **WHEN** the set's Flume is asked `--json status` on a scratch host that holds no place
- **THEN** the runner reads the answer as Flume's status, with no place and the host part as Flume printed it

#### Scenario: The set's Flume takes the runner as a recipient

- **WHEN** the set's Flume, on a scratch host under its own flume host, is asked `--json launch` with `--drive local --recipient scratch/planner --recipient boomdrive` in a folder that holds no repository, and `--json confirm --recipient=boomdrive -- <a key no end is under>`, each as the runner asks it
- **THEN** each exits 1 with Flume's refusal, which the runner reads as Flume's reason, and neither is a usage error; and the set's Flume is no older than the least the runner names

#### Scenario: A submission sluice has no record of

- **WHEN** the set's sluice is asked, in a scratch repository, for the entry of a submission it has no record of
- **THEN** the runner reads its answer as a missing entry

#### Scenario: Not the host's tools

- **WHEN** the runner's tests of the set run in a shell whose `PATH` holds another `flume` and `sluice`
- **THEN** they run the set's, by their paths
