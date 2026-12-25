# Spec Delta

## ADDED Requirements

### Requirement: Each drive set up names change as its unit kind

Setup SHALL give `crew drive set` `--unit-kind change`, once, for each drive it sets up, at a first setup and at each later one, so the drive's entry in crew's file names the kind crew launches each new unit of the drive as (`crew-launches-each-unit-as-the-kind-its-drive-entry-names`). Setup SHALL take the unit kind from no flag, question or file.

#### Scenario: Each drive names its unit kind

- **WHEN** the drive `home` is set up, then the drive `work`, then `home` again
- **THEN** crew is run three times, and each run's arguments hold `--unit-kind change` once

## MODIFIED Requirements

### Requirement: crew names the drive by its own command

Setup SHALL run `crew drive set <drive> --json` once, with, in this order: `--state`, each `--blueprints`, `--machine <host>`, `--hosts <host> <host> darwin`, `--session <drive>`, `--folder <repository root>`, each `--repos`, `--accounts <role> <account>` and `--runs <role> <how>` for each of the five roles, `--review`, `--unit-kind change`, and `--repositories <repository> <clone's folder> <view>` for each repository. The host SHALL be as `hostname -s` gives it (crew record 0065; core.57).

#### Scenario: crew's flags

- **WHEN** setup runs with the account `own`, the drive `home`, the state repository `example/state` and the repositories `agentplot/flume` and `agentplot/sluice`, on the host `host-a` whose home is `/h`
- **THEN** crew is run once as `crew drive set home --json` with `--state example/state`, `--blueprints agentplot/flume`, `--machine host-a`, `--hosts host-a host-a darwin`, `--session home`, `--folder /h/Code`, both `--repos`, `--accounts <role> own` and `--runs <role> standing` for each role, `--review 5 4`, `--unit-kind change`, and `--repositories agentplot/flume /h/.local/share/boomdrive/repositories/agentplot/flume /h/Code/agentplot/flume` and its like for `agentplot/sluice`
