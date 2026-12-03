# Spec Delta

## MODIFIED Requirements

### Requirement: The flake gives a shell that starts herdr

The flake SHALL give `devShells.<system>.default` for each of its three systems. Its `PATH` SHALL hold the set's runner, Flume, sluice, crew, timber, boom, herdr, Rex, portless, worktrunk and crew's companions. Entering it interactively SHALL start herdr once, herdr's own start with no argument, and leave the person in the shell when herdr ends. A command run through the shell, or a shell entered from inside herdr, SHALL start no herdr. The shell SHALL link no plugin and write no file.

#### Scenario: Every system's shell

- **WHEN** the flake's `devShells` are evaluated for each of the three systems
- **THEN** each gives `default`, a derivation whose packages are the set's `boomdrive`, `flume`, `sluice`, `crew`, `timber`, `boom`, `herdr`, `rex`, `portless`, `worktrunk`, `pendingyou`, `plannotator` and `plannotator-tui`

#### Scenario: Entering the shell

- **WHEN** the shell's hook runs in an interactive shell, outside herdr
- **THEN** herdr is run once, with no argument, and the shell goes on once herdr exits

#### Scenario: A command through the shell

- **WHEN** the shell's hook runs in a shell that is not interactive, as `nix develop --command` runs one
- **THEN** no herdr is run

#### Scenario: Inside herdr already

- **WHEN** the shell's hook runs in an interactive shell whose `HERDR_ENV` is `1`
- **THEN** no herdr is run
