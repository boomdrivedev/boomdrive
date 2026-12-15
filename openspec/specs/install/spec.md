# install Specification

## Purpose
Boomdrive's install is the script that each release attaches. On a Mac, it adds the set at the release's tag to a person's Nix profile. At the person's asking, it installs Nix and sets Nix to use the family's cache. Then it runs the enroll command in its flags, with the token on its standard input. Record 0012 as amended on 2026-11-27, core.31, core.37 and core.47 govern it.

## Requirements

### Requirement: GitHub serves the install with each release

`install.sh` SHALL be attached to each GitHub release of Boomdrive, so GitHub serves it at `https://github.com/boomdrivedev/boomdrive/releases/latest/download/install.sh` and at `releases/download/v<version>/install.sh`. It SHALL name no version of its own, since timber packs it with none in its bytes. It SHALL run as the argument of `sh -c`, so its standard input stays the person's terminal, on which it asks (the-one-install-is-a-script-that-adds-the-set-from-the-flake).

#### Scenario: The command the page copies

- **WHEN** a person runs `sh -c "$(curl -fsSL <address>)" install --yes --cloud <cloud> --code <code>`
- **THEN** the install adds the set at the tag of the release GitHub marks latest and runs `flume host attach --cloud <cloud> <code>`

#### Scenario: No version of its own

- **WHEN** `install.sh` is read
- **THEN** it has no line `version=`, and names no release of the set but by the tag it finds

### Requirement: The install runs on macOS on Apple silicon

The install SHALL go on only on macOS on Apple silicon, with `--uninstall` or without. On Linux it SHALL stop with exit 2, naming `services.boomdrive`. On an Intel Mac or another system it SHALL stop with exit 2. It SHALL install nothing and take out nothing where it stops. Each stop SHALL say that the code is not spent, where the install was given an attach command.

#### Scenario: Linux

- **WHEN** the install runs on Linux, with an attach command
- **THEN** it exits 2, names `services.boomdrive` and says that the code is not spent, and installs nothing

#### Scenario: The uninstall on Linux

- **WHEN** `install.sh --uninstall --yes` runs on Linux
- **THEN** it exits 2, names `services.boomdrive`, and runs no `nix` and no `launchctl`

#### Scenario: A Mac that is not Apple silicon

- **WHEN** the install runs on macOS on `x86_64`
- **THEN** it exits 2, names Apple silicon, and installs nothing

### Requirement: The install asks before it installs Nix

Where the host has no `nix`, the install SHALL say that it will install Nix at the pinned release. It SHALL say that it will set Nix to use the family's cache, and name the cache's URL and key. It SHALL go on only with `--yes`, or a yes on the terminal that is its standard input. Otherwise it SHALL stop with exit 2, name `--yes`, and download nothing.

#### Scenario: No Nix, and no answer

- **WHEN** the host has no `nix`, the install is not given `--yes`, and its standard input is no terminal
- **THEN** it names Nix's release, the cache and `--yes`, exits 2, and fetches nothing

### Requirement: The install runs Nix's installer at the pinned digest alone

The install SHALL run Nix's installer only where its SHA-256 is the digest that the install pins. The installer's flags SHALL be `--daemon --yes --nix-extra-conf-file`, and the file SHALL turn on flakes and name the cache and its key.

#### Scenario: An installer whose digest is not the pinned one

- **WHEN** the host has no `nix`, the install is given `--yes`, and the installer it fetches gives another digest
- **THEN** it exits 1, names that digest, and does not run the installer

#### Scenario: No Nix, and yes

- **WHEN** the host has no `nix`, the install is given `--yes` and an attach command, and the installer gives the pinned digest
- **THEN** it runs the installer with a configuration that turns on flakes and names the cache and its key. Then it adds the set and runs the attach command

### Requirement: The install asks before Nix uses the cache

Where `nix config show` does not name the cache and its key, the install SHALL show the two lines that name them. It SHALL name the file that it adds them to, and the restart of Nix's daemon. It SHALL go on only with `--yes`, or a yes on the terminal that is its standard input. On yes, it SHALL add the lines with `sudo tee -a` and restart Nix's daemon. Where it cannot write the file, it SHALL stop with exit 2 and add nothing to the profile.

#### Scenario: Nix that uses the cache

- **WHEN** `nix config show` names the cache and its key, and the install is given an attach command
- **THEN** the install runs no `sudo`, adds the set and runs the attach command

#### Scenario: Nix that does not use the cache, and no answer

- **WHEN** `nix config show` does not name the cache, and the install is not given `--yes`
- **THEN** it names `/etc/nix/nix.conf` and the two lines, exits 2, and changes nothing

#### Scenario: Nix that does not use the cache, and yes

- **WHEN** `nix config show` does not name the cache, and the install is given `--yes` and an attach command
- **THEN** it adds the two lines to `/etc/nix/nix.conf`, restarts `system/org.nixos.nix-daemon`, adds the set and runs the attach command

#### Scenario: A Nix configuration the install cannot write

- **WHEN** the install is given `--yes`, and `sudo tee -a` fails
- **THEN** it exits 2, restarts no daemon, and adds nothing to the profile

### Requirement: The install writes the lines where the host's Nix reads them

The install SHALL add the cache's lines to `/etc/nix/nix.custom.conf` and restart `system/systems.determinate.nix-daemon` where `determinate-nixd` is on the `PATH`, and to `/etc/nix/nix.conf` and restart `system/org.nixos.nix-daemon` otherwise.

#### Scenario: Determinate's Nix

- **WHEN** `determinate-nixd` is on the `PATH`, `nix config show` does not name the cache, and the install is given `--yes`
- **THEN** it adds the lines to `/etc/nix/nix.custom.conf` and restarts `system/systems.determinate.nix-daemon`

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

