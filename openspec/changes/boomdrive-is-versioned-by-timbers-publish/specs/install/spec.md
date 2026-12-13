# Spec Delta

## ADDED Requirements

### Requirement: The install finds the tag that it adds

Given `--version <tag>`, the install SHALL add the set at that tag and ask nothing of GitHub for it. Otherwise it SHALL ask GitHub for the release it marks latest, `https://github.com/boomdrivedev/boomdrive/releases/latest`, once, and add the set at the tag GitHub names. Where the ask fails or names no release tag, it SHALL exit 1, naming that address and `--version`, and install nothing. The uninstall SHALL ask nothing.

#### Scenario: The latest release

- **WHEN** the install runs with no `--version`, on a host whose Nix uses the cache, and GitHub names `v0.56.0` as its latest release
- **THEN** it asks GitHub once, adds the set at `v0.56.0`, and says `v0.56.0` where it says what it adds

#### Scenario: A version given

- **WHEN** the install runs with `--version v0.55.12`, on a host whose Nix uses the cache
- **THEN** it asks GitHub nothing, and adds the set at `v0.55.12`

#### Scenario: GitHub does not answer

- **WHEN** the install runs with no `--version`, and its ask of GitHub fails
- **THEN** it exits 1, names `https://github.com/boomdrivedev/boomdrive/releases/latest` and `--version`, and installs nothing

#### Scenario: The uninstall asks nothing

- **WHEN** `install.sh --uninstall --yes` runs
- **THEN** it asks GitHub nothing

## MODIFIED Requirements

### Requirement: GitHub serves the install with each release

`install.sh` SHALL be attached to each GitHub release of Boomdrive, so GitHub serves it at `https://github.com/boomdrivedev/boomdrive/releases/latest/download/install.sh` and at `releases/download/v<version>/install.sh`. It SHALL name no version of its own, since timber packs it with none in its bytes. It SHALL run as the argument of `sh -c`, so its standard input stays the person's terminal, on which it asks (the-one-install-is-a-script-that-adds-the-set-from-the-flake).

#### Scenario: The command the page copies

- **WHEN** a person runs `sh -c "$(curl -fsSL <address>)" install --yes --cloud <cloud> --code <code>`
- **THEN** the install adds the set at the tag of the release GitHub marks latest and runs `flume host attach --cloud <cloud> <code>`

#### Scenario: No version of its own

- **WHEN** `install.sh` is read
- **THEN** it has no line `version=`, and names no release of the set but by the tag it finds

### Requirement: The install takes its own flags and the attach command's

The install SHALL take `--yes`, `--uninstall`, `--version <tag>`, and `--cloud <address>` and `--code <code>`, the attach command's flags, which it SHALL take together or not at all. A flag that is none of these, a flag with no value, a flag given twice, one of `--cloud` and `--code` alone, a `--version` that is no tag `v<major>.<minor>.<patch>`, and `--uninstall` with any of `--cloud`, `--code` or `--version` SHALL each be a usage error, exit 2, before the install runs anything.

#### Scenario: A flag that is not the install's

- **WHEN** the install is given `--control-plane https://plane.example`
- **THEN** it exits 2 and runs nothing

#### Scenario: Part of the attach command

- **WHEN** the install is given `--cloud https://cloud.example` alone
- **THEN** it exits 2, names `--code`, and runs nothing

#### Scenario: The uninstall with an attach command

- **WHEN** the install is given `--uninstall --cloud https://cloud.example --code <code>`
- **THEN** it exits 2, names `--uninstall` and the attach command, and runs nothing

#### Scenario: A version that is no tag

- **WHEN** the install is given `--version 0.56.0`
- **THEN** it exits 2, names `--version` and `0.56.0`, and runs nothing

#### Scenario: The uninstall with a version

- **WHEN** the install is given `--uninstall --version v0.56.0`
- **THEN** it exits 2, names `--uninstall` and `--version`, and runs nothing

### Requirement: The install stops where Nix or another release gives the set

Where flume's file, `~/.config/flume/config.toml`, is a link into `/nix/store`, the install SHALL stop with exit 2, install nothing, and name the attach command without the install. Where the person's Nix profile holds the set's elements of the tag that the install adds, the install SHALL add nothing and run the attach command. Where it holds an element that an install of another release added, the install SHALL stop with exit 2, naming both versions and `install.sh --uninstall`.

#### Scenario: Nix sets up the set

- **WHEN** `~/.config/flume/config.toml` is a link into `/nix/store`, and the install is given an attach command
- **THEN** the install exits 2, names `flume host attach --cloud <cloud> <code>` and says that the code is not spent, and installs nothing

#### Scenario: Another release's set in the profile

- **WHEN** the profile holds `flume` of `github:boomdrivedev/boomdrive/v0.1.0`, and the install adds another tag
- **THEN** the install exits 2, names `0.1.0`, the version of the tag it adds and `install.sh --uninstall`, and installs nothing

#### Scenario: This release's set in the profile

- **WHEN** the profile holds the set's elements of the tag that the install adds, and the install is given an attach command
- **THEN** the install runs no `nix profile add` and runs `flume host attach --cloud <cloud> <code>`

### Requirement: The install adds the set at its tag

The install SHALL add `flume`, `sluice`, `herdr` and `herdr-plugins` of `github:boomdrivedev/boomdrive/<tag>`, the tag that it found, and `nixpkgs#git` from that flake's inputs, with one `nix profile add` (the-one-install-is-a-script-that-adds-the-set-from-the-flake). It SHALL add no runner and no crew, which a host that runs crew takes from crew's flake (a-host-that-runs-crew-takes-the-boomdrive-crew-flake). Before it asks anything, it SHALL say what it adds.

#### Scenario: The set added

- **WHEN** the install adds the set at `v0.56.0`, on a host whose Nix uses the cache
- **THEN** it runs one `nix profile add --inputs-from github:boomdrivedev/boomdrive/v0.56.0` of the flake's `flume`, `sluice`, `herdr` and `herdr-plugins` and of `nixpkgs#git`, and no other `nix profile add`

#### Scenario: No runner and no crew

- **WHEN** the install adds the set
- **THEN** its `nix profile add` names neither `boomdrive` nor `crew`, and what it says it adds names neither the runner nor crew
