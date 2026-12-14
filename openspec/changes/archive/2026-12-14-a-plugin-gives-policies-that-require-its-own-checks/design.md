# Design

## Context

See proposal.md for why. The change carries out
`a-plugin-gives-policies-that-require-its-own-checks@9fb4cfc2a0cb`: a
plugin's flake gives its policies with its other additions, at the
plugin's one version; a plugin's policy only adds, its own check by its
moon tag required at the gates of the tiers it names; the gate that
requires a check decides when it runs
(`a-check-runs-at-the-gates-that-require-it@1ceae0728232`); and a
repository that turns the plugin on adds its policy to its policy file
in the same chore
(`a-repository-turns-a-plugin-on-in-one-chore@e5396962c0a6`). A
repository's policy file extends one policy and adds the policies of its
plugins, and a policy that extends another replaces each gate it names,
whole (`a-policy-is-a-released-file-that-a-repository-extends@1bcc7cb6406b`).
A plugin is one flake that gives each tool its addition at one version
(`a-boomdrive-plugin-is-one-flake-across-the-tools@26beea2062d2`). Each
policy names its format, and a new format only adds
(`a-policy-names-its-format-and-every-released-format-stays-readable@5e3ae9599a1f`).
The keys are the person's to settle on their draft documentation
(`a-settings-names-are-settled-on-its-draft-documentation@0a38fb85ae53`):
the section "Draft documentation" below is that draft.

The library, `policies/`, holds format 1, its schema
`policies/format/1.schema.json`, its documentation `policies/README.md`,
the recommended policy and the moon project's checks: `policies:typecheck`
(`check-policies.sh`) reads each policy against the schema of the format
it names with `taplo lint`, and refuses a format with no schema;
`policies:lint` (`check-formats.sh`) holds each schema the newest
`policies-v*` tag holds unchanged; `policies:test` (`test-policies.sh`)
runs the type check on each case under `policies/cases/`, whose first
comment gives the words its refusal holds, and holds the documentation
to each key each schema defines. No `policies-v*` tag exists yet. The
library's decision, `boomdrive-releases-the-policy-library-as-a-timber-component-of-its-own`,
proposed and not yet accepted, has a plugin's keys in a later format,
which only adds. The set carries one Boomdrive plugin, headwater's,
whose package copies the plugin's folder of headwater's tree whole
(`nix/packages/headwater-plugin.nix`); it gives no policy.

## Goals / Non-Goals

**Goals:**

- A plugin's policy and a repository's file that adds one, each written
  in a format the library defines.
- A check that holds a plugin's policy to only adding, run on each case
  and on each example the documentation shows.
- Documentation a plugin's author writes from: where its flake gives its
  policies, the name each takes, and what a reader does with one.

**Non-Goals:**

- Reading a plugin's policy in boom, sluice or timber, finding it by its
  name and version, or adding its checks to a repository's gates: each is
  its tool's change, reading the format this change defines.
- A plugin's own flake, its setup skill and the chore that turns it on.
- A package of the type check for a plugin's own gate. A plugin's author
  runs `policies/check-policies.sh` on its policy, and each reader
  refuses what the format refuses.
- Any change to the set's modules or packages: headwater's package
  already copies its plugin whole, so a `policies/` folder there reaches
  the set as it is.

## Decisions

### 1. A plugin's keys are format 2's, and format 1 stays as it is

`policies/format/2.schema.json` holds each key of format 1 with the same
values, admits format 2 alone, and adds the plugin's name and the list
of added policies. Format 1 is unreleased, but its readers are built in
three repositories, each at its own pace. A reader that knows format 1
alone refuses a plugin's policy, naming format 2, and never takes it as
a base whose gates replace others whole. This follows the library's
decision, which has a plugin's keys in a later format.

- Not taken: the two keys added to format 1 before its first release.
  Readers are built from format 1 as the person settled it on
  2026-12-14, and one built before the keys came would take a plugin's
  policy that names format 1 as a base, replacing a gate with the
  plugin's one check. A format of its own keeps one meaning for each
  version from its first reader on.

### 2. A plugin's policy names its plugin, and that makes it one that only adds

A policy that names its plugin is a plugin's policy. Its name lets the
type check, which reads one policy alone, hold it to only adding, and
lets a reader say which plugin added each check on the person's card.

