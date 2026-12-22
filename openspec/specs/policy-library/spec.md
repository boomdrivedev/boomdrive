# policy-library Specification

## Purpose
The policy library that Boomdrive's tree holds in `policies/`: the recommended policy, whose three risk tiers say what each requires at each gate, the format each policy names, and the checks that hold each policy to its format and each released format unchanged.

## Requirements

### Requirement: The library is a moon project of its own

The folder `policies/` SHALL be the moon project `policies`, which `.moon/workspace.yml` lists, with one task for each check: `format`, `lint` and `typecheck`, each tagged `check-fast` and `check-static`, and `test`, tagged `check-fast` alone. Each SHALL name `/devenv.nix`, `/devenv.lock` and `/.prototools` among its inputs, or run uncached.

#### Scenario: The project and its checks

- **WHEN** the boomdrive crate's rules test reads `.moon/workspace.yml` and `policies/moon.yml`
- **THEN** `policies` is listed at `policies`, and its tasks `format`, `lint`, `typecheck` and `test` are each one check, the first three tagged `check-fast` and `check-static` and `test` tagged `check-fast` alone

### Requirement: The recommended policy gives three risk tiers

`policies/recommended.toml` SHALL give exactly the tiers `low`, `standard` and `critical`, and each tier SHALL name each gate of the format the policy names: the agent's checks before it submits, a merge into a bolt, a merge onto main, beta, stable, deploy and a flaky test (`the-recommended-policy-gives-three-risk-tiers@8468a35d85ba`). It SHALL extend no other policy.

#### Scenario: The tiers and their gates

- **WHEN** `policies:test` reads `policies/recommended.toml`
- **THEN** it gives the tiers `low`, `standard` and `critical` and no other, each names all seven gates, and it names no policy that it extends

#### Scenario: A tier with a gate missing

- **WHEN** `policies:test` reads a copy of the recommended policy whose `critical` tier names no deploy gate
- **THEN** it fails, naming `critical` and the deploy gate

### Requirement: The low tier requires the static checks alone past an agent's run

In the recommended policy, the `low` tier SHALL require the checks tagged `check-static` and `check-unit` before an agent submits, and `check-static` alone at a merge into a bolt and onto main. beta, stable and deploy SHALL move with no person's approval, and a flaky test SHALL read as a pass.

#### Scenario: The low tier

- **WHEN** `policies:test` reads `policies/recommended.toml`
- **THEN** the `low` tier requires `#check-static` and `#check-unit` before submit, `#check-static` alone at the bolt and main merges, nothing at beta, stable and deploy, each of those `auto`, and its flaky test reads as a pass

### Requirement: The standard tier requires the subcutaneous tests and stable the contract and end-to-end tests

In the recommended policy, the `standard` tier SHALL require the checks tagged `check-static`, `check-unit` and `check-subcutaneous` before an agent submits and at a merge into a bolt and onto main. Stable SHALL move by itself once the checks tagged `check-contract` and `check-e2e` pass. beta and deploy SHALL move by themselves, and a flaky test SHALL be quarantined by itself.

#### Scenario: The standard tier

- **WHEN** `policies:test` reads `policies/recommended.toml`
- **THEN** the `standard` tier requires `#check-static`, `#check-unit` and `#check-subcutaneous` before submit and at the bolt and main merges, `#check-contract` and `#check-e2e` at stable, nothing at beta and deploy, each of beta, stable and deploy `auto`, and its flaky test is quarantined `auto`

### Requirement: The critical tier waits for a person before stable

In the recommended policy, the `critical` tier SHALL add `check-contract` to the standard checks at a merge into a bolt, and `check-contract` and `check-e2e` at a merge onto main. Stable SHALL wait for an approval once `check-ui` passes and beta has run the version for a time with nothing sent back. Deploy SHALL take one installation first with `check-smoke` on each, and a flaky test SHALL be quarantined on an approval.

#### Scenario: The critical tier

- **WHEN** `policies:test` reads `policies/recommended.toml`
- **THEN** the `critical` tier requires the standard tier's checks before submit; adds `#check-contract` at the bolt merge and `#check-contract` and `#check-e2e` at the main merge; at stable requires `#check-ui` and a time on beta, `manual`; at deploy requires `#check-smoke`, one installation first, `auto`; beta `auto`; and its flaky test is quarantined `manual`

#### Scenario: No approvers named

- **WHEN** `policies:test` reads `policies/recommended.toml`
- **THEN** no gate of any tier names approvers, so each person who may approve in the drive may approve a manual gate (`every-gate-names-its-approvers-as-members`)

### Requirement: Each policy names the version of its format

Each policy of the library SHALL name the version of the format it is written in (`a-policy-names-its-format-and-every-released-format-stays-readable@5e3ae9599a1f`). `policies:typecheck` SHALL fail for a policy that names none, naming the file.

#### Scenario: The library's policies

- **WHEN** `policies:typecheck` runs on the tree
- **THEN** it passes, and `policies/recommended.toml` names format 1

