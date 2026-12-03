# Proposal

## Why

The user's word on 2026-12-03, through afterthought-design and boomdrive-design's ruling: no test runs in any gate of any boomdrive kit ("We still want Crew, Flume, and Sluice running but we do not want the slow tests running anywhere"). Each kit tags exactly its format, lint and typecheck tasks with the moon tag `check-static`, the same name in every kit, and every branch policy in its `.config/sluice.toml` requires `"#check-static"` alone, for the projects a candidate affects. No test task, no cargo, nix or site build, and no `check-fast`, `check-tools`, `check-e2e` or `check-full` is in any gate. A flake evaluation stays only where it builds nothing. The tasks themselves stay, for agents and people to run by hand.

boomdrive's policy requires `"#check-fast"` of `main` and of every bolt, which runs every crate's tests, the flake's evaluated tests, the release's and the install's tests, the protocol check against boomdrive-cloud's `main`, and the site's build and tests on every candidate.

## What Changes

- **Each format, lint and type check carries the tag `check-static`** beside `check-fast`: `format`, `lint` and `typecheck` of `boomdrive`, `boomdrive-control`, `boomdrive-crew` and `boomdrive-hosted`; `nix:format`, `nix:lint` and `nix:typecheck`; `root:format` and `root:workflow`; `site:check` and `site:workflow`; and `models:typecheck`. Twenty tasks.
- **`bolt/*` and `main` each require `"#check-static"` alone** in `.config/sluice.toml`. Their signer, trust, parallelism, batching, `flaky`, timeout and remote stay as they are.
- **The layers stay.** Every task keeps its layer's tag, `check-fast`, for agents and people to run by hand.
- **The rules tests pin it.** `crates/boomdrive/tests/rules.rs` holds every branch of the policy to `#check-static` alone and the tasks tagged `check-static` to the twenty, and `boomdrive:test` takes the files those tests read.
- The comments of `.config/sluice.toml` and `.moon/workspace.yml`, CLAUDE.md's table of layers, README's **Rules and checks**, `site/CLAUDE.md` and the content brief say that the gate requires `check-static` alone and runs no test. `openspec/config.yaml`'s context and its rules for a task's check and a new crate's tasks say the same.
- The specs that say the gate runs a test or a check outside `check-static` say instead that the task runs it.

## Capabilities

### New Capabilities

- `merge-gate`: which tasks each branch of boomdrive's `.config/sluice.toml` requires, and which tasks carry `check-static`, the site's `check` and `workflow` among them.

### Modified Capabilities

- `releases`: `root:commits` and `root:versions` are the tree's checks, no longer the gate's.
- `runner-protocol`: `boomdrive-hosted:cloud-protocol` refuses a runner that offers a version the cloud's main does not speak, run by hand, and no gate requires it.
- `service-modules`: `nix:mac-sh` reads every script a Mac runs by its `/bin/sh`, run by hand.
- `family-packages`: the runner's tests, not the gate, run the set's own Flume and sluice.
- `quick-start`: the landing step's test runs no multiplexer, without naming the gate.

## Impact

- `.config/sluice.toml`, `.moon/workspace.yml`, `moon.yml` and each project's `moon.yml`.
- `crates/boomdrive/tests/rules.rs`.
- `CLAUDE.md`, `README.md`, `site/CLAUDE.md`, `site/docs/content-brief.md` and `openspec/config.yaml`.
- Boom: the claims this change departs from, named in the design, need new versions; those are design's to propose.
- No code of the runner's, no module, package or workflow changes.
