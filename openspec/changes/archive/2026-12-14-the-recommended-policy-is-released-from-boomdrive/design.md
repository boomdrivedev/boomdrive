# Design

## Context

See proposal.md for why. The change rests on three accepted claims:
`the-recommended-policy-gives-three-risk-tiers@8468a35d85ba`, whose
table gives what each tier requires at each gate;
`a-policy-is-a-released-file-that-a-repository-extends@1bcc7cb6406b`,
which makes a policy a file in a released package that never changes,
extended by name and version, and has Boomdrive release the recommended
policies in a package of their own; and
`a-policy-names-its-format-and-every-released-format-stays-readable@5e3ae9599a1f`,
which has each policy name its format and keeps each released format's
meaning. A gate is spelled `require`, `policy` and `approvers`
(`every-tools-policy-spells-a-gate-with-require-policy-and-approvers@cbc088199b9d`),
and approvers are teams written `@<name>`
(`every-gate-names-its-approvers-as-members`), and a manual gate can
set how many approvals it asks for, one where it sets none
(`a-manual-gate-asks-for-a-number-of-approvals-one-unless-set@882eb460356b`).
The keys rest on
`a-settings-names-are-settled-on-its-draft-documentation@0a38fb85ae53`:
the section "Draft documentation" below is what the person reviewed, and
its keys and values are as the person settled them on 2026-12-14. The
narrative `a-test-and-release-policy-for-agents@b28575f14e4e` holds the
reviewed examples that the draft starts from.