- Not taken: a gate key of its own for an added check, beside `require`.
  The decision's own example writes `require`, and the gate would then
  hold two lists that mean nearly the same.
- Not taken: a plugin's policy known only by how a repository's file
  names it. The type check could then hold nothing of a plugin's policy
  on its own, in the plugin's tree.

### 3. A plugin's policy holds its name and required checks alone

A plugin's policy holds `format`, its plugin's name and its tiers'
gates. Each gate it names is one of `submit`, `bolt`, `main`, `beta`,
`stable` and `deploy`, and holds `require` alone, with one check or
more, and it names one gate or more. It never extends, gives tiers to
paths, adds other policies, names a gate's policy, approvers, approvals,
time on beta or one installation first, or names the flaky gate. Each of
those would lower or replace what another policy requires, or change how
a gate moves, where the decision lets a plugin only add a check. The
flaky gate requires no check, so a plugin has nothing of its own to add
there.

### 4. A repository's own file adds plugins' policies by name and exact version

A format 2 policy names the plugins' policies it adds, each
`<plugin>/<name>@<version>`, the exact version of the plugin's release,
as `extends` names its policy. It is the key of a repository's own file,
as `default_tier` and `[[paths]]` are: each repository turns a plugin on
in its own chore (`a-repository-turns-a-plugin-on-in-one-chore`), so a
team's policy that added a plugin's policy would require a check that a
repository without the plugin has no task for. The schema cannot tell a
repository's file from a team's, so the documentation says it, as it
does for `default_tier`.

### 5. A reader adds a plugin's checks after every gate is replaced

A reader takes a repository's policy in one order: the base, each policy
that extends it replacing each gate it names, the repository's own
gates, and then each added policy, whose checks join the `require` of
the gate they name. So a gate that a policy replaces never removes a
plugin's check, and the decision's "never lowers or removes what
another policy requires" holds whatever order the files are written in.
A plugin's policy adds no tier: each tier it names is one that the
repository's policy gives. Two plugins that require checks at one gate
both add to it, as the decision's consequences say.

- Not taken: a plugin's checks joined before the repository's own gates.
  A repository that replaced a gate would then drop each plugin's check
  at it.

### 6. A plugin's own checks are the plugin author's to name

The type check holds that a plugin's policy only adds. It cannot see
which moon tags a plugin's tasks carry, so the documentation says that a
plugin's policy requires the plugin's own checks, those its flake gives
the repository as tasks.

- Not taken: a rule that each required tag holds the plugin's name. The
  decision's own example has the acme-accessibility plugin require
  `#check-accessibility`, and a repository's moon tags are one space that
  the plugin's tasks share.

### 7. A plugin's flake gives its policies as files of its plugin's package

Each policy is a file of the plugin's package, `policies/<name>.toml`,
beside its other additions, named `<plugin>/<name>` at the plugin's
version, where `<plugin>` is the name the policy gives its plugin. One
package holds every part of a plugin at one version
(`a-boomdrive-plugin-is-one-flake-across-the-tools`), and the set
already copies headwater's plugin whole.

- Not taken: one flake output for each policy. It splits a plugin's
  parts across outputs, where the set takes one package for each plugin.

### 8. The documentation's examples are held to the type check

`policies:test` writes each fenced TOML block of `policies/README.md` to
a scratch file and runs the type check on it, so each example a
plugin's author copies is a policy a reader takes. A copy whose plugin
example also names its gate's policy shows the test refuses one.

### 9. The case of an undefined format names format 3

Format 2 is now defined, so `policies/cases/format-2.toml` becomes
`format-3.toml`, refused naming format 3. The case of a schema that
admits another version keeps format 1's schema admitting 2, which the
type check still refuses by its file's name.

### 10. Boom takes a decision of this design

One decision claim, proposed through the proposing-claims skill with
this design as its provenance, records decisions 1 to 7 with the paths
not taken, resting on
`a-plugin-gives-policies-that-require-its-own-checks@9fb4cfc2a0cb`,
`a-policy-is-a-released-file-that-a-repository-extends@1bcc7cb6406b` and
`a-policy-names-its-format-and-every-released-format-stays-readable@5e3ae9599a1f`.
It names no key: the documentation holds them, as the person settles
them.

## Risks / Trade-offs

