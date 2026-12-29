# Verification

Read at `29dd1742f` against `bolt/boomdrive-next` at `e367597a8`. **The work meets the change, judged by reading. Tests not run: they run on the Mac Studio on the bolt's newest head.**

## The checks

`sluice exec bolt/boomdrive-next` was started once on `29dd1742f` and ended by its process ID while it still waited for room on the host, by the word of boomdrive-ops that no tests run on this computer. No check of it ran, so it is no pass of the gate. It was not started again.

Owed, on the Mac Studio, on the bolt's newest head: the whole gate. Of what this change touches:

- `aws-codebuild`'s `format`, `lint`, `typecheck`, `templates`, `security` and `test`. `test/names.test.ts` and `test/prove.test.ts` have not run since they were last changed, and `pool.yaml` has passed neither cfn-lint nor cfn-nag since its pattern changed
- `nix:test`, which holds the component, the signers and the two output tasks
- `boomdrive:format`, `boomdrive:lint` and `boomdrive:test`, which hold `tests/rules.rs`
- `root:releases`, `root:component`, `root:format`, `root:commits` and `root:openspec`

## OpenSpec

- `openspec instructions apply --json`: state `all_done`, 30 of 30 tasks. The ticks of 4.12 and 6.5 stand for work that is written, with their test runs owed above.
- `openspec validate --strict`: the change is valid.

## The registry's path and the failure in the middle

- `RegistryRoot` takes one of `.`, `_` and `__` or a run of `-` between two words, with no dot in the first part. Its pattern was compared with the one that ECR documents, on every text of 1 to 7 of the characters `a`, `.`, `_`, `-` and `/`: it takes none that ECR refuses. Each path of the two scenarios answers as they say. This was Python's reading of the two patterns, and not a run of the project's test.
- The case of a failure in the middle picks point 7's build by `upload first`. Those words stand in point 7's tries alone, and not in the prelude that every build gets, so by the text points 4 and 8 go on and read shown.

## The requirements, read against the work

- `aws-codebuild-pool`: the templates, the recipe and `prove.ts` say what each requirement says, and each scenario has its test or its task. `pool.yaml` has 51,028 bytes, under the 51,200 that its test allows.
- `merge-gate`: the two branches require the four layers and lists. The four file tasks stand as comments in both, and in `[place]` and `systems_for`. The rules test holds all four or none, the same on each branch, and refuses one alone.
- `releases`: `.config/timber.toml`, `cliff.toml`, `check-releases.sh` and `nix/tests/publish.nix` say what the requirements say, and each new scenario has its case.

Nothing here ran in AWS, as the change's design says.
