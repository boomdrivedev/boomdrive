## MODIFIED Requirements

### Requirement: The flake gives the family's host tools as packages

The flake SHALL give, for each of its three systems, the twenty-two packages that the scenario *Every system's packages* names, and `default`, Flume's. `boomdrive` SHALL be the runner, built from this tree for crew's flake, which no module of the set installs (a-host-has-no-runner). The flake SHALL give no git, the host's own, no tool a repository pins, and nothing of crew's, crew's companions' or portless's (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

#### Scenario: Every system's packages

- **WHEN** the flake's outputs are evaluated for each of the three systems
- **THEN** each gives `boom`, `boom-claude-plugin`, `boomdrive`, `boomdrive-claude-plugins`, `boomdrive-launcher`, `flume`, `flume-herdr-plugin`, `ghostty`, `headwater`, `headwater-boomdrive-plugin`, `herdr`, `herdr-plugins`, `millpond`, `rex`, `rollway`, `rollway-boomdrive-plugin`, `secretspec`, `sluice`, `sluice-herdr-plugin`, `timber`, `timber-herdr-plugin`, `worktrunk` and `default`, and no other package, each a derivation, and `default` is `flume`, and the flake gives no other system

#### Scenario: No tool of the host's own

- **WHEN** the flake's packages are listed for any system
- **THEN** none is git

#### Scenario: Nothing of crew's

- **WHEN** the flake's packages are listed for any system
- **THEN** none is `crew`, `pendingyou`, `pendingyou-herdr-plugin`, `plannotator`, `plannotator-herdr-plugin`, `plannotator-tui` or `portless`

## ADDED Requirements

### Requirement: Rollway's Boomdrive plugin is Rollway's, at Rollway's tag

The set's `rollway-boomdrive-plugin` SHALL be `plugins/boomdrive` of Rollway's tree at the tag `flake.nix` names, copied whole, nothing in it rewritten. Its version SHALL be the set's Rollway's, that tag without its `v`, since Rollway's flake gives no package of the plugin at that tag (plugins-come-from-the-tools-flake; a-boomdrive-plugin-is-one-flake-across-the-tools).

#### Scenario: The plugin at Rollway's tag

- **WHEN** the flake's packages are evaluated for each system
- **THEN** `rollway-boomdrive-plugin` holds the kind `plan` in its kinds folder, `kinds/plan@<version>/kind.toml`, as Rollway's tree holds it at the tag, and its version is the one `lib.versions.<system>` gives `rollway`

#### Scenario: A plugin other than its Rollway

- **WHEN** the check runs on a plugin at `0.2.1` and a Rollway at `0.2.2`
- **THEN** it fails, naming `rollway-boomdrive-plugin`, `0.2.1` and `0.2.2`
