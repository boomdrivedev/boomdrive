# Verification

Read at `1fadd61ec` against `bolt/boomdrive-next` at `244256388`. **The work meets the change, judged by reading. Tests not run: they run on the Mac Studio on the bolt's newest head.**

## The checks

`sluice exec bolt/boomdrive-next` was started once on `1fadd61ec` and ended by its process ID while it still waited for room on the host, by the word of boomdrive-ops that no tests run on this computer. No check of it ran, so it is no pass of the gate. It was not started again.

Owed, on the Mac Studio, on the bolt's newest head: the whole gate. Of what this change touches:

- `aws-codebuild`'s `format`, `lint`, `typecheck`, `templates`, `security` and `test`
- `nix:test`, which holds the three components, the signers and the output tasks
- `boomdrive:format`, `boomdrive:lint` and `boomdrive:test`, which hold `tests/rules.rs`
- `root:releases`, `root:component`, `root:format`, `root:commits` and `root:openspec`

The ticks of the tasks stand for work that is written. This stage saw no run of the checks that they name, but for the OpenSpec commands below.

## OpenSpec

- `openspec instructions apply --json`: state `all_done`, 31 of 31 tasks.
- `openspec validate --strict`: the change is valid.
- `openspec archive` in a scratch copy of `openspec/` succeeded: 37 requirements added, 10 modified, 3 renamed. The specs that it wrote keep each scenario that the bolt's had.

## The requirements, read against the work

- `aws-codebuild-pool`: `pool.yaml`, `run-machine.yaml`, the recipe and `prove.ts` say what each requirement says, and each scenario has its test or its task. `pool.yaml` has 51,028 bytes, under the 51,200 that its test allows. `README.md` asks for all twelve points in each account before a pool's first use there, as the design does.
- `merge-gate`: both branches require the three layers, the flake's lists and the site's file. The four tasks of the flake and the template stand as comments in both, under one reason, and in `[place]` and `systems_for` beside `site:archive`. The rules test holds all four or none, the same on each branch, and refuses one alone.
- `releases`: `.config/timber.toml` declares `flake`, `aws-codebuild` and `site`, and its signer `forge` and its `[acceptance]` name the five output tasks. `cliff.toml` leaves `templates/` out and gives the flake's two last sections to versions tagged `v*` alone. `check-releases.sh` and `nix/tests/publish.nix` have a case for each new scenario.

Nothing here ran in AWS, as the change's design says.
