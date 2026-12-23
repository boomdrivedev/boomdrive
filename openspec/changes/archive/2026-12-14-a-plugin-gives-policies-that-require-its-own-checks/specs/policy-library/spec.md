# Spec Delta

## ADDED Requirements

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

## MODIFIED Requirements

### Requirement: A format the library does not define is refused, naming its version

`policies:typecheck` SHALL fail for a policy that names a format whose schema `policies/format/` does not hold, naming the file and the version it names, and SHALL read no other schema in its place.

#### Scenario: A newer format

- **WHEN** `policies:test` runs the type check on a case policy that names format 3, which `policies/format/` does not define
- **THEN** the type check fails, naming the case's file and the version 3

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