#### Scenario: A policy that names no format

- **WHEN** `policies:test` runs the type check on a case policy that names no format
- **THEN** the type check fails, naming the case's file

### Requirement: A format the library does not define is refused, naming its version

`policies:typecheck` SHALL fail for a policy that names a format whose schema `policies/format/` does not hold, naming the file and the version it names, and SHALL read no other schema in its place.

#### Scenario: A newer format

- **WHEN** `policies:test` runs the type check on a case policy that names format 3, which `policies/format/` does not define
- **THEN** the type check fails, naming the case's file and the version 3

### Requirement: Each policy is read against the schema of its format

Each format version SHALL be defined by one JSON Schema, `policies/format/<version>.schema.json`, which admits only that version. `policies:typecheck` SHALL read each policy of the library against the schema of the format it names, and fail for a policy the schema refuses, naming the file and what the schema refuses.

#### Scenario: A gate the format has not

- **WHEN** `policies:test` runs the type check on a case policy whose `standard` tier names a gate that format 1 does not define
- **THEN** the type check fails, naming the case's file and the gate

#### Scenario: A policy other than auto or manual

- **WHEN** `policies:test` runs the type check on a case policy whose stable gate gives a policy `sometimes`
- **THEN** the type check fails, naming the case's file and `sometimes`

#### Scenario: A required check that is not a moon tag

- **WHEN** `policies:test` runs the type check on a case policy whose bolt gate requires `check-unit`, with no `#`
- **THEN** the type check fails, naming the case's file and `check-unit`

#### Scenario: An approver that is not a team

- **WHEN** `policies:test` runs the type check on a case policy whose stable gate names the approver `ada`, which is not written `@<name>`
- **THEN** the type check fails, naming the case's file and `ada`

#### Scenario: A number of approvals on an auto gate

- **WHEN** `policies:test` runs the type check on a case policy whose beta gate, `auto`, asks for `approvals = 2`
- **THEN** the type check fails, naming the case's file and `approvals`, since a gate whose policy is `auto` asks for no approval (`a-manual-gate-asks-for-a-number-of-approvals-one-unless-set@882eb460356b`)

#### Scenario: More approvals than approvers

- **WHEN** `policies:typecheck` reads a policy whose manual stable gate names the one approver `@release-managers` and asks for `approvals = 2`
- **THEN** it passes, since each approver is a team of many members

#### Scenario: A schema that admits another version

- **WHEN** `policies:test` runs the type check over a copy of the library whose `policies/format/1.schema.json` admits format 2
- **THEN** the type check fails, naming `1.schema.json`

### Requirement: A released format never changes

`policies:lint` SHALL fail where a format schema that the newest `policies-v*` tag holds differs at the checked revision, or is gone, naming the schema and the tag. It SHALL pass where no `policies-v*` tag exists, and where the revision adds a format of a new version.

#### Scenario: The tree

- **WHEN** `policies:lint` runs on the tree
- **THEN** it passes

#### Scenario: A released schema changed

- **WHEN** `policies:test` runs the lint on a scratch repository whose tag `policies-v0.1.0` holds `policies/format/1.schema.json`, and a later commit changes that schema
- **THEN** the lint fails, naming `policies/format/1.schema.json` and `policies-v0.1.0`

#### Scenario: A released schema gone

- **WHEN** `policies:test` runs the lint on a scratch repository whose tag `policies-v0.1.0` holds `policies/format/1.schema.json`, and a later commit removes it
- **THEN** the lint fails, naming `policies/format/1.schema.json` and `policies-v0.1.0`

#### Scenario: A new format

- **WHEN** `policies:test` runs the lint on a scratch repository whose tag `policies-v0.1.0` holds `policies/format/1.schema.json`, and a later commit adds `policies/format/2.schema.json` and leaves the first as it was
- **THEN** the lint passes

#### Scenario: Before the first release

- **WHEN** `policies:test` runs the lint on a scratch repository that holds `policies/format/1.schema.json` and no `policies-v*` tag
- **THEN** the lint passes

### Requirement: The format's documentation names each key

`policies/README.md` SHALL document each format version: each key, its values, its default and an example (`a-settings-names-are-settled-on-its-draft-documentation@0a38fb85ae53`). `policies:test` SHALL fail where a key that a format's schema defines is not named in it, naming the key and the format.

#### Scenario: The documentation

- **WHEN** `policies:test` reads each schema under `policies/format/` and `policies/README.md`
- **THEN** each key each schema defines is named in the documentation, written as code

#### Scenario: A key left out

- **WHEN** `policies:test` reads a copy of the documentation from which the deploy gate's one-installation-first key is gone
- **THEN** it fails, naming that key and format 1

#### Scenario: A key of format 2 left out

- **WHEN** `policies:test` reads a copy of the documentation from which the key that adds plugins' policies is gone
- **THEN** it fails, naming that key and format 2

### Requirement: Format 2 holds format 1's keys and adds a plugin's

