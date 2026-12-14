# Boomdrive's policy library

A policy says what each risk tier requires at each gate. This folder
is the library Boomdrive releases: the recommended policy,
`boomdrive/recommended`, and the format every policy is written in.
timber releases the library as the component `policies`, each version
tagged `policies-v<version>`. A released version never changes: a
repository takes a new one only by a pin bump through its gate.

## The recommended policy

| Gate | `low` | `standard` | `critical` |
|---|---|---|---|
| `submit`: the agent's checks before it submits | `#check-static`, `#check-unit` | `#check-static`, `#check-unit`, `#check-subcutaneous` | the same |
| `bolt`: a merge into a bolt | `#check-static` | `#check-static`, `#check-unit`, `#check-subcutaneous` | and `#check-contract` |
| `main`: a merge onto main | `#check-static` | the same | and `#check-contract`, `#check-e2e` |
| `beta` | `auto` | `auto` | `auto` |
| `stable` | `auto` | `auto`, once `#check-contract` and `#check-e2e` pass | `manual`, once `#check-ui` passes and beta ran the version for `2d` with nothing sent back |
| `deploy` | `auto` | `auto` | `auto`, one installation first, `#check-smoke` on each |
| `flaky`: a flaky test | reads as a pass | quarantined, `auto` | quarantined, `manual` |

`low` is for a site, documents or a prototype; `standard` for most
code; `critical` for the code that keeps money, data, security or
signing. No gate names approvers, so each person who may approve in
your drive approves a `manual` gate; a policy of your own names your
teams.

## Your own policy

A team's policy extends the recommended one and replaces the gates it
names:

```toml
# acme/policies: regulated.toml
format  = 1
extends = "boomdrive/recommended@0.1.0"

[tier.standard.stable]
require   = ["#check-contract", "#check-e2e"]
policy    = "manual"
approvers = ["@release-managers"]
approvals = 2
```

A repository's own file extends one policy and gives its paths their
tiers:

```toml
format       = 1
extends      = "boomdrive/recommended@0.1.0"
default_tier = "standard"

[[paths]]
match = ["crates/payments/**"]
tier  = "critical"
```

## Format 1

| Key | Values | Default |
|---|---|---|
| `format` | the format's version, `1` | required |
| `extends` | the one policy this one extends, `"<owner>/<name>@<version>"`, the exact version of its release | none: the policy is a base |
| `default_tier` | in a repository's own file, the tier of each path that no `[[paths]]` names | none |
| `[[paths]]` | `match`, a list of globs over the repository's paths, `**` for any depth; `tier`, the tier they take | none |
| `[tier.<tier>.<gate>]` | one gate of one tier; `<tier>` a lower-case word, `<gate>` one of `submit`, `bolt`, `main`, `beta`, `stable`, `deploy`, `flaky` | none |

Each gate's keys:

| Key | Gates | Values | Default |
|---|---|---|---|
| `require` | each but `flaky` | the checks the gate requires, each a moon tag written `#<tag>` | `[]` |
| `policy` | each but `submit`; on `flaky` with `reads = "quarantine"` | `"auto"`: moves once each required check passes; `"manual"`: waits for its approvals as well | `"auto"` |
| `approvers` | where `policy` is | teams of your account, each `"@<name>"` | none: each person who may approve in the drive |
| `approvals` | where `policy` is `"manual"` | how many approvals of the version the gate waits for, one from each person: a whole number from `1` | `1` |
| `ran_for` | `stable` | how long beta ran the version with no failed deploy and no move back: a whole number and `m`, `h` or `d`, such as `"2d"` | none |
| `canary` | `deploy` | `true`: one installation takes the version first, and the rest after it | `false` |
| `reads` | `flaky` | `"pass"`: a test that failed and then passed reads as a pass, and is reported; `"quarantine"`: it is quarantined through the gate | `"quarantine"` |

A policy that extends another replaces each gate of a tier that it
names, whole, and keeps the rest. It may add a tier, and never removes
one.

## Versions of the format

Each policy names its format in `format`. A new format only adds keys
and values, so a policy keeps its meaning under the format it names.
Boom, sluice and timber read every released format, and refuse a
policy whose format is newer than any they know, naming its version.
Format N's definition is the JSON Schema `format/N.schema.json`.

## The library's checks

The moon project `policies` checks the library. `policies:typecheck`
reads each policy against the schema of the format it names, and
refuses a format the library does not define, naming its version.
`policies:lint` holds each format that the newest `policies-v*` release
holds unchanged. `policies:format` lays out the TOML with taplo.
`policies:test` holds the recommended policy to its table, the type
check to each refusal under `cases/`, the lint to its cases, and this
page to each key that a schema under `format/` defines.
