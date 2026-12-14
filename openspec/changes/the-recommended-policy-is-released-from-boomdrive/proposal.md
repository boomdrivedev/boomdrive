# Proposal

## Why

The family's test and release policy starts from one released library:
the recommended policy, whose three risk tiers say what each requires
at each gate, which a team uses as it is or extends
(`the-recommended-policy-gives-three-risk-tiers@8468a35d85ba`;
`a-policy-is-a-released-file-that-a-repository-extends@1bcc7cb6406b`).
Boom, sluice and timber can read no policy until one is released, in a
format that names its version and never changes once released
(`a-policy-names-its-format-and-every-released-format-stays-readable@5e3ae9599a1f`).
Boomdrive is where the family's distribution is released from, so it
releases the library.

## What Changes

- A new folder, `policies/`, is the policy library: the recommended
  policy, `policies/recommended.toml`, with the tiers `low`, `standard`
  and `critical`, each naming what it requires at each gate, as the
  accepted decision's table gives it.
- The policy format's first version, format 1: its definition as one
  JSON Schema, `policies/format/1.schema.json`, and its documentation,
  `policies/README.md`. Each policy names the version of its format. A
  later format only adds, in a schema of its own beside the earlier ones.
- `policies/` is a moon project of its own, `policies`, with one task
  for each check: its TOML's format; a lint that fails where a format
  that a release of the library holds has changed or gone; a type check
  that reads each policy against the schema of the format it names and
  refuses a format the folder does not define, naming it; and tests of
  the recommended policy's table and of each refusal. Its format, lint
  and type check join the gate's static tasks.
- timber's policy, `.config/timber.toml`, declares a second component,
  `policies`, over `policies/**`, with the tag prefix `policies-v` and
  the one output `recommended.toml`, a file that the moon task
  `policies:release-recommended` makes. Each landing that changes the
  library is a version of the library alone.
- The flake's paths, the library's paths and the site's, which
  `cliff.toml` leaves out, hold every tracked file, each file in exactly
  one; `root:component` fails naming a file in none or in two.
- The notes' template renders a library version's notes as git-cliff's
  groups alone: the sections `Moving a host` and `Tools` are the flake's.
- The workflow `publish` follows each component that a publish names,
  by `timber follow --component`, and gives the cache the flake's tag
  alone.
- The keys and values of format 1 are those the person settled on the
  draft documentation that `design.md` holds
  (`a-settings-names-are-settled-on-its-draft-documentation@0a38fb85ae53`),
  among them a manual gate's number of approvals
  (`a-manual-gate-asks-for-a-number-of-approvals-one-unless-set@882eb460356b`).

## Capabilities

### New Capabilities

- `policy-library`: the released policy library: the recommended
  policy's tiers and what each requires at each gate, the format each
  policy names, the checks that hold each policy to its format and each
  released format unchanged, and the library's release as a timber
  component.

### Modified Capabilities

- `releases`: timber's policy declares the library beside the flake;
  the components' paths and the site's hold every tracked file, each in
  one; a library version's notes hold the groups alone; the publish job
  follows each component and caches the flake's release alone.
- `merge-gate`: the static tasks gain the library's format, lint and
  type check.

## Impact

- New: `policies/` (the recommended policy, format 1's schema and
  documentation, the project's `moon.yml`, its scripts and its cases).
- Changed: `.config/timber.toml`, `cliff.toml`, `check-component.sh`,
  `check-releases.sh`, `.github/workflows/publish.yml`,
  `.moon/workspace.yml`, `devenv.nix` (taplo, pinned),
  `nix/tests/publish.nix`, `crates/boomdrive/tests/rules.rs`,
  `CLAUDE.md` and `README.md`.
- Boom: one decision claim, proposed with this design as its provenance,
  records the design's decisions and names no key; and a new version of
  `a-manual-gate-asks-for-a-number-of-approvals-one-unless-set`, from the
  person's ruling, refuses no number above the approvers a gate names.
- Not in this change: how boom, sluice and timber find a released policy
  by its name and version, read it and merge a policy over the one it
  extends; a repository's own policy file; and a plugin's policies. Each
  is its tool's work, reading the format this change releases.
