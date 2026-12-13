# Design

## Context

See proposal.md, Why. The decision `the-persons-machines-take-beta-and-other-peoples-take-stable@cabd789af1b9` names three parts:

1. The person's machines follow their repository's beta, one after the other by `after`, and one of them is `manual` with the person as approver.
2. Another person's host pins crew's stable, and the flake's stable once crew goes.
3. A machine's deployer reads only its own channel, and nothing of the boot or of the cloud.

Its narrative, `a-release-reaches-the-machines-through-each-gate@ec9ea5e96393`, puts each part in a repository:

| Repository | beta | stable | Pins |
|---|---|---|---|
| Boomdrive flake | `auto` | `manual`, the person | each tool, from stable |
| crew | `auto` | `manual`, the person | the flake, from beta |
| the machines' repository | each machine `auto`, one `manual` | none | crew, from beta |
| another person's host | | | crew, later the flake, from stable |

What stands in boomdrive today:

- No `.config/timber.toml` and no channel. The workflow `release` tags each version and publishes it as GitHub's latest release, with `install.sh` as its one file. `install.sh` is served from GitHub's latest release (`the-one-install-is-a-script-that-adds-the-set-from-the-flake@dcf1dc4b6cf6`).
- `install.sh`, given no attach command, ends by naming crew's flake as `github:boomdrivedev/crew`, crew's newest landing. The README and the `install` spec say the same, and `check-install.sh` holds the words.
- The `booted-system` requirement "The workflow boots every commit a box may take" says a box takes only a commit whose `boot (aarch64-linux)` passed, citing the machines' repository's own record. `.github/workflows/cache.yml`'s comments, `CLAUDE.md` and `openspec/config.yaml`'s context say the boot's check is what a box's pin reads.
- `boomdrive-is-versioned-by-timbers-publish` stands beside this change in the bolt `the-set-is-released-by-timbers-publish`. It gives the set's versions through timber's publish (`no-file-of-a-tree-carries-a-version@05cb6ae7f0ac`, `a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it@d130dd4a3ec3`). Both changes were cut from the same base, and neither is after the other. A later change declares the set's outputs to timber's publish.
- crew's twin, `crew-follows-beta-on-the-persons-machines-and-stable-on-others`, stands on crew's bolt: crew's GitHub release follows crew's stable, and crew's setup skill pins a Mac at the tag of GitHub's latest release of crew.

What timber reads, from its policy file's specs (`policy-file`, `github-release-target`, timber main `75d7c033`):

- `beta` moves on each accepted publish. `stable` is bound to `beta` and moves by a promotion alone. Both are givens.
- An installation is `[installations.<component>.<name>]` where the file declares components, with `channel`, `policy`, `after`, `target`, `runs` and `approvers` where it is manual.
- The target `github_release` reads `credential` and `assets`, each asset an output name of the component, and makes the GitHub release that GitHub marks latest.
- A person's move counts through the channel's approvers, or through the signers that may claim a promotion where it names none. A person's move never comes from a CI job (`a-policys-move-counts-only-from-mains-workflow-for-a-version-it-built@4ea4899cf05d`).

Claims this design relies on: `the-flakes-github-release-follows-its-stable@aa79911b223d`, `beta-takes-each-landing-and-stable-waits-where-others-take-it@aafdb71b8de2`, `no-private-text-or-real-host-name-in-the-repository@6402bca835cf`, `every-agent-on-a-host-runs-as-its-persons-user@c6c894cece54`, `every-approval-is-signed-with-its-approvers-passkey@8ba47b4df9b2`, `offering-is-never-trusting@54abecb2a71c`, `a-yes-that-moves-a-channel-is-the-members-signed-ask@7023970a0092`, `a-host-that-runs-crew-takes-the-boomdrive-crew-flake@4f8e489fa0ba`, `a-host-takes-a-release-only-through-each-pin-that-gated-it@672712b6dffe`, `the-boot-starts-a-place-before-a-set-reaches-a-box@1206cffdf550`, `the-policy-is-read-from-a-landed-revision@eb34397cb996`, `a-code-comment-says-its-point-or-names-a-claim@78105795d12c` and `each-tracked-file-has-a-formatter@7bd720a7a6c1`.

