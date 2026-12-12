# Tasks

## 1. The flake's policy holds the flake's channels

- [ ] 1.1 The flake's `.config/timber.toml` declares the installation `github` of the component `flake`, following `stable` and applied by the repository's CI, with the target `github_release`, the credential `boomdrive-releases` and the one asset `install.sh`, the one installation whose target is a GitHub release; `nix/tests/channels.nix` holds it, `nix/tests/default.nix` lists it, and `nix:test` takes `/.config/timber.toml` as an input (design, Decisions 2, 4 and 7; Task notes 1.1). Verify `sluice exec main -- moon run nix:test` passes, its cases "The flake's GitHub release follows stable", "A second GitHub release, of beta, is named" and "A GitHub release that follows beta is named" among them.
- [ ] 1.2 The channels case names each signer that may claim a promotion and is no GitHub workflow's identity or member's passkey, and a stable that moves on each publish or is bound to another channel than beta, and the flake's policy has none (design, Decision 3; Task notes 1.2). Verify `sluice exec main -- moon run nix:test` passes, its cases "No host key moves the flake's stable", "A host key that may promote is named", "A stable that moves on each publish is named" and "A member's passkey may promote" among them.
- [ ] 1.3 The channels case names each installation that follows beta or comes after another, and the flake's policy has none and no finding at all (design, Decision 1; Task notes 1.3). Verify `sluice exec main -- moon run nix:test` passes, its cases "The flake's policy names none of the person's machines", "A host's installation is named" and "The flake's policy has no finding" among them.

## 2. A host that runs crew is told crew's stable

- [ ] 2.1 `install.sh`, given no attach command, names `flume host attach` and crew's flake, `github:boomdrivedev/crew`, at crew's stable, the tag of GitHub's latest release of crew, and its header comment says the same; `check-install.sh`'s "No attach command" case holds the words (design, Decision 5; Task notes 2.1). Verify `sluice exec main -- moon run root:install` passes.
- [ ] 2.2 `README.md`'s Installing on a Mac in one command says a host that runs crew takes crew's flake at crew's stable, the tag of GitHub's latest release of crew, in both sentences that name crew's flake (design, Decision 5; Task notes 2.2). Verify `sluice exec main -- moon run root:format` passes.

## 3. No machine reads the boot

- [ ] 3.1 `nix/tests/workflow.nix` has the case "Nothing waits on the boot": no job of the workflow `cache` names `boot` in its `needs`, and the job `boot` gives no `outputs` (design, Decision 6; Task notes 3.1). Verify `sluice exec main -- moon run nix:test` passes, the case among them.
- [ ] 3.2 `.github/workflows/cache.yml`'s header and the comment above the job `boot` say the boot's check is no machine's to read, each machine taking the version its channel names, and no line but comments changes (design, Decision 6; Task notes 3.2). Verify `sluice exec main -- moon run nix:lint` passes.
- [ ] 3.3 `CLAUDE.md` and `openspec/config.yaml`'s `context` say the job `boot (aarch64-linux)`'s check is one no machine's deployer reads, and `openspec/specs/booted-system/spec.md`'s Purpose says the same, nothing else of the spec changed by hand (design, Decision 6; Task notes 3.3). Verify `sluice exec main -- moon run root:changes` passes.

## 4. The README says which channel each host takes

- [ ] 4.1 `README.md` has the section "Which channel each host takes", before Installing on a Mac in one command, naming no host: the flake's beta and stable, the person's machines on beta through crew and their own repository, another person's host on stable, and no machine's deployer reading the boot or the cloud (design, Decisions 1 to 3 and 6; Task notes 4.1). Verify `sluice exec main -- moon run root:format` passes.

## Workflow follow-up

- The verify stage proves the change once, after every task is done, with `sluice exec bolt/the-set-is-released-by-timbers-publish`. No task runs a suite or a whole layer.
- Archiving the change writes `flake-channels`, and the deltas of `install` and `booted-system`, into `openspec/specs/`.
