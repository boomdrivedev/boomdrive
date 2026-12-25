# flake-channels Specification

## Purpose
What the flake's timber policy, `.config/timber.toml`, holds of the flake's channels and installations, so that the person's machines take the flake's beta and another person's machine takes the flake's stable, which only the person's approval moves (Boom: `the-persons-machines-take-beta-and-other-peoples-take-stable`).

## Requirements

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

### Requirement: No host key moves the flake's stable

Each signer that the flake's policy lists whose `kinds` hold `promotion` SHALL be named by `workflow` or `passkey`, never by `ssh`, since every agent on a host signs with the host's key (every-agent-on-a-host-runs-as-its-persons-user). The flake's stable SHALL stay timber's given: neither `[channels.stable]` nor `[channels.flake.stable]` SHALL give `on_each_publish`, or a `bound_to` other than `beta`. So stable moves by a promotion alone, which no agent can sign.

#### Scenario: The flake's policy

- **WHEN** the flake's `.config/timber.toml` is read as TOML
- **THEN** every signer whose `kinds` hold `promotion` gives `workflow` or `passkey`, and no table of stable gives `on_each_publish` or a `bound_to` other than `beta`

#### Scenario: A host key that may promote

- **WHEN** a copy of the flake's policy lists `signers.host-a` with `ssh = "ssh-ed25519 AAAA host-a"` and `kinds = ["promotion"]`
- **THEN** the nix project's channels case names `host-a`

#### Scenario: A stable that moves on each publish

- **WHEN** a copy of the flake's policy gives `channels.flake.stable` `on_each_publish = true`
- **THEN** the nix project's channels case names `stable`

#### Scenario: A member's passkey that may promote

- **WHEN** a copy of the flake's policy lists `signers.alice` with `passkey = "mbr_7Q2@acme"` and `kinds = ["promotion"]`
- **THEN** the nix project's channels case finds nothing wrong with `alice`

### Requirement: The flake's policy names none of the person's machines

The flake's policy SHALL declare no installation of the component `flake` that follows `beta`, and none that names `after`. The one installation that follows `beta` is the site's, `live`, which names no machine. The person's machines take the flake's beta through crew's beta and the repository that keeps them, which orders its own installations, so boomdrive's tree names none of them (no-private-text-or-real-host-name-in-the-repository).

#### Scenario: The flake's policy

- **WHEN** the flake's `.config/timber.toml` is read as TOML
- **THEN** `installations.site.live` alone gives `channel` `beta`, and no installation gives an `after`

#### Scenario: A host's installation

- **WHEN** a copy of the flake's policy declares `installations.flake.host-b` with `channel = "beta"` and `after = ["host-a"]`
- **THEN** the nix project's channels case names `host-b`
