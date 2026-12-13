# Spec Delta

## MODIFIED Requirements

### Requirement: The install attaches the host by the attach command alone

Given `--cloud` and `--code`, the install SHALL run `flume host attach --cloud <address> <code>` with the set's own flume, from the profile it added the set to, as its last command, its exit the attach's. Given neither, it SHALL run no `flume host attach`, and SHALL name `flume host attach` for the cloud and crew's flake at crew's stable for a host that runs crew. No other program that the install runs SHALL have the code in its arguments.

#### Scenario: An attach command

- **WHEN** the install adds the set, given `--cloud https://cloud.example --code <code>`
- **THEN** its last command is `flume host attach --cloud https://cloud.example <code>`, and no program that it ran before has `<code>` in its arguments

#### Scenario: A refused attach

- **WHEN** the install adds the set, given an attach command, and `flume host attach` exits 1
- **THEN** the install exits 1

#### Scenario: No attach command

- **WHEN** the install is given `--yes` alone, on a host whose Nix uses the cache
- **THEN** it adds the set, runs no `flume host attach`, names `flume host attach`, names crew's flake, `github:boomdrivedev/crew`, at crew's stable, the tag of GitHub's latest release of crew, names no `boomdrive setup`, and exits 0
