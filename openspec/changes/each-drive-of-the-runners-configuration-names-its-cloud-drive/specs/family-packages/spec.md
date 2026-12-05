# family-packages

## MODIFIED Requirements

### Requirement: A place the runner launches through the set's Flume is in the store of the drive it names

On a scratch host whose attachment names a drive, a place the runner launches through the set's Flume, naming the drive that the runner gives from its repository's configured drive and the attachments, SHALL be in that drive's store alone. The runner's own readers SHALL read its status back through the set's flume host, naming that drive and the place's id in that store (`a-places-drive-is-the-one-its-launch-names`; `a-launch-goes-to-the-cloud-drive-its-repositorys-drive-names`).

#### Scenario: A place in the attached drive's store

- **WHEN** the scratch host's `acct-1/host.toml` names the drive `drv-a` at a cloud origin where nothing answers, the runner's configured drive of a scratch repository says `cloud_id = "drv-a"`, and the runner launches a place of a kind that does not land in its clone of that repository through the set's Flume
- **THEN** its `flume launch` names `--drive drv-a`, the set's `flume store --json` holds the place in the store `flume_drv-a` and in no other, and the runner's status ask of the set's flume host gives the place with `drive` `drv-a` and the `store_id` that store gives it

#### Scenario: A place in the host's own store

- **WHEN** the scratch host has no attachment, and the runner launches a place there in the same way
- **THEN** its `flume launch` names `--drive local`, the set's `flume store --json` holds the place in the store `flume_local` alone, and the runner's status ask gives the place with `drive` `local`