### Requirement: The uninstall takes out only the elements that the install adds

`install.sh --uninstall` SHALL take out of the person's Nix profile, with one `nix profile remove`, each element of `github:boomdrivedev/boomdrive/v<version>` of any release whose attribute is `boomdrive`, `crew`, `flume`, `sluice`, `herdr`, `herdr-plugins` or `rollway`, which this release's install or an earlier one adds, and the element of `nixpkgs#git` whose locked nixpkgs is one such element's flake's. Every other element SHALL stay. Where `nix profile remove` fails, it SHALL exit 1.

#### Scenario: The set beside the person's own packages

- **WHEN** the profile holds the six elements that the install of `v0.1.0` added, the install's git, and the person's own `ripgrep` from nixpkgs, and the uninstall is given `--yes`
- **THEN** it runs one `nix profile remove` of the seven elements alone, and `ripgrep` stays

#### Scenario: This release's set

- **WHEN** the profile holds the five elements that this release's install adds, `rollway` among them, and the install's git, and the uninstall is given `--yes`
- **THEN** it runs one `nix profile remove` of the six elements alone

#### Scenario: A git that the install did not add

- **WHEN** the profile holds the set's elements and a `nixpkgs#git` whose locked nixpkgs is not the one the set's flake locks, and the uninstall is given `--yes`
- **THEN** it takes out the set's elements, keeps git, and says that it keeps git

#### Scenario: A remove that fails

- **WHEN** the uninstall is given `--yes`, and `nix profile remove` exits 1
- **THEN** the uninstall exits 1, naming `nix profile remove`

### Requirement: The uninstall boots out the launch agents that setup loaded

For each label of `boomdrive setup`'s, `io.github.agentplot.boomdrive` and `io.github.agentplot.sluice`, whose plist in `~/Library/LaunchAgents` is a file and no link, the uninstall SHALL boot the agent out of the login's domain where it is loaded, then remove the plist, before it removes any element. Every other agent and plist SHALL stay. Where a boot-out fails, it SHALL exit 1 and remove nothing more.

#### Scenario: Setup's agents loaded

- **WHEN** both of setup's plists are in `~/Library/LaunchAgents`, both agents are loaded, and the uninstall is given `--yes`
- **THEN** it runs `launchctl bootout gui/<uid>/io.github.agentplot.boomdrive` and `launchctl bootout gui/<uid>/io.github.agentplot.sluice`, removes both plists, then runs `nix profile remove`

#### Scenario: An agent that setup did not load

- **WHEN** `~/Library/LaunchAgents` holds a plist of another label, and setup's runner plist as a link into `/nix/store`, and the uninstall is given `--yes`
- **THEN** it boots out neither agent, and both files stay

#### Scenario: A boot-out that fails

- **WHEN** setup's runner agent is loaded, the uninstall is given `--yes`, and its `launchctl bootout` exits 1
- **THEN** the uninstall exits 1, the plist stays, and it runs no `nix profile remove`

### Requirement: The uninstall asks before it takes anything out

The uninstall SHALL name each element and each agent that it would take out. It SHALL go on only with `--yes`, or a yes on the terminal that is its standard input. Otherwise it SHALL stop with exit 2, name `--yes`, and change nothing. Where it finds nothing to take out, it SHALL say so, ask nothing, and exit 0.

#### Scenario: No answer

- **WHEN** the profile holds the set, the uninstall is not given `--yes`, and its standard input is no terminal
- **THEN** it names each of the set's elements and `--yes`, exits 2, and runs no `nix profile remove` and no `launchctl bootout`

#### Scenario: Nothing to take out

- **WHEN** the profile holds no element of the set, and `~/Library/LaunchAgents` holds no plist of setup's
- **THEN** the uninstall says that nothing is to take out, exits 0, and runs no `nix profile remove`

### Requirement: The uninstall keeps what is the person's

The uninstall SHALL keep Nix, the cache's lines in Nix's configuration, each tool's data and settings, and the person's repositories, and SHALL say so once it is done. It SHALL run no `sudo`, fetch nothing, and remove no file but setup's plists.

#### Scenario: Taken out

- **WHEN** the uninstall takes out the set and setup's agents, given `--yes`
- **THEN** it runs no `sudo` and no `curl`, every file of the home but setup's two plists stays, and it says that it kept Nix, the cache's lines, each tool's data and settings, and the repositories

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

The install SHALL add `flume`, `sluice`, `herdr`, `herdr-plugins` and `rollway` of `github:boomdrivedev/boomdrive/<tag>`, the tag that it found, and `nixpkgs#git` from that flake's inputs, with one `nix profile add` (the-one-install-is-a-script-that-adds-the-set-from-the-flake). It SHALL add no runner and no crew, which a host that runs crew takes from crew's flake (a-host-that-runs-crew-takes-the-boomdrive-crew-flake). Before it asks anything, it SHALL say what it adds.

#### Scenario: The set added

- **WHEN** the install adds the set at `v0.56.0`, on a host whose Nix uses the cache
- **THEN** it runs one `nix profile add --inputs-from github:boomdrivedev/boomdrive/v0.56.0` of the flake's `flume`, `sluice`, `herdr`, `herdr-plugins` and `rollway` and of `nixpkgs#git`, and no other `nix profile add`

#### Scenario: No runner and no crew

- **WHEN** the install adds the set
- **THEN** its `nix profile add` names neither `boomdrive` nor `crew`, and what it says it adds names neither the runner nor crew

#### Scenario: Rollway named in what it adds

- **WHEN** the install adds the set
- **THEN** what it says it adds, before it asks anything, names Rollway beside flume, sluice, herdr with its plugins, and git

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
