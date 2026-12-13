# Verify

The branch `change/the-persons-machines-take-beta-and-other-peoples-take-stable` at `36da502d`, cut from `bolt/the-set-is-released-by-timbers-publish` at `8ef37407`.

## Checks

`sluice exec bolt/the-set-is-released-by-timbers-publish`, run once with no command, ran the checks that the head's changes affect since `8ef3740`:

| task | outcome |
|---|---|
| `nix:format` | passed |
| `nix:lint` | passed |
| `nix:typecheck` | passed ("every case holds") |
| `root:format` | passed (794 files, 0 changed) |

Passed: 4 tasks, their results recorded under their keys for `36da502`.

## OpenSpec

- `openspec instructions apply --change the-persons-machines-take-beta-and-other-peoples-take-stable --json`: state `all_done`, 9 of 9 tasks complete.
- `openspec validate the-persons-machines-take-beta-and-other-peoples-take-stable --strict`: "Change 'the-persons-machines-take-beta-and-other-peoples-take-stable' is valid".

## Requirements and scenarios

The gate runs no test, so the cases of `nix:test` and `root:install` that the tasks name were read against the specs, not run here.

### flake-channels

**The flake's GitHub release follows the flake's stable.** `.config/timber.toml` declares `[installations.flake.github]` with `channel = "stable"`, `runs = { ci = "github-actions" }` and `target.github_release` with `credential = "boomdrive-releases"` and `assets = ["install.sh"]`, and no other installation. `nix/tests/channels.nix`'s `findings` compares the installation's `channel`, `runs` and whole `target` to those values, and flags every other installation that gives `github_release`.

- The flake's policy: the case "The flake's GitHub release follows stable" holds it.
- A second GitHub release, of beta: the case "A second GitHub release, of beta, is named" adds `installations.flake.preview`. The finding "installations.flake.preview gives a second target github_release" names it.
- The GitHub release follows beta: the case "A GitHub release that follows beta is named" gets "installations.flake.github, the github_release, follows beta, not stable", which names `github` and `stable`.

**No host key moves the flake's stable.** `findings` flags each signer that may claim `promotion` and gives neither `workflow` nor `passkey`. It also flags `channels.stable` or `channels.flake.stable` where either gives `on_each_publish`, or a `bound_to` other than `beta`. The policy has no signers and no channels table.

- The flake's policy: "No host key moves the flake's stable" holds it.
- A host key that may promote: "A host key that may promote is named" finds `signers.host-a`.
- A stable that moves on each publish: "A stable that moves on each publish is named" finds `channels.flake.stable`.
- A member's passkey that may promote: "A member's passkey may promote" finds nothing that names `alice`.

**The flake's policy names none of the person's machines.** `findings` flags each installation that follows `beta` or gives `after`. The policy declares only `flake.github`, on stable, with no `after`.

- The flake's policy: "The flake's policy names none of the person's machines" holds it, and "The flake's policy has no finding" holds that `findings policy` is empty.
- A host's installation: "A host's installation is named" finds `installations.flake.host-b`.

`nix/tests/default.nix` lists `channels`, and `nix:test`'s inputs include `/.config/timber.toml`. Each new case name is used once across `nix/tests`.

### install

**The install attaches the host by the attach command alone.** The attach path is unchanged. Given no attach command, `install.sh`'s last `say` names `flume host attach` and crew's flake, `github:boomdrivedev/crew`, at "crew's stable, the tag of GitHub's latest release of crew", and the header comment says the same. In `check-install.sh`, the "No attach command" case passes only on `flume host attach`, `github:boomdrivedev/crew` and `crew's stable`, in that order, and still fails on `boomdrive setup`. `README.md`'s Installing on a Mac in one command says crew's stable in both sentences that name crew's flake.

### booted-system

**The workflow boots the commit of each run.** In `.github/workflows/cache.yml`, the job `boot` is named `boot (aarch64-linux)` and runs on `ubuntu-24.04-arm`. It has no `needs`, no `if`, no matrix and no `outputs`. It sets up the cache `boomdrive` with `skipPush: true` and runs `nix build --no-link --print-build-logs .#checks.aarch64-linux.boot`. No job in the file has a `needs`. Only the comments of the file changed: the header and the comment above `boot` say the boot's check is no machine's to read.

- The boot's job and The boot never on x86_64-linux: these are the existing cases of `nix/tests/workflow.nix`, unchanged.
- Nothing waits on the boot: the new case "Nothing waits on the boot" reads each job's `needs`, in one-line form and as list items, and the `outputs` of `boot`.

The spec's Purpose was edited as task 3.3 says, because a delta carries no Purpose for a spec that already exists (design, Decision 6). `CLAUDE.md` and `openspec/config.yaml`'s `context` say the check is one no machine's deployer reads. Outside the archived changes, the only text that still says a box's pin reads the boot is the requirement that this change's RENAMED and MODIFIED delta replaces.

### README

"Which channel each host takes" comes before Installing on a Mac in one command and names no host. It covers the flake's beta and stable, the person's machines on beta through crew and their own repository, another person's host on stable, and no machine's deployer reading the boot or the cloud.

## Outcome

The checks pass and the work meets every task, requirement and scenario. The change is archived.
