## MODIFIED Requirements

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
