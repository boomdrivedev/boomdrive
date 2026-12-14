# Proposal

## Why

`boomdrive setup` takes where a drive's release history is kept as `--releases cloud` or `--releases own`. The person read `own` as jargon (the user, 2026-12-14, on `--releases cloud or --releases own`: "\"Own\" is jargon. This should be something like \"self-hosted\" or \"local.\""). The choice covers a timber on this machine and a timber that the person hosts at another address, as the question's words say, `2. Your own timber: on this machine, or one you host`. `local` names only the first, so the flag says `self-hosted`, the word the person used for the same choice when they accepted `boomdrive-setup-asks-where-a-drives-release-history-is-kept` ("This path is going to allow any of the timber tiers, obviously, including self-hosted.").

## What Changes

- `--releases` takes `cloud` or `self-hosted`. `--releases own` is a usage error, which names `cloud` and `self-hosted`. No release of the set holds `--releases`, so no host gives `own`.
- Setup's answer names the choice `self_hosted_timber` in `releases.kept`, beside `timber_cloud`, and its words say `releases: self-hosted timber, on this host`, or `releases: self-hosted timber at <address>` for one the person hosts.
- The help of `--releases` and `--cloud`, setup's refusals and the terminal's refusal of an answer that is neither choice name `self-hosted`.
- The terminal's question keeps the words of `boomdrive-setup-asks-where-a-drives-release-history-is-kept`, and `2` reads as `self-hosted`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `setup`: `--releases` takes `self-hosted` for a timber that the person runs, and the answer's `releases.kept` names it `self_hosted_timber`.

## Impact

- `crates/boomdrive/src/setup.rs`: the flag's value, `Whose::SelfHosted`, the answer's `kept`, setup's words, its refusals and their tests.
- `crates/boomdrive/src/main.rs`: the help of `--releases` and `--cloud`.
- `crates/boomdrive/tests/setup.rs`: every case given `--releases self-hosted`, and `self_hosted_timber` in the answers.
- `README.md`: the setup section.
- Claims relied on: `boomdrive-setup-asks-where-a-drives-release-history-is-kept`, whose words the question keeps, and whose proposed version `1251bc733830` names the flag's two values.
