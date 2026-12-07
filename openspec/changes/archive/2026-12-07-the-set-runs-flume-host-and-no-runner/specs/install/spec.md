## ADDED Requirements

### Requirement: The install stops where Nix or another release gives the set

Where flume's file, `~/.config/flume/config.toml`, is a link into `/nix/store`, the install SHALL stop with exit 2, install nothing, and name the attach command without the install. Where the person's Nix profile holds the set's elements of this release, the install SHALL add nothing and run the attach command. Where it holds an element that an install of another release added, the install SHALL stop with exit 2, naming both versions and `install.sh --uninstall`.

#### Scenario: Nix sets up the set

- **WHEN** `~/.config/flume/config.toml` is a link into `/nix/store`, and the install is given an attach command
- **THEN** the install exits 2, names `flume host attach --cloud <cloud> <code>` and says that the code is not spent, and installs nothing

#### Scenario: Another release's set in the profile

- **WHEN** the profile holds `flume` of `github:boomdrivedev/boomdrive/v0.1.0`, and the install is of another version
- **THEN** the install exits 2, names `0.1.0`, its own version and `install.sh --uninstall`, and installs nothing

#### Scenario: This release's set in the profile

- **WHEN** the profile holds the set's elements of the install's own version, and the install is given an attach command
- **THEN** the install runs no `nix profile add` and runs `flume host attach --cloud <cloud> <code>`

### Requirement: The install adds the set at its tag

The install SHALL add `flume`, `sluice`, `herdr` and `herdr-plugins` of `github:boomdrivedev/boomdrive/v<version>`, and `nixpkgs#git` from that flake's inputs, with one `nix profile add` (the-one-install-is-a-script-that-adds-the-set-from-the-flake). It SHALL add no runner and no crew, which a host that runs crew takes from crew's flake (a-host-that-runs-crew-takes-the-boomdrive-crew-flake). Before it asks anything, it SHALL say what it adds.

#### Scenario: The set added

- **WHEN** the install adds the set, on a host whose Nix uses the cache
- **THEN** it runs one `nix profile add --inputs-from github:boomdrivedev/boomdrive/v<version>` of the flake's `flume`, `sluice`, `herdr` and `herdr-plugins` and of `nixpkgs#git`, and no other `nix profile add`

#### Scenario: No runner and no crew

- **WHEN** the install adds the set
- **THEN** its `nix profile add` names neither `boomdrive` nor `crew`, and what it says it adds names neither the runner nor crew

## MODIFIED Requirements

### Requirement: The install attaches the host by the attach command alone

Given `--cloud` and `--code`, the install SHALL run `flume host attach --cloud <address> <code>` with the set's own flume, from the profile it added the set to, as its last command, its exit the attach's. Given neither, it SHALL run no `flume host attach`, and SHALL name `flume host attach` for the cloud and crew's flake for a host that runs crew. No other program that the install runs SHALL have the code in its arguments.

#### Scenario: An attach command

- **WHEN** the install adds the set, given `--cloud https://cloud.example --code <code>`
- **THEN** its last command is `flume host attach --cloud https://cloud.example <code>`, and no program that it ran before has `<code>` in its arguments

#### Scenario: A refused attach

- **WHEN** the install adds the set, given an attach command, and `flume host attach` exits 1
- **THEN** the install exits 1

#### Scenario: No attach command

- **WHEN** the install is given `--yes` alone, on a host whose Nix uses the cache
- **THEN** it adds the set, runs no `flume host attach`, names `flume host attach` and crew's flake, `github:boomdrivedev/crew`, names no `boomdrive setup`, and exits 0

### Requirement: The uninstall takes out only the elements that the install adds

`install.sh --uninstall` SHALL take out of the person's Nix profile, with one `nix profile remove`, each element of `github:boomdrivedev/boomdrive/v<version>` of any release whose attribute is `boomdrive`, `crew`, `flume`, `sluice`, `herdr` or `herdr-plugins`, which this release's install or an earlier one adds, and the element of `nixpkgs#git` whose locked nixpkgs is one such element's flake's. Every other element SHALL stay. Where `nix profile remove` fails, it SHALL exit 1.

#### Scenario: The set beside the person's own packages

- **WHEN** the profile holds the six elements that the install of `v0.1.0` added, the install's git, and the person's own `ripgrep` from nixpkgs, and the uninstall is given `--yes`
- **THEN** it runs one `nix profile remove` of the seven elements alone, and `ripgrep` stays

#### Scenario: This release's set

- **WHEN** the profile holds the four elements that this release's install adds and the install's git, and the uninstall is given `--yes`
- **THEN** it runs one `nix profile remove` of the five elements alone

#### Scenario: A git that the install did not add

- **WHEN** the profile holds the set's elements and a `nixpkgs#git` whose locked nixpkgs is not the one the set's flake locks, and the uninstall is given `--yes`
- **THEN** it takes out the set's elements, keeps git, and says that it keeps git

#### Scenario: A remove that fails

- **WHEN** the uninstall is given `--yes`, and `nix profile remove` exits 1
- **THEN** the uninstall exits 1, naming `nix profile remove`

## REMOVED Requirements

### Requirement: The install stops where Nix or another source gives the runner

**Reason**: The set holds no runner (a-host-has-no-runner), so neither the runner's file nor `boomdrive` on the `PATH` says what gives the set.

**Migration**: The install stops where Nix or another release gives the set: it reads flume's file and the profile's elements.

### Requirement: The install adds the set, crew among it, at its tag

**Reason**: The set carries neither the runner nor crew (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).

**Migration**: The install adds the set at its tag. A host that runs crew takes the runner and crew from crew's flake, `boomdrive-crew`.
