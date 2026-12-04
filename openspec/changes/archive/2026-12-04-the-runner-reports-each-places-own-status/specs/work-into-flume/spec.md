# Spec Delta

## MODIFIED Requirements

### Requirement: Flume's status of each place is carried as Flume gave it

For each launch with a place whose repository's clone stands, whether the configuration names the repository or the runner drains it, the runner SHALL carry the place's own status, on one line, under the launch's lease number: `{"status":{"places":<places>}}`, `<places>` the `status.places` of `flume --json status --repository <container> <place>`'s answer as Flume printed it. It SHALL ask again, and move its time, only when its entry in the listing differs, as JSON, from the one carried.

#### Scenario: The status byte for byte

- **WHEN** a launched place's entry in the listing changes, and the stub `flume` prints a fixture for `status --json <place>`
- **THEN** the carried status is `{"status":{"places":`, the fixture's `status.places` byte for byte, and `}}`, on one line, with no host part, and its time is the pass's

#### Scenario: Only the host changed

- **WHEN** a pass's listing differs from the last only in its host part
- **THEN** no `flume status <place>` is run, and the report is unchanged
