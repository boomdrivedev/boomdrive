# Proposal

## Why

The person accepted `the-persons-machines-take-beta-and-other-peoples-take-stable@cabd789af1b9`, which binds boomdrive and crew. The person's machines take beta, the NixOS one only once the person's Mac reports that it runs the version. Another person's machine takes stable, and stable moves only on the person's approval. A machine's deployer reads only its own channel, and nothing of the boot or of the cloud. Its narrative, `a-release-reaches-the-machines-through-each-gate@ec9ea5e96393`, gives the flake's part: the flake's stable waits for the person, and `install.sh`'s GitHub release follows it (`the-flakes-github-release-follows-its-stable@aa79911b223d`).

Today boomdrive's tree says otherwise in three places:

- The flake has no channel. The workflow `release` publishes each version as GitHub's latest release, so a new person's install takes whatever landed last, with no approval.
- `install.sh` and the README name crew's flake as `github:boomdrivedev/crew` for a host that runs crew, which is crew's newest landing, not crew's stable.
- The spec `booted-system`, the workflow `cache`'s comments, `CLAUDE.md` and `openspec/config.yaml` say the boot's check is what a box's pin reads. The decision says a machine's deployer reads nothing of the boot.

## What Changes

- **The flake's GitHub release follows the flake's stable.** The flake's timber policy, `.config/timber.toml`, declares the installation `github` of the component `flake`. It follows `stable`, the repository's CI applies it, and its target is the GitHub release with `install.sh` as its one asset. So GitHub's latest release of Boomdrive, which `install.sh` is served from, is a version that the flake's stable held.
- **No host key moves the flake's stable.** Every signer that the flake's policy lets claim a promotion is a GitHub workflow's identity or a member's passkey, and never a host's SSH key. The flake's stable stays timber's given: bound to beta, and moved by a promotion alone.
- **The flake's policy names none of the person's machines.** It declares no installation that follows beta or comes `after` another. The person's machines and their order are installations of the repository that keeps them (`no-private-text-or-real-host-name-in-the-repository@6402bca835cf`).
- A case of the nix project's test holds the flake's policy to the three, and the test's task takes the policy as an input.
- **A host that runs crew takes crew's stable.** `install.sh`, given no attach command, names crew's flake at crew's stable, the tag of GitHub's latest release of crew. The README says the same, and the install's check holds the words.
- **No machine reads the boot.** The boot's check is no machine's to read: each machine takes the version its channel names. The spec `booted-system`, the workflow `cache`'s comments, `CLAUDE.md` and `openspec/config.yaml` stop saying that a box's pin reads it.
- The README says which channel each host takes.

## Capabilities

### New Capabilities

- `flake-channels`: what the flake's timber policy holds of the flake's channels and installations: the flake's GitHub release follows stable, no host key moves stable, and the policy names none of the person's machines.

### Modified Capabilities

- `install`: given no attach command, the install names crew's flake at crew's stable.
- `booted-system`: the workflow boots each run's commit, and its check is read by no machine's deployer.

## Impact

- Files: `.config/timber.toml` (written, or added to where the bolt already holds it), `nix/tests/channels.nix` (new), `nix/tests/default.nix`, `nix/moon.yml`, `install.sh`, `check-install.sh`, `README.md`, `CLAUDE.md`, `openspec/config.yaml`, `.github/workflows/cache.yml` (comments alone).
- Beside this change in the bolt `the-set-is-released-by-timbers-publish`, `boomdrive-is-versioned-by-timbers-publish` gives the set's versions through timber's publish (`no-file-of-a-tree-carries-a-version@05cb6ae7f0ac`), and a later change declares the set's outputs to timber's publish. This change writes only the installation, its own case and the words named above. Where both changes write `.config/timber.toml`, the file holds the tables of both (design, Decision 6).
- Other repositories: crew's twin, `crew-follows-beta-on-the-persons-machines-and-stable-on-others`, stands on crew's bolt. The repository that keeps the person's machines pins crew from crew's beta, and declares its machines' installations, their order by `after`, and a `manual` one with the person as approver. That is its own change, and boomdrive's tree names none of those machines.
- Not built here, and owed before the flake's stable can move: the flake's policy names the person as stable's one approver by their passkey under the trust domain the policy pins (`a-yes-that-moves-a-channel-is-the-members-signed-ask@7023970a0092`). Until then the policy names no signer that may make a person's move of stable, so stable does not move, and GitHub's latest release stays the last one that the workflow `release` made.
- Rules: departs from the `booted-system` requirement that a box takes only a commit whose boot passed, which cited the machines' repository's record. The accepted decision replaces it (design, Decision 5).
