# Verify: the-recommended-policy-is-released-from-boomdrive

Verified on `change/the-recommended-policy-is-released-from-boomdrive`
at `b2e6895e`, cut from `bolt/the-recommended-test-policy-is-released`,
on 2026-12-14.

## The checks

`sluice exec bolt/the-recommended-test-policy-is-released`, run once with
no command, passed: 31 tasks, their results recorded under their keys for
`b2e6895`. Among them `policies:typecheck`, which sluice ran again since
its replay had no recorded result, the crates' lint and type checks,
`boomdrive:count` (20 of 20 passed), `root:format`, `site:check` and
`site-address:typecheck`.

## OpenSpec

- `openspec instructions apply --change the-recommended-policy-is-released-from-boomdrive --json`:
  `state` is `all_done`, all 17 tasks done.
- `openspec validate the-recommended-policy-is-released-from-boomdrive --strict`:
  the change is valid.

## The specs against the work

### policy-library

- **The library is a moon project of its own.** `.moon/workspace.yml`
  lists `policies: 'policies'`. `policies/moon.yml` gives `format`
  (`taplo fmt --check`), `lint` (`sh policies/check-formats.sh`,
  `cache: false`) and `typecheck` (`sh policies/check-policies.sh`)
  tagged `check-fast` and `check-static`, and `test`
  (`sh policies/test-policies.sh`) tagged `check-fast` alone. Each cached
  task names `/devenv.nix`, `/devenv.lock` and `/.prototools`.
  `crates/boomdrive/tests/rules.rs`, in
  `the_policy_library_is_a_moon_project_of_its_own`, holds all of this.
- **Three risk tiers, and each tier's requirement.**
  `policies/recommended.toml` names format 1, the tiers `low`, `standard`
  and `critical` alone, each with all seven gates, and no `extends` and
  no `approvers`. `test-policies.sh` reads it as JSON and compares each
  gate, with format 1's defaults filled in, against the table of the
  low, standard and critical scenarios. A copy with no
  `[tier.critical.deploy]` fails, naming `critical` and `deploy`.
- **Each policy names the version of its format, and an undefined format
  is refused.** `check-policies.sh` reads `format` with `taplo get`. It
  fails naming the file where there is none, and the file and the
  version where `policies/format/<version>.schema.json` is missing. It
  reads no other schema in that schema's place. The cases `no-format` and
  `format-2` hold both refusals.
- **Each policy is read against the schema of its format.**
  `policies/format/1.schema.json` requires `format` as the const `1`,
  refuses each key that it does not define, and holds the seven gates
  with only their own keys. It requires `#<tag>`, `@<name>`, `auto` or
  `manual`, and `approvals` from 1 on a `manual` gate alone. The cases
  `unknown-gate` (`nightly`), `policy-sometimes`, `check-without-hash`
  (`check-unit`), `approver-not-a-team` (`ada`) and
  `approvals-on-an-auto-gate` are each refused naming their file and
  their words. `approvals-above-approvers` (`@release-managers`,
  `approvals = 2`) passes. A scratch copy whose `1.schema.json` admits
  format 2 is refused, naming `1.schema.json`.
- **A released format never changes.** `check-formats.sh` takes the
  newest `policies-v*` tag by version. It compares each schema of that
  tag as `jq -S` values, and fails naming the schema and the tag where
  one changed or is gone. It passes with no tag. The scratch repository
  cases cover each scenario: a changed schema, a removed schema, a new
  format, and no tag. A schema laid out again also passes.
- **The format's documentation names each key.** `policies/README.md`
  documents format 1's keys, values, defaults and an example. The test
  holds each key that each schema defines to an inline code span or a
  fenced line, and fails on a copy with no `canary`, naming
  `canary of format 1`.

### releases

- **The policy library is a component of timber's policy.**
  `.config/timber.toml` declares `[[component]] policies` over
  `policies/**`, with the prefix `policies-v`, the output
  `recommended.toml` by `file`, and
  `[build.outputs."recommended.toml"]` naming
  `policies:release-recommended`. `nix/tests/publish.nix` holds each
  point, and refuses the library under the prefix `v`.
- **The library's release carries the recommended policy as it is.**
  `release-recommended` copies `policies/recommended.toml` to
  `dist/recommended.toml`, with those as its one input and its one
  output, and carries no layer's tag. `publish.nix` holds this.
- **A library version's notes hold the groups alone**, and **the two
  modified notes requirements.** `cliff.toml` gives `Moving a host` and
  `Tools` only where `version` does not open `policies-v`.
  `check-releases.sh` renders `feat(policies): a gate` under
  `--tag policies-v0.2.0`, headed `policies-v0.2.0`, with
  `**policies**: A gate` under Features as its one section. The flake's
  cases are unchanged and keep both sections.
- **The flake is one component.** `publish.nix` accepts `flake` and
  `policies` alone, and names `runner` for a third.
- **The component's paths.** `check-component.sh` holds each tracked
  file to exactly one of the flake's paths, the library's and
  `exclude_paths`, and names each file that none or two or more hold.
  `check-releases.sh` adds the planted breaks `policies/**` in the
  flake's paths and no component `policies`, each refused naming
  `policies/`.
- **Main's publish job, and the cache.** The step `publish` takes each
  version with
  `select(.component == $component) | .value.version`. That matches
  timber's `publish --json`, which sets `component` on each entry of
  `value.components` (`timber-core`'s `publish.rs`). The step runs
  `timber follow --component flake "$flake"`, then
  `timber follow --component policies "$policies"`, each only where that
  version was named. It writes `tag=v$flake` for a flake release alone.
  `publish.nix` holds the order and the selection by name, and refuses a
  follow that names no `--component`.

### merge-gate

- **The static tasks.** `the_static_checks_are_each_projects_format_lint_and_type_check`
  names `policies:format`, `policies:lint` and `policies:typecheck`, and
  `policies:test` is tagged `check-fast` alone.

### The repository's words and Boom

- `CLAUDE.md` and `README.md` each name `policies-v<version>`, the
  project `policies` and its checks among `check-static`'s.
- `boomdrive-releases-the-policy-library-as-a-timber-component-of-its-own`
  is proposed (`86501989b349`). It rests on the three claims that task
  5.2 names, and names no format key.
- `a-manual-gate-asks-for-a-number-of-approvals-one-unless-set` has its
  newest version proposed (`434761fd7290`, which amends `882eb460356b`).
  Its tool refuses no number of approvals above the number of approvers,
  from the person's ruling of 2026-12-14.

## Outside the change's tasks

`crates/boomdrive/tests/rules.rs` now names `boomdrive-versions` in the
crates' dependencies. Commit `1aa65217` says why: the crate was added
without a line in that test. It changes no requirement.

## Verdict

The checks pass, OpenSpec reports every task done and the change valid,
and the work meets each requirement and scenario of the three delta
specs. The change is ready to archive.
