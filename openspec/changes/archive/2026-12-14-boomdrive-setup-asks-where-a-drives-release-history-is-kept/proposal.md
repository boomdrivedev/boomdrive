# Proposal

## Why

A drive's releases are timber's, and timber keeps their history in the drive's store for timber, which can live in timber's cloud or in a timber that the person runs. `boomdrive setup` sets a drive up and never asks where that history is kept, so a person meets the choice only later, if at all, and nothing names a host with no account. The accepted decision `boomdrive-setup-asks-where-a-drives-release-history-is-kept` has setup ask at the one moment it matters, and the term `boomdrive-local` names a host with no account Boomdrive Local.

## What Changes

- `boomdrive setup` takes a new answer, `--releases cloud` or `--releases own`: where the drive's release history is kept. On a terminal it asks the decision's question, in its words, after the repositories. With no terminal, a drive's first setup without it is a usage error naming `--releases`. A later setup of a drive that setup's runner file holds takes it from the host and asks nothing.
- `--releases cloud` keeps the history in timber's cloud, `https://app.timber.dev`, under an account on any plan. Where no attachment of the host is at that address, setup opens the address for the person's sign-up or sign-in, takes the attach code that its page shows, from `--code` or a terminal, and attaches the host by `flume host attach --cloud https://app.timber.dev <code> --json`, carrying flume's answer.
- `--releases own` keeps the history in a timber that the person runs: on this host, where no `--cloud` is given, setup runs nothing for it and timber's store for the drive stays on the host; or at the address `--cloud` names, which setup attaches the host to as it does timber's cloud.
- A host that is already attached to the address runs no attach and spends no code, so setup run again changes nothing.
- Setup's answer holds `releases` and `host`. A host whose attachments name no account is called Boomdrive Local, in its words and in its JSON.
- `flume` is a program setup finds before it runs one, where the answer attaches the host. flume's refusal of the attach refuses setup with flume's words, before crew runs or the runner's file is written.
- No output of boomdrive but setup's question names a product's app address, so no other output offers a product.
- **BREAKING**: an agent that runs a drive's first setup with no terminal gives `--releases`; a run without it is refused as a usage error naming the flag.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `setup`: setup asks where a drive's release history is kept, takes `--releases`, `--cloud` and `--code`, attaches the host by flume's own command where the answer is a cloud, finds `flume` before it runs it, answers with `releases` and `host`, calls a host with no account Boomdrive Local, and holds every other output of boomdrive free of an offer.

## Impact

- `crates/boomdrive/src/setup.rs`: the answers gathered (`--releases`, `--cloud`, `--code`), the question's words, the host's attachments read through `weir_attach`, the page opened by `open`, the attach by `flume host attach`, and the answer's `releases` and `host`.
- `crates/boomdrive/src/main.rs`: setup's three new flags.
- `crates/boomdrive/tests/setup.rs` and `crates/boomdrive/tests/common/stand.rs`: stand-ins for `flume` and `open`, and every existing case given `--releases`.
- `crates/boomdrive/tests/rules.rs`: the rule that no output but setup's question names a product's app address.
- `README.md`: the setup section.
- Claims relied on: `boomdrive-setup-asks-where-a-drives-release-history-is-kept`, `boomdrive-local`, `a-host-has-no-runner` (flume host attach attaches a host), `a-hosts-attachment-lies-in-flumes-configuration-folder`, `a-hosts-attachment-is-host-toml-alone`, `flume-host-attach-writes-only-host-toml`, `an-enrollment-checks-the-host-before-it-sends-the-token`, `a-tools-file-is-written-only-by-its-own-module-by-hand-or-by-a-local-layer`, `an-account-on-a-timber-plan-alone-syncs-timbers-store-alone`, `a-local-trust-domain-is-made-by-timber-init-and-joins-by-a-mapping-both-sign`, `a-store-syncs-only-through-boomdrive-cloud`.