## Goals / Non-Goals

**Goals:**

- GitHub's latest release of Boomdrive, from which `install.sh` is served, is a version that the flake's stable held.
- No key that an agent on a host can use moves the flake's stable.
- The flake's policy names none of the person's machines.
- A host that runs crew is told to take crew's stable.
- Nothing in boomdrive's tree says that a machine reads the boot.

**Non-Goals:**

- The component `flake`, its outputs, its signers, its acceptance, timber's publish and the workflow `release`. These are `boomdrive-is-versioned-by-timbers-publish`'s, and the set's outputs are a later change's.
- Naming the person as the flake's stable's approver. No repository can name them yet (Decision 3), and the change that names them is its own.
- The machines' repository's pin of crew's beta, its installations and its deployer's read of the boot. That repository makes its own change.
- timber's daily apply of stable on a member's Mac (`a-members-mac-applies-stable-once-a-day@069ca13b3687`). It needs a nix-darwin adapter and a timer that timber does not have yet.
- The boot as a required check of the flake's merge gate. It is `the-flakes-merge-gate-builds-every-system-and-boots`'s, held on its own bolt.

## Decisions

### 1. The person's machines take the flake's beta through crew and their own repository, and boomdrive names none of them

crew pins the flake's beta (`crew-follows-each-set-release-by-an-update-place@0520a989808f`), and the repository that keeps the person's machines pins crew's beta and orders its own installations. The flake's policy declares no installation that follows beta or names `after`, and the nix project's channels case holds this.

- Not taken: an installation for each of the person's machines in the flake's policy. It would name the person's hosts in boomdrive's tree, which `no-private-text-or-real-host-name-in-the-repository` rules out, and the flake's binding would apply them while the machines' repository already switches them.

### 2. The flake's GitHub release follows the flake's stable

The flake's policy holds:

```toml
[installations.flake.github]
channel = "stable"
runs = { ci = "github-actions" }

[installations.flake.github.target.github_release]
credential = "boomdrive-releases"
assets = ["install.sh"]
```

`install.sh` is how another person installs the set, and it is served from GitHub's latest release. With the GitHub release following stable, that person takes only versions that the flake's stable held, and stable moves on the person's yes alone.

- `channel = "stable"` and `assets = ["install.sh"]` are what `the-flakes-github-release-follows-its-stable` decides. The component is `flake`, which that claim and the narrative name.
- `credential = "boomdrive-releases"` names the credential that the job holds, as crew names `crew-releases` and sluice names `sluice-releases`.
- `runs = { ci = "github-actions" }`: the cloud starts the job that timber's setup writes, with `boomdrivedev/timber-action`. Neither is built, so no GitHub release is made through this installation until they are. The releases that the workflow `release` made stay, and GitHub's latest stays the last of them until stable first moves.

Not taken:

- The GitHub release following beta, as each landing's release does today. A new person would take every landing with no approval, which the decision rules out.
- `install.sh` reading the flake's stable from timber's store. Another person's Mac does not read the person's drive's store.

Where the merge of the bolt's two changes meets a second maker of the flake's GitHub release, it keeps this installation as the one.

### 3. No host key moves the flake's stable, and stable names no approver yet