- [No reader takes a plugin's policy yet] → The format is defined first,
  as format 1 was; each reader is its tool's change, and until then a
  reader refuses format 2 by its version.
- [A plugin's policy can require a check that is not its own] → The
  documentation says what a plugin requires, and the policy names its
  plugin, so a reader shows whose policy required each check.
- [Two plugins add to one gate, and the gate grows] → The decision
  accepts it; the gate runs each check side by side.
- [The keys are a draft] → The tasks write the keys as the person's
  review of the draft documentation settles them.

## Migration Plan

None: no released format changes, and no policy names format 2 yet.

## Draft documentation

The section below is `policies/README.md` as its reader will read it,
with format 2's keys as drafted for the person to settle.

> # Boomdrive's policy library
>
> A policy says what each risk tier requires at each gate. This folder
> is the library Boomdrive releases: the recommended policy,
> `boomdrive/recommended`, and the format every policy is written in, a
> Boomdrive plugin's among them. timber releases the library as the
> component `policies`, each version tagged `policies-v<version>`. A
> released version never changes: a repository takes a new one only by a
> pin bump through its gate.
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
> ## A plugin's policies
>
> A Boomdrive plugin gives its policies with its other additions, at the
> plugin's one version. Each is a file of the plugin's package,
> `policies/<name>.toml`, named `<plugin>/<name>` at the plugin's
> version. A plugin's policy only adds: it requires the plugin's own
> checks, those its flake gives your repository as tasks, by their moon
> tags, at the gates of the tiers it names, and changes nothing else.
>
> ```toml
> # the acme-accessibility plugin: policies/accessibility.toml
> format = 2
> plugin = "acme-accessibility"
>
> [tier.critical.stable]
> require = ["#check-accessibility"]
> ```
>
> A repository that turns the plugin on adds its policy to its own file,
> in the same chore:
>
> ```toml
> format       = 2
> extends      = "boomdrive/recommended@0.1.0"
> adds         = ["acme-accessibility/accessibility@1.2.0"]
> default_tier = "standard"
> ```
>
> A reader takes your repository's policy in one order: the policy it
> extends, each policy that extends another replacing each gate it
> names, and your file's own gates; then each policy your file `adds`,
> whose checks join the `require` of the gate they name. So a gate that a
> policy replaces never removes a plugin's check, and a plugin changes no
> gate's `policy`, `approvers`, `approvals`, `ran_for` or `canary`. A
> plugin's policy adds no tier: each tier it names is one your policy
> gives. Two plugins that require checks at one gate both add to it.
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
> | `policy` | each but `submit`; on `flaky` with `reads = "quarantine"` | `"auto"`: moves once each required check passes; `"manual"`: waits for its approvals as well | `"auto"` |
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
> ## Format 2
>
> Format 2 holds each key of format 1 with its meaning, `format` being
> `2`, and adds two:
>
> | Key | Values | Default |
> |---|---|---|
> | `adds` | in a repository's own file, the plugins' policies it adds, each `"<plugin>/<name>@<version>"`, the exact version of the plugin's release | none |
> | `plugin` | in a plugin's policy, the plugin's name, a lower-case word: the policy only adds | none: the policy is no plugin's |
>
> A plugin's policy holds `format`, `plugin` and its tiers' gates alone.
> It names one gate or more, each one of `submit`, `bolt`, `main`,
> `beta`, `stable` and `deploy`, and each gate holds `require` alone,
> with one check or more.
>
> ## Versions of the format
>
> Each policy names its format in `format`. A new format only adds keys
> and values, so a policy keeps its meaning under the format it names.
> Boom, sluice and timber read every released format, and refuse a
> policy whose format is newer than any they know, naming its version:
> a reader that knows format 1 alone refuses a plugin's policy, and never
> reads it as a policy that replaces gates. Format N's definition is the
> JSON Schema `format/N.schema.json`.
>
> ## The library's checks
>
> The moon project `policies` checks the library. `policies:typecheck`
> reads each policy against the schema of the format it names, and
> refuses a format the library does not define, naming its version.
> `policies:lint` holds each format that the newest `policies-v*` release
> holds unchanged. `policies:format` lays out the TOML with taplo.
> `policies:test` holds the recommended policy to its table, the type
> check to each refusal under `cases/`, the lint to its cases, this page
> to each key that a schema under `format/` defines, and each example on
> this page to the type check. A plugin's author checks a policy with
> `sh policies/check-policies.sh <policy>` from this tree.
