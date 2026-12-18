# Spec Delta

## MODIFIED Requirements

### Requirement: No launch is made with a Flume older than the least

The least Flume the runner runs with SHALL be `0.46.0`, whose status numbers each end in the host's feed. Where flume host's answer to the runner's hello names an older version, or none, the runner SHALL launch no offer, leaving each unanswered, or held where it was held, while acts and statuses go on. Where no flume host answers, a launch SHALL be tried as before (core.38; record 0030 as amended on 2026-11-09).

#### Scenario: A Flume older than the least

- **WHEN** an offer `a` is pulled with room for it, and flume host answers the runner's hello naming the version `0.38.3`
- **THEN** no `flume launch` is run, and `a` has no answer in the report

#### Scenario: A Flume at the least

- **WHEN** the same offer is pulled again, and flume host now names `0.46.0`
- **THEN** `a` is launched

#### Scenario: A Flume whose --version names no version

- **WHEN** an offer `a` is pulled with room for it, the program the runner runs as `flume` prints `flume revision 1a2b3c4, built by rustc 1.92.0` for `--version`, and flume host names `0.57.1`
- **THEN** `a` is launched

#### Scenario: A flume host that names no version

- **WHEN** an offer `a` is pulled with room for it, and flume host answers the runner's hello with an empty `version`, as a flume host whose package wrote no `flume.version` does
- **THEN** no `flume launch` is run, and `a` has no answer in the report (`a-tool-reads-its-version-from-the-package-that-installed-it@d44b4debc5ef`)

#### Scenario: No flume host

- **WHEN** an offer `a` is pulled with room for it, and no flume host answers on its socket
- **THEN** a launch of `a` is tried, as for a missing Flume

### Requirement: A Flume older than the least is said once

The runner SHALL say one line naming the version flume host named, or that it named none, and the least it runs with, at the first pass that reads it so, and nothing more of it until what flume host names changes.

#### Scenario: Said once while it lasts

- **WHEN** two passes in turn read flume host naming `0.38.3`, with an offer pulled at each
- **THEN** the first says one line naming `0.38.3` and `0.46.0`, and the second says nothing of it

#### Scenario: A flume host that names none, said once

- **WHEN** two passes in turn read flume host naming no version, with an offer pulled at each
- **THEN** the first says one line saying flume host names no version and naming `0.46.0`, and the second says nothing of it