Boomdrive's tree is one timber component today. `.config/timber.toml`
declares `flake`, whose paths list each top-level name but the site's,
with the outputs `install.sh` and `versions.json`, each a file that a
moon task makes. `cliff.toml`'s `exclude_paths` holds the site's paths,
and `check-component.sh` (`root:component`) holds every tracked file to
exactly one of the two. timber's version rule, `[version]`, is the
repository's, one for every component. timber renders each component's
notes from the commits that touch the component's paths, under the one
`cliff.toml` the revision holds (`timber-core`'s `notes.rs`), and hands
the template the full tag as `version`. git-cliff's own `exclude_paths`
chooses no commit there: only its command line reads it. The workflow
`publish` takes the first component's version from `timber publish
--json` and runs `timber follow "$version"`; timber's follow needs
`--component` where a policy declares more than one. Each component
takes timber's given channels, `beta` auto and `stable` manual and bound
to beta.

## Goals / Non-Goals

**Goals:**

- The recommended policy, released as a file of its own, by name and
  version, from a landing of `main`.
- Format 1, defined so that a check holds each policy of the library to
  it, and held unchanged once a release carries it.
- The library's versions apart from the flake's, so a change to one
  makes no version of the other.

**Non-Goals:**

- Reading a policy in boom, sluice or timber, finding one by its name
  and version, or merging a policy over the one it extends: each is its
  tool's change, reading the format this change releases.
- A repository's own policy file, a team's package, or a plugin's
  policies. Format 1 holds the keys of a repository's own file from the
  reviewed example, and a later format adds a plugin's.
- A GitHub release of the library: the drive's store holds each version,
  as timber holds every component's.

## Decisions

### 1. The library is a folder of boomdrive's tree and a timber component of its own

`policies/` holds the library, and `.config/timber.toml` declares it as
the component `policies` over `policies/**`, with the prefix
`policies-v`. The flake's paths already leave it out, since they list
top-level names. Each landing that changes the library is a version of
it alone, and one that changes only the flake makes none.

- Not taken: a repository of its own. It would need a gate, a publish
  workflow and a signer of its own for one file, where boomdrive's
  publish already signs each component's provenance.
- Not taken: the library inside the flake's component. Each flake
  release would be a library release, and a repository's pin bump would
  show a new policy version where nothing of the policy changed.

### 2. Each policy is one output, packed as a file

The component has one output for each policy, now `recommended.toml`,
packed by timber's `file` projection and made by
`policies:release-recommended`, which copies the tree's file to
`dist/recommended.toml`, as `root:release-install` copies `install.sh`.
A reader takes one policy at one version, so each is its own artifact.

- Not taken: one archive of the folder. A reader would unpack a folder
  to read one file, and every policy would change version together in
  the archive's bytes.

### 3. The repository's one version rule gives the library's versions

timber's `[version]` is the repository's, so the library takes the
flake's bump: a feature bumps the minor version, and while the major
version is 0, a breaking change does too. Its first version is
`policies-v0.1.0`. No file of the library names the library's version
(`no-file-of-a-tree-carries-a-version`): a policy names its format, and
the format's version is not the library's.

### 4. A format is one JSON Schema, which admits its own version alone

Format N is `policies/format/N.schema.json`, a JSON Schema that requires
`format = N` and refuses every key it does not define, so a policy that
uses a later format's key must name that format. `policies:typecheck`
reads each policy's `format` and checks the policy against that schema
alone, and refuses a format with no schema, naming its version: the
case the claim allows a reader to refuse. It also refuses a schema that
admits another version than its own.

- Not taken: the format in prose alone. No check could hold a policy to
  it, and each reader would read the prose its own way.
- Not taken: a Rust crate that defines the format. Its readers are in
  three repositories and none takes boomdrive's crates; a schema is read
  in any language, and the library's checks build nothing.

### 5. A released format is held unchanged against the newest library tag

`policies:lint` compares each schema that the newest `policies-v*` tag
holds with the same file at the checked revision, as JSON values, so a
change of layout alone is no change. A schema that differs or is gone
fails, naming it and the tag. The newest tag is enough: each release
holds every earlier one's schemas, since the lint refuses a removal. The
lint reads tags, so it never replays, like `root:commits`. It is the
library's lint, tagged `check-static`, so each gate holds it.

### 6. Format 1 holds the reviewed keys and the gates of the decision's table

Format 1 holds the keys the narrative's reviewed examples use,
`extends`, `[[paths]]` with `match` and `tier`, and each gate's
`require`, `policy` and `approvers`, and adds what the table needs and
no example names: `format`, the seven gates, the stable gate's time on
beta, the deploy gate's one installation first, and how a flaky test
reads. `require` takes moon tags alone, as sluice's file names a layer.
A gate's `approvers` take teams, `@<name>`, and `extends` names the
exact release it extends, `@0.1.0`. A repository's default tier is
`default_tier`, never `tier`, since TOML holds one value under a key and
`tier` is the table of the tiers' gates: so one file can set its default
tier and replace a gate (the person's choice of 2026-12-14). A manual gate's `approvals` is the
number of approvals it asks for, a whole number from 1, and 1 where it
sets none; a gate whose policy is `auto` refuses it
(`a-manual-gate-asks-for-a-number-of-approvals-one-unless-set@882eb460356b`).
Format 1 does not refuse a number of approvals above the number of
approvers a gate names, since each approver is a team of many members:
the person's ruling of 2026-12-14, which departs from that claim's
refusal of a larger number, written when an approver was one member. A
new version of the claim, proposed to Boom, carries the ruling. A
plugin's additions are a later format's, which only adds.

### 7. The recommended policy names no approvers

The library cannot know a drive's teams. A manual gate that names no
approvers lets each person who may approve in the drive approve it
(`every-gate-names-its-approvers-as-members`), and a team's policy that
extends the recommended one names its teams. The time on beta that the
critical tier's stable waits for is `2d`, as the person settled it,
since the decision says only "for a time".

### 8. The tools: taplo and jq, in POSIX sh

The project's checks are scripts of `/bin/sh`, as the root's are, and
run taplo, pinned in `devenv.nix` as the shell's package, which
treefmt's taplo also is: `taplo fmt --check` for the format, `taplo
lint --schema` against the format's schema, and `taplo get -o json` to
read a policy, which jq, already pinned, queries. taplo checks a schema
from a `file://` address with `--no-auto-config`, so no check reaches
the network.

- Not taken: check-jsonschema or another validator. It is one more
  tool, where taplo already formats the tree's TOML.

### 9. The notes' template knows the library's tag

timber renders every component's notes under the one `cliff.toml`, so
its body renders the sections `Moving a host` and `Tools` only where the
version does not open `policies-v`. `exclude_paths` stays the site's:
timber hands each component's own commits to the template, and the
command line's `release-preview` previews the flake. `check-component.sh`
holds every tracked file to exactly one of the flake's paths, the
library's and `exclude_paths`.

- Not taken: `policies/**` in `exclude_paths`. timber does not read it,
  so it would hide the library's commits only from `git cliff`'s
  command line, and `root:releases` could then render no library notes
  to test.

### 10. The publish job follows each component by its name

The publish step takes each component's version by its name from
`timber publish --json`, `select(.component == "flake")` and
`"policies"`, never the first. It follows the flake's version with
`timber follow --component flake` and gives its tag to the cache, as
now, and then follows the library's with `timber follow --component
policies`. A publish that names the library alone gives no tag, so the
cache builds nothing.

### 11. Boom takes a decision of this design

One decision claim, proposed through the proposing-claims skill with
this design as its provenance, records decisions 1 to 6, 9 and 10 with
the paths not taken, resting on the three claims of the Context. It
names no key: the documentation holds them, as the person settled
them.

## Draft documentation

The section below is `policies/README.md` as its reader will read it.
Its keys and values are as the person settled them on 2026-12-14.

> # Boomdrive's policy library
>
> A policy says what each risk tier requires at each gate. This folder
> is the library Boomdrive releases: the recommended policy,
> `boomdrive/recommended`, and the format every policy is written in.
> timber releases the library as the component `policies`, each version
> tagged `policies-v<version>`. A released version never changes: a
> repository takes a new one only by a pin bump through its gate.
>
> ## The recommended policy
>
> | Gate | `low` | `standard` | `critical` |
> |---|---|---|---|
> | `submit`: the agent's checks before it submits | `#check-static`, `#check-unit` | `#check-static`, `#check-unit`, `#check-subcutaneous` | the same |
> | `bolt`: a merge into a bolt | `#check-static` | `#check-static`, `#check-unit`, `#check-subcutaneous` | and `#check-contract` |
> | `main`: a merge onto main | `#check-static` | the same | and `#check-contract`, `#check-e2e` |
> | `beta` | `auto` | `auto` | `auto` |
> | `stable` | `auto` | `auto`, once `#check-contract` and `#check-e2e` pass | `manual`, once `#check-ui` passes and beta ran the version for `2d` with nothing sent back |
> | `deploy` | `auto` | `auto` | `auto`, one installation first, `#check-smoke` on each |
> | `flaky`: a flaky test | reads as a pass | quarantined, `auto` | quarantined, `manual` |
>
> `low` is for a site, documents or a prototype; `standard` for most
> code; `critical` for the code that keeps money, data, security or
> signing. No gate names approvers, so each person who may approve in
> your drive approves a `manual` gate; a policy of your own names your
> teams.
>
> ## Your own policy
>
> A team's policy extends the recommended one and replaces the gates it
> names:
>
> ```toml
> # acme/policies: regulated.toml
> format  = 1
> extends = "boomdrive/recommended@0.1.0"
>
> [tier.standard.stable]
> require   = ["#check-contract", "#check-e2e"]
> policy    = "manual"
> approvers = ["@release-managers"]
> approvals = 2
> ```
>
> A repository's own file extends one policy and gives its paths their
> tiers:
>
> ```toml
> format       = 1
> extends      = "boomdrive/recommended@0.1.0"
> default_tier = "standard"
>
> [[paths]]
> match = ["crates/payments/**"]
> tier  = "critical"
> ```
>
> ## Format 1
>
> | Key | Values | Default |
> |---|---|---|
> | `format` | the format's version, `1` | required |
> | `extends` | the one policy this one extends, `"<owner>/<name>@<version>"`, the exact version of its release | none: the policy is a base |
> | `default_tier` | in a repository's own file, the tier of each path that no `[[paths]]` names | none |
> | `[[paths]]` | `match`, a list of globs over the repository's paths, `**` for any depth; `tier`, the tier they take | none |
> | `[tier.<tier>.<gate>]` | one gate of one tier; `<tier>` a lower-case word, `<gate>` one of `submit`, `bolt`, `main`, `beta`, `stable`, `deploy`, `flaky` | none |
>
> Each gate's keys:
>
> | Key | Gates | Values | Default |
> |---|---|---|---|
> | `require` | each but `flaky` | the checks the gate requires, each a moon tag written `#<tag>` | `[]` |
> | `policy` | each but `submit`; on `flaky` with `reads = "quarantine"` | `"auto"`: moves once each required check passes; `"manual"`: waits for an approval as well | `"auto"` |
> | `approvers` | where `policy` is | teams of your account, each `"@<name>"` | none: each person who may approve in the drive |
> | `approvals` | where `policy` is `"manual"` | how many approvals of the version the gate waits for, one from each person: a whole number from `1` | `1` |
> | `ran_for` | `stable` | how long beta ran the version with no failed deploy and no move back: a whole number and `m`, `h` or `d`, such as `"2d"` | none |
> | `canary` | `deploy` | `true`: one installation takes the version first, and the rest after it | `false` |
> | `reads` | `flaky` | `"pass"`: a test that failed and then passed reads as a pass, and is reported; `"quarantine"`: it is quarantined through the gate | `"quarantine"` |
>
> A policy that extends another replaces each gate of a tier that it
> names, whole, and keeps the rest. It may add a tier, and never removes
> one.
>
> ## Versions of the format
>
> Each policy names its format in `format`. A new format only adds keys
> and values, so a policy keeps its meaning under the format it names.
> Boom, sluice and timber read every released format, and refuse a
> policy whose format is newer than any they know, naming its version.
> Format N's definition is the JSON Schema `format/N.schema.json`.

## Risks / Trade-offs

- [A released format's mistake can never be fixed in place] → A fix is
  a new format that only adds; the lint holds the old one, and its
  readers keep it.
- [Artifact names are one space for the whole store, so another
  repository's `recommended.toml` would meet this one's] → Each artifact
  name carries its version and the store refuses a second digest under a
  name; a rename of the output, before the first release, is the way out
  if the review asks for one.
- [`release-preview` shows a library commit among the flake's] → The
  preview is the command line's; timber's notes of each version hold
  its own component's commits alone.
- [A library version from a commit that changes only its checks carries
  the same policy bytes] → The notes say what changed; a pin bump to it
  changes no gate.
