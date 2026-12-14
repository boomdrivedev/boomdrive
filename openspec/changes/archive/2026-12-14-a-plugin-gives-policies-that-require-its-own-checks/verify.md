# Verify

The verify stage of `a-plugin-gives-policies-that-require-its-own-checks`,
on `change/a-plugin-gives-policies-that-require-its-own-checks` at
`2502fb99`, cut from `bolt/the-recommended-test-policy-is-released`.

Verdict: the checks pass and the work holds. The change is ready to
archive.

## The checks

`sluice exec bolt/the-recommended-test-policy-is-released`, run once with
no command, ran the checks the branch's changes affect since `aeca21c`:

| Task | Outcome |
|---|---|
| `policies:format` | passed |
| `policies:lint` | passed: no format is released yet, the repository has no `policies-v*` tag |
| `policies:typecheck` | passed |
| `root:format` | passed: 846 files, 0 changed |

sluice recorded the 4 results under their keys for `2502fb9`.

## OpenSpec

- `openspec instructions apply --change a-plugin-gives-policies-that-require-its-own-checks --json`:
  state `all_done`, each of the 8 tasks done.
- `openspec validate a-plugin-gives-policies-that-require-its-own-checks --strict`:
  `Change 'a-plugin-gives-policies-that-require-its-own-checks' is valid`.

## Tasks

| Task | Work |
|---|---|
| 1.1 | `policies/cases/format-2.toml` is now `format-3.toml`, naming `format = 3` and `# refused: names format 3`. |
| 1.2 | `policies/README.md` has the intro naming a plugin's policies, "A plugin's policies" with its two examples and the reader's order, "Format 2" with its key table and what a plugin's policy holds, the format 1 reader's refusal in "Versions of the format", and the examples and a plugin author's command in "The library's checks". Format 1's sections are unchanged. |
| 1.3 | `policies/format/2.schema.json` is format 1's schema with `format` the const `2`, its title and description naming format 2, and `adds` (one reference or more, unique, `extends`' pattern) and `plugin` (`^[a-z0-9][a-z0-9-]*$`) added. Where `plugin` is given, `propertyNames` holds the policy to `format`, `plugin` and `tier`, `tier` is required with one tier or more, each tier one gate or more of `submit`, `bolt`, `main`, `beta`, `stable` and `deploy`, and each gate `require` alone, required, with one check or more. `1.schema.json` is unchanged. |
| 2.1 | 11 cases under `policies/cases/plugin-*.toml`, 2 passing and 9 refused, each with its first comment; `test-policies.sh`'s header names them with `a-plugin-gives-policies-that-require-its-own-checks`. |
| 2.2 | `test-policies.sh` writes a scratch copy of `recommended.toml` with `format = 2`, holds it to the type check and to `departures`. |
| 3.1 | `test-policies.sh` writes each fenced TOML block of `README.md` to a scratch file and type-checks it, requires a plugin's and an `adds` example of format 2 among them, and refuses a copy whose plugin's example names `policy = "manual"`, naming `README.md` and `policy`. |
| 3.2 | `test-policies.sh` refuses a copy of `README.md` with each line naming `adds` gone, naming `adds of format 2`, beside the copy with no `canary`, naming `canary of format 1`. |
| 4.1 | `boom show a-plugins-policy-names-its-plugin-and-only-requires-its-checks` answers it a decision, newest `8e340598bd2d` proposed, no version accepted, resting on the three claims the task names, its sources and its outcome naming no key. |

## Requirements and scenarios

Each case was read against its scenario, and the type check,
`sh policies/check-policies.sh <file>`, was run on each case this change
writes, each fenced TOML block of `README.md` and the format 2 copy of
the recommended policy, one file at a time. `policies:test`, which is in
no gate, was not run.

### Format 2 holds format 1's keys and adds a plugin's

- The recommended policy under format 2: the type check passes the copy;
  `test-policies.sh` holds it to the same table with `departures`.
- A plugin's key under format 1: `plugin-in-format-1.toml` is refused by
  format 1's schema, `Additional properties are not allowed ('plugin' was unexpected)`.

### A repository's own file adds plugins' policies by name and version

- A repository's file that adds a plugin's policy: `plugin-added.toml`
  passes.
- An added policy with no version: `plugin-added-without-version.toml`
  is refused, `"acme-accessibility/accessibility" does not match …`.

### A plugin's policy only adds

- A plugin's policy: `plugin-policy.toml` passes.
- That extends a policy: `plugin-extends.toml` is refused,
  `"extends" is not one of ["format","plugin","tier"]`.
- That adds plugins' policies: `plugin-adds.toml` is refused,
  `"adds" is not one of ["format","plugin","tier"]`.
- A gate that names its policy: `plugin-gate-policy.toml` is refused,
  `Additional properties are not allowed ('policy' was unexpected)`.
- For a flaky test: `plugin-flaky-gate.toml` is refused,
  `Additional properties are not allowed ('flaky' was unexpected)`.

### A plugin's policy requires a check at each gate it names

- Names no gate: `plugin-no-tier.toml` is refused,
  `"tier" is a required property`.
- A gate with no required check: `plugin-gate-no-require.toml` is
  refused, `"require" is a required property`.
- A gate whose required checks are none: `plugin-gate-requires-none.toml`
  is refused, `[] has less than 1 item`.

### Each example of the documentation is a policy the type check passes

- The documentation's examples: each of the 4 fenced TOML blocks passes,
  among them the plugin's policy of format 2 (line 69) and the
  repository's file of format 2 that adds it (line 81).
- An example that does more than add: `test-policies.sh` inserts
  `policy = "manual"` after the `require` line of the block naming its
  plugin, and requires the refusal to name `README.md` and `'policy'`.

### A format the library does not define is refused, naming its version

- A newer format: `format-3.toml` is refused,
  `names format 3, which policies/format does not define`.

### The format's documentation names each key

- The documentation: `README.md` names `adds` and `plugin` as code, in
  the Format 2 table, beside format 1's keys.
- A key left out: unchanged, the copy with no `canary` names
  `canary of format 1`.
- A key of format 2 left out: the copy with each line naming `adds` gone
  names `adds of format 2`.

## Impact

The proposal's unchanged files hold: the branch does not touch
`policies/format/1.schema.json`, `policies/recommended.toml`,
`policies/check-policies.sh`, `policies/check-formats.sh`,
`policies/moon.yml` or `.config/sluice.toml`.
