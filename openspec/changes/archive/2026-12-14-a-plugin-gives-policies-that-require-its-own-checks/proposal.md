# Proposal

## Why

A Boomdrive plugin adds checks at the boundaries between a drive's
steps, and a check that no gate requires protects nothing. The accepted
decision `a-plugin-gives-policies-that-require-its-own-checks@9fb4cfc2a0cb`
has a plugin's flake give policies, at the plugin's version, that
require its own checks at the gates of the tiers it names, and only add;
a repository's policy file extends one policy and adds the policies of
its plugins
(`a-policy-is-a-released-file-that-a-repository-extends@1bcc7cb6406b`).
Format 1 of the policy library has no way to write either: a policy
that names a gate replaces it whole, and a repository's file names no
policy beside the one it extends. Boomdrive defines the format, so it
gives the keys, the check that holds a plugin's policy to only adding,
and the documentation a plugin's author writes from.

## What Changes

- Format 2 of the policy format, `policies/format/2.schema.json`, which
  holds each key of format 1 with its meaning and adds two: a plugin's
  policy names its plugin, which makes it a policy that only adds; and a
  repository's own file names the plugins' policies it adds, each by its
  name and the exact version of its plugin. Format 1 stays as it is, so
  a reader that knows only format 1 refuses a plugin's policy, naming
  its format, and never reads it as a base.
- A plugin's policy holds its plugin's name and its tiers' gates alone,
  and each gate it names holds one or more required checks and no other
  key. The type check refuses a plugin's policy that extends a policy,
  gives a default tier or paths, adds plugins' policies, names a gate's
  policy, approvers, approvals, time on beta or one installation first,
  names the flaky gate, names no gate, or names a gate that requires no
  check.
- `policies/README.md` documents format 2: its two keys, where a plugin's
  flake gives its policies and the name each takes, and how a reader
  takes a plugin's policy, its checks joining the gate's after every
  policy that replaces a gate, so nothing a plugin adds is removed.
- The library's tests hold the type check to each refusal of a plugin's
  policy, to a plugin's policy and a repository's file that adds one,
  each passing, and to the recommended policy read under format 2
  meaning what it means under format 1. The case of a format the library
  does not define names format 3.
- Boom: one decision claim, proposed with this design as its provenance,
  records the design's decisions, naming no key.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `policy-library`: format 2, a plugin's policy that only adds and a
  repository's file that adds plugins' policies, the type check's
  refusals of a plugin's policy that does more than add, format 2's
  documentation, and the case of an undefined format moved to format 3.

## Impact

- New: `policies/format/2.schema.json`, and cases under
  `policies/cases/` for a plugin's policy and a repository's file of
  format 2.
- Changed: `policies/README.md`, `policies/test-policies.sh` and the
  case `policies/cases/format-2.toml`, now `format-3.toml`.
- Unchanged: format 1's schema, the recommended policy, the type check
  and the lint, the library's moon tasks and the merge gate.
- Boom: one decision claim, proposed by an apply task.
- Not in this change: how boom, sluice and timber find a plugin's policy
  by its name and version and add it to a repository's gates; a
  plugin's own flake and its setup skill, which write the policy and the
  chore that adds it; and any plugin's policy, since no plugin the set
  carries gives one yet.