Each signer whose `kinds` hold `promotion` is named by `workflow` (main's CI job) or `passkey` (a member), and never by `ssh`. The flake's stable stays timber's given: it has no `on_each_publish` and is bound to `beta` alone.

Every agent on a host runs as the person's user and can sign with the host's key (`every-agent-on-a-host-runs-as-its-persons-user`). A move that waits on a person is signed only by that person (`offering-is-never-trusting`), with a key the ledger holds for them (`every-approval-is-signed-with-its-approvers-passkey`). A CI job never makes a person's move. So stable moves only by a member's passkey.

No repository can name the person yet. timber reads a member by a member id under a trusted-root file the repository commits, and the decided form names approvers as principals of a trust domain the policy pins (`a-yes-that-moves-a-channel-is-the-members-signed-ask`). Neither stands in any repository of the drive. Until a change of its own names the person, the flake's policy names no signer that may make a person's move, so stable does not move. Another person's Mac keeps the release it has (`a-host-takes-a-release-only-through-each-pin-that-gated-it`).

`.config/sluice.toml`'s signer, a host's SSH key, signs sluice's verdicts. It is no signer of the timber policy, and the case reads the timber policy alone.

Not taken:

- A host's key as stable's approver. Any agent on that host could then move stable.
- Holding this change until the person can be named. The GitHub release and the guard stand on their own, and nothing moves meanwhile.

### 4. A case of the nix project's test holds the flake's policy

`nix/tests/channels.nix` reads `.config/timber.toml` with `builtins.fromTOML`. One function, `findings`, takes a policy and gives a line for each break of the three requirements of `flake-channels`, each naming its table. Its cases run it on the tree's file and on copies that each case changes. `nix/tests/default.nix` lists the file, and `nix:test` takes `/.config/timber.toml` as an input, so moon replays no stale pass.

Not taken:

- `timber policy`. It reads the policy only at a branch's landed head, never from a checkout (`the-policy-is-read-from-a-landed-revision`), so it cannot read a worktree's edit.
- A root script. The shell has no TOML reader that the gate pins, and nix's `fromTOML` is one the nix project's test already runs. The policy governs the flake's releases, which the nix project owns.

### 5. A host that runs crew is told crew's stable

Given no attach command, `install.sh` names crew's flake, `github:boomdrivedev/crew`, at crew's stable: the tag of GitHub's latest release of crew, which crew's twin makes follow crew's stable. The README says the same in both places it names crew's flake. `check-install.sh`'s "No attach command" case holds the words.

Not taken:

- `install.sh` asking GitHub for crew's latest tag, to print a whole flake reference. It is one more call to a remote, and one more way to fail, in an install that installs no crew. crew's setup skill reads that tag where it pins the Mac.
- Naming the flake's stable for a host that runs crew. crew is still how a host takes the runner (`a-host-that-runs-crew-takes-the-boomdrive-crew-flake`). Once crew goes, the install's own GitHub release already follows the flake's stable.

### 6. No machine reads the boot

The `booted-system` requirement is renamed "The workflow boots the commit of each run". It keeps the boot's job and its two scenarios. In place of "a box takes only a commit whose boot passed", it says that no machine's deployer reads the boot's check and no job waits on it, citing the accepted decision for the machines' repository's record. A third scenario, "Nothing waits on the boot", is a new case of `nix/tests/workflow.nix`.

The spec's Purpose ends "as the check a box's pin reads". A delta carries no Purpose for a spec that stands, so a task edits that clause in this change, as OpenSpec's instructions say and as `a-boomdrive-release-reports-its-own-version` did for `releases`. `.github/workflows/cache.yml`'s two comments, `CLAUDE.md` and `openspec/config.yaml`'s context say the same in their own words.

This change moves no machine. The machines' repository reads the boot today, and stops in its own change. Until the flake's merge gate boots each candidate (`the-boot-starts-a-place-before-a-set-reaches-a-box`), a version whose boot fails can reach the person's machines through beta. The decision names that cost: a fault reaches the person's machines before anyone else runs it.

- Not taken: keeping the requirement's words until the merge gate boots. They would hold a rule that the accepted decision replaced.

### 7. Two changes of the bolt write the same files

This change and `boomdrive-is-versioned-by-timbers-publish` may both write `.config/timber.toml`, `install.sh`, `README.md`, `CLAUDE.md` and `openspec/config.yaml`.

- This change adds tables and lines, and rewrites none of the other's.
- Where this change finds no `.config/timber.toml`, it writes the file with a header and its own tables. Until the other change's component `flake`, with its output `install.sh`, joins it, timber cannot read the file. Nothing reads it before the bolt lands, and the bolt lands both changes.
- taplo formats the file, as it does `.config/sluice.toml` (`each-tracked-file-has-a-formatter`).

## Risks / Trade-offs

- [The flake's stable cannot move until the person is named] → Another person's Mac keeps its release, which is what the decision wants of a version the person has not approved. The change that names the person is the planner's to order.
- [The bolt lands with no component `flake`, or with no output `install.sh`] → timber would refuse the policy at main's head. The component is the other change's, in the same bolt. Its outputs are the later change's, and the GitHub release moves through no installation until timber's job exists (Decision 2). The verify stage of the bolt reads the merged file.
- [The bolt's workflow `release` still makes a GitHub release at each version] → GitHub's latest would be beta's. The workflow is the other change's. Where the merge meets it still making one, the merge keeps this installation as the one maker (Decision 2).
- [A version whose boot fails reaches the person's machines] → The accepted cost (Decision 6), closed by the flake's merge gate.
- [`install.sh` names crew's stable in words, not a reference] → A person reads the tag from GitHub's latest release of crew, as crew's setup skill does for them.

## Migration Plan

Nothing on a host moves with this change. timber reads the flake's policy at main's landed head once the bolt lands.

These must stand before the flake's stable or its GitHub release moves. Each is its own work, which the planner orders:

1. The set's versions come from timber's publish (`boomdrive-is-versioned-by-timbers-publish`), and the component `flake` declares `install.sh` as an output.
2. timber's setup writes the flake's apply job, and `boomdrivedev/timber-action` exists, for the GitHub release.
3. A change names the person as the flake's stable's one approver, once their key can be named under the trust domain the policy pins.
4. The machines' repository pins crew from crew's beta with its installations, and reads nothing of the boot.

Rollback: revert the change. No channel has moved, so there is nothing to move back.

## After deploy

None. The flake's policy is read by timber at main's landed head, and no step on a host follows this change.

## Task notes

**1.1** Where `.config/timber.toml` stands, add the installation of Decision 2 below what it holds. Where it does not, write it with a header comment saying it is timber's policy for the flake, read at a landed revision of main, and naming `the-persons-machines-take-beta-and-other-peoples-take-stable` and `the-flakes-github-release-follows-its-stable` for the installation. A comment names a rule only as a Boom claim (`a-code-comment-says-its-point-or-names-a-claim`), and names no host. Write `nix/tests/channels.nix`:

- Its opening comment says what it holds: the `flake-channels` spec, and Decisions 1 to 4.
- `policy` is `builtins.fromTOML (builtins.readFile ../../.config/timber.toml)`.
- `installations policy` gives each installation as `{ name; table; }`: each table under `installations` that holds `channel` or `target`, and each such table one level below the others, since a file that declares components nests them under their component.
- `findings policy` gives the breaks of requirement 1:
  - no `installations.flake.github`;
  - its `channel` is not `stable`, a line naming `github` and `stable`;
  - its `runs` is not `{ ci = "github-actions"; }`;
  - its target is not `github_release` with exactly `credential = "boomdrive-releases"` and `assets = [ "install.sh" ]`;
  - another installation gives a target `github_release`, a line naming it.
- Cases, each a list of what fails:
  - "The flake's GitHub release follows stable": no line of `findings policy` names `github_release` or an installation's target;
  - "A second GitHub release, of beta, is named": a copy adds `installations.flake.preview` following beta with `target.github_release`, and a finding names `preview`;
  - "A GitHub release that follows beta is named": a copy sets `installations.flake.github.channel` to `beta`, and a finding names `github` and `stable`.
- Add `"channels"` to `nix/tests/default.nix`'s list of files, and `'/.config/timber.toml'` to `nix/moon.yml`'s `test` inputs.

**1.2** Extend `findings` with the breaks of requirement 2:

- each `signers.<name>` whose `kinds` hold `promotion` and that gives neither `workflow` nor `passkey`, a line naming `<name>`;
- `channels.stable` or `channels.flake.stable` giving `on_each_publish`, or a `bound_to` other than `beta`, a line naming `stable`.

Cases:

- "No host key moves the flake's stable": no finding names a signer or stable;
- "A host key that may promote is named": `signers.host-a` with `ssh = "ssh-ed25519 AAAA host-a"` and `kinds = [ "promotion" ]`, named;
- "A stable that moves on each publish is named": `channels.flake.stable.on_each_publish = true`, named;
- "A member's passkey may promote": `signers.alice` with `passkey = "mbr_7Q2@acme"` and `kinds = [ "promotion" ]`, and no finding names `alice`.

**1.3** Extend `findings` with requirement 3: each installation whose `channel` is `beta` or that gives `after`, a line naming it. Cases:

- "The flake's policy names none of the person's machines": no finding names an installation for beta or `after`;
- "A host's installation is named": `installations.flake.host-b` with `channel = "beta"` and `after = [ "host-a" ]`, named `host-b`.

Then "The flake's policy has no finding" asserts that `findings policy` is empty.

**2.1** In `install.sh`, the last `say` of an install with no attach command says that a host that runs crew takes crew's flake, `github:boomdrivedev/crew`, at crew's stable, the tag of GitHub's latest release of crew, which carries crew and the runner. The header comment's sentence on crew's flake says the same. In `check-install.sh`, the "No attach command" case passes only where the words name `flume host attach`, `github:boomdrivedev/crew` and `crew's stable`, in that order.

**2.2** In `README.md`'s Installing on a Mac in one command, the two sentences that name crew's flake say it is taken at crew's stable, the tag of GitHub's latest release of crew.

**3.1** In `nix/tests/workflow.nix`, add the case "Nothing waits on the boot": no line of the workflow names `boot` in a job's `needs`, in its one-line form or as an item of its list, and the job `boot` has no `outputs:` line.

**3.2** In `.github/workflows/cache.yml`, the header's sentence says the job boot's check is no machine's to read, each machine taking the version its channel names (`the-persons-machines-take-beta-and-other-peoples-take-stable`). The comment above the job `boot` drops "A box takes only a commit whose boot passed" and says the same. No line but comments changes.

**3.3** In `CLAUDE.md`'s description of the flake, the job `boot (aarch64-linux)` is one "whose check no machine's deployer reads", citing the decision. In `openspec/config.yaml`'s `context`, "the check a box's pin reads" becomes "a check no machine's deployer reads". In `openspec/specs/booted-system/spec.md`'s Purpose, "run by the workflow `cache` as the check a box's pin reads (record 0020 as amended on 2026-11-14)" becomes "run by the workflow `cache`, whose check no machine's deployer reads (record 0020 as amended on 2026-11-14; `the-persons-machines-take-beta-and-other-peoples-take-stable`)". Nothing else of the spec changes by hand.

**4.1** In `README.md`, a section "Which channel each host takes" before Installing on a Mac in one command says, naming no host:

- The flake has two channels in timber. beta takes each version its gate landed. stable moves only by a promotion that a member's passkey signs, never a host's key, and does not move until the flake's policy names the person.
- The person's machines take beta: crew pins the flake's beta, and the repository that keeps the person's machines pins crew's beta and orders them. The flake's policy names none of them.
- Another person's host takes stable: `install.sh`'s GitHub release follows the flake's stable, and a host that runs crew takes crew's stable, the tag of GitHub's latest release of crew. Once crew goes, such a host pins the flake's stable.
- No machine's deployer reads the boot or the cloud. Each takes the version its channel names.