`policies/format/2.schema.json` SHALL define format 2: it SHALL admit format 2 alone, hold each key of format 1 with the same values and meaning, and add two keys, a plugin's policy's name of its plugin and a repository's own file's list of the plugins' policies it adds (`a-plugin-gives-policies-that-require-its-own-checks@9fb4cfc2a0cb`). Format 1's schema SHALL stay as it is, and refuse both keys.

#### Scenario: The recommended policy under format 2

- **WHEN** `policies:test` runs the type check and the table test on a scratch copy of `policies/recommended.toml` that names format 2
- **THEN** the type check passes it, and the table test reads the same table as from the policy itself

#### Scenario: A plugin's key under format 1

- **WHEN** `policies:test` runs the type check on a case policy that names format 1 and its plugin
- **THEN** the type check fails, naming the case's file and the key that names the plugin

### Requirement: A repository's own file adds plugins' policies by name and version

A format 2 policy SHALL be able to name the plugins' policies it adds, one or more, each once, each written `<plugin>/<name>@<version>` with the exact version of the plugin's release (`a-policy-is-a-released-file-that-a-repository-extends@1bcc7cb6406b`). The type check SHALL refuse an added policy written any other way, naming the file and what it names.

#### Scenario: A repository's file that adds a plugin's policy

- **WHEN** `policies:test` runs the type check on a case policy of format 2 that extends `boomdrive/recommended@0.1.0`, gives a default tier and adds `acme-accessibility/accessibility@1.2.0`
- **THEN** the type check passes it

#### Scenario: An added policy with no version

- **WHEN** `policies:test` runs the type check on a case policy of format 2 that adds `acme-accessibility/accessibility`, with no version
- **THEN** the type check fails, naming the case's file and `acme-accessibility/accessibility`

### Requirement: A plugin's policy only adds

A format 2 policy that names its plugin SHALL hold that name and its tiers' gates alone, each gate one of `submit`, `bolt`, `main`, `beta`, `stable` and `deploy`, holding the checks it requires and no other key, so it never lowers or replaces what another policy requires (`a-plugin-gives-policies-that-require-its-own-checks@9fb4cfc2a0cb`). The type check SHALL refuse every other key, naming the file and the key.

#### Scenario: A plugin's policy

- **WHEN** `policies:test` runs the type check on a case policy of format 2 that names the plugin `acme-accessibility` and requires `#check-accessibility` at the `critical` tier's stable gate
- **THEN** the type check passes it

#### Scenario: A plugin's policy that extends a policy

- **WHEN** `policies:test` runs the type check on a case plugin's policy that also extends `boomdrive/recommended@0.1.0`
- **THEN** the type check fails, naming the case's file and `extends`

#### Scenario: A plugin's policy that adds plugins' policies

- **WHEN** `policies:test` runs the type check on a case plugin's policy that also adds another plugin's policy
- **THEN** the type check fails, naming the case's file and the key that adds plugins' policies

#### Scenario: A plugin's gate that names its policy

- **WHEN** `policies:test` runs the type check on a case plugin's policy whose stable gate requires its check and names the policy `manual`
- **THEN** the type check fails, naming the case's file and `policy`

#### Scenario: A plugin's policy for a flaky test

- **WHEN** `policies:test` runs the type check on a case plugin's policy that names the `critical` tier's flaky gate
- **THEN** the type check fails, naming the case's file and `flaky`

### Requirement: A plugin's policy requires a check at each gate it names

A format 2 policy that names its plugin SHALL name at least one gate, and each gate it names SHALL require at least one check, so a plugin's policy never adds nothing. The type check SHALL refuse a plugin's policy that names no gate, or a gate that requires no check, naming the file.

#### Scenario: A plugin's policy that names no gate

- **WHEN** `policies:test` runs the type check on a case policy of format 2 that names its plugin and no tier
- **THEN** the type check fails, naming the case's file and `tier`

#### Scenario: A plugin's gate with no required check

- **WHEN** `policies:test` runs the type check on a case plugin's policy whose stable gate names no `require`
- **THEN** the type check fails, naming the case's file and `require`

#### Scenario: A plugin's gate whose required checks are none

- **WHEN** `policies:test` runs the type check on a case plugin's policy whose stable gate requires `[]`
- **THEN** the type check fails, naming the case's file and `[]`

### Requirement: Each example of the documentation is a policy the type check passes

Each TOML example of `policies/README.md` SHALL be a policy that the type check passes under the format it names, so the documentation a plugin's author writes from shows only policies a reader takes. `policies:test` SHALL fail where one is refused, naming the documentation and the type check's words.

#### Scenario: The documentation's examples

- **WHEN** `policies:test` runs the type check on each fenced TOML block of `policies/README.md`
- **THEN** each passes, among them a plugin's policy and a repository's file that adds it, each of format 2

#### Scenario: An example that does more than add

- **WHEN** `policies:test` reads a copy of the documentation whose plugin's policy example also names `policy = "manual"` at its gate
- **THEN** it fails, naming the documentation and `policy`
