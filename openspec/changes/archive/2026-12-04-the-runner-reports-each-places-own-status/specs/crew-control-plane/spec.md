# Spec Delta

## MODIFIED Requirements

### Requirement: The runner's branch holds crew's three files in crew's formats

crew's implementation SHALL write `runner.rec`, one `Runner` with `Host`, `Version` and `Since`, the first write's time, kept after. It SHALL write `answers.rec`, one `Answer` per request the report answers or a claim stands for. It SHALL write `places.rec`, one `Place` per launched request, then one `Run` per role, by `Address`, each `Status` the place's own status as the report carries it. Each file SHALL open with crew's own descriptor, byte for byte as crew's `runner.py` holds it.

#### Scenario: The first report

- **WHEN** the runner first reports for `home` on host `host-a`
- **THEN** the state repository gains `home/runner/host-a`, holding `runner.rec` with `Host: host-a`, the runner's version and the time, and `home/main`'s tip is unchanged

#### Scenario: A place's status as Flume gave it

- **WHEN** the report carries a place's own status, `{"status":{"places":…}}` holding a fixture's `status.places` as Flume printed it
- **THEN** `places.rec`'s `Status` for its request is that text, byte for byte, with no host part, and crew's descriptors open each file byte for byte
