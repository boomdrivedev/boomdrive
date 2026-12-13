## MODIFIED Requirements

### Requirement: The flake's GitHub release follows the flake's stable

The flake's policy SHALL declare the installation `github` of the component `flake`. It SHALL follow `stable`, name `runs = { ci = "github-actions" }`, and give the target `github_release` with the credential `boomdrive-releases` and the assets `install.sh` and `versions.json`. No other installation SHALL name the target `github_release`. So GitHub's latest release, which serves `install.sh` and `versions.json`, is a version that stable held (the-flakes-github-release-follows-its-stable).

#### Scenario: The flake's policy

- **WHEN** the flake's `.config/timber.toml` is read as TOML
- **THEN** `installations.flake.github` gives `channel` `stable`, `runs` `{ ci = "github-actions" }` and `target.github_release` `{ credential = "boomdrive-releases", assets = ["install.sh", "versions.json"] }`, and no other installation gives a target `github_release`

#### Scenario: A second GitHub release, of beta

- **WHEN** a copy of the flake's policy also declares `installations.flake.preview`, following `beta`, with a target `github_release`
- **THEN** the nix project's channels case names `preview`

#### Scenario: The GitHub release follows beta

- **WHEN** a copy of the flake's policy gives `installations.flake.github` the `channel` `beta`
- **THEN** the nix project's channels case names `github` and `stable`

#### Scenario: A GitHub release with no versions.json

- **WHEN** a copy of the flake's policy gives `installations.flake.github`'s target `github_release` the assets `["install.sh"]`
- **THEN** the nix project's channels case names `github` and `versions.json`
