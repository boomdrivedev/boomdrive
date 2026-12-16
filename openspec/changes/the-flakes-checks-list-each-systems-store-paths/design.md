# Design

## Context

See proposal.md for why. What shapes the approach:

- `nix:typecheck` and `nix:test` evaluate the flake through `nix/inputs.nix` against a dummy store whose store directory is `/boomdrive-check/store`, with a `self` that names no commit. Their paths are not the paths that `/nix/store` holds, and their runner names no commit.
- `nix:release-versions` already evaluates the flake through Nix's own flake evaluation, `nix eval --raw .#lib.versionsJson`, with Nix's caches in a scratch folder. Under sluice's sandbox on deneb that evaluation works: `[executor] network = true`, and the flake's inputs are in the store, where the devenv shell fetched them. Evaluating every package's `outPath` for the three systems took about 23 seconds in one `sluice exec main` run, and built nothing.
- The runner's package gives its build `BOOMDRIVE_REVISION`, the flake's `self.rev` (`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`). So the runner's store path changes with each commit, even where the tree is the same.
- sluice counts a result from an earlier run only through a trusted pass for the task's key (`a-replay-counts-only-through-a-trusted-pass-for-its-key`), and moon's key holds no commit unless the task names one. A unit's agent runs what the bolt's gate requires before it submits (`a-check-runs-at-the-gates-that-require-it`). That run is at the unit's own commit, which holds the same files as the candidate.
- sluice 0.133, which deneb runs, refuses a policy that holds a table that sluice does not know. Only sluice's bolt `sluice-runs-a-pool-by-its-own-action` reads `[place]` (`a-policy-lists-where-a-check-may-run`).
- A publish of a landing with verdicts refuses an output that a verdict names when the store lacks its entry (`a-publish-with-verdicts-asks-the-build-seam-for-nothing`, `a-publish-runs-no-build-tool`). `publish.yml` publishes the flake today, and no push writes the lists' entries.

## Goals / Non-Goals

**Goals:**

- Every landing that changes what the lists read is held to a flake that evaluates every package on each of its three systems, by Nix's own evaluation at the checkout.
- Each list names the paths of the commit that its run evaluated, and no run's list carries another commit's paths.

**Non-Goals:**

- The lists are no output of timber's policy, no release command writes them, and nothing pushes their entries. The cache bolt declares them as the flake's outputs with chore (a)'s `timber.yml`, and their push comes with the cloud's registry. Today's `publish.yml` still publishes the flake, and a publish refuses an output that a verdict names where the cache lacks its entry (`a-publish-with-verdicts-asks-the-build-seam-for-nothing`), so declaring them now would stop boomdrive's releases.
- Nothing about the runner's revision. Each list names the paths that the flake evaluates to at the checked commit.
- No `[place]` table, no pool, no boot and no `headwater:check`, which `the-flakes-merge-gate-builds-each-system-and-boots@2ea247b85e0f` also names. The boot's pool comes with the unit that moves the boot into the gate, once deneb runs a sluice that reads pools.
- `root:release-install`, `nix:release-versions` and `policies:release-recommended` stay out of every gate. They are required when timber reads the outputs from the checks.

## Decisions

### D1. The flake gives the lists as `lib.setLists`

`flake.nix` gives `lib.setLists = lib.genAttrs systems (system: …)`. Each value is the text of the distinct `outPath`s of `packages.<system>`, sorted, one to a line, each line ended by a newline. `default`, Flume's package, adds no line. The text sits beside `lib.versionsJson`, which `nix:release-versions` writes in the same way.

- Why: `nix:test` proves the text offline, from the same outputs that its other cases read. The moon task holds no logic to test.
- Not taken: an `--apply` expression or `jq` in the task's script. Only a run on the real store would show what such a script writes.

### D2. No commit, no list

Each system's value of `lib.setLists` throws where `inputs.self ? rev` is false: `lib.setLists: the tree holds changes that no commit holds, so the runner's store path names no commit`. A list then never names a `-dirty` runner or an `unknown` one, which no version's checkout makes (`a-gate-check-fails-what-it-cannot-read`).

- In a sluice candidate's place the tree is clean: `dist/`, `target/`, `.devenv/` and moon's cache are ignored files. An agent that runs the task on a worktree with uncommitted changes sees it fail, and commits first.
- `nix:typecheck` reads `packages`, never `lib.setLists`, so its `self`, which names no commit, still evaluates. `nix:test` proves both cases: a `self` that names no commit fails, and a `self` that names a commit gives the text.
- Not taken: a `git status --porcelain` guard in a script beside the task. The flake already knows whether its `self` names a commit, and a guard in a script is one more file to test.

### D3. One task writes the three lists

`nix/moon.yml` gets `set-lists`, run from the workspace root by moon's system toolchain, as `release-versions` is:

```yaml
set-lists:
  script: 'mkdir -p dist && cache=$(mktemp -d) && trap ''rm -rf "$cache"'' EXIT && for system in x86_64-linux aarch64-linux aarch64-darwin; do XDG_CACHE_HOME=$cache nix eval --raw ".#lib.setLists.$system" > "dist/set-$system" || exit 1; done'
  env: {BOOMDRIVE_LISTS_REVISION: '$vcsRevision'}
  inputs: ['/flake.nix', '/flake.lock', '/nix/**/*', '/Cargo.toml', '/Cargo.lock', '/.prototools', '/crates/**/*']
  outputs: ['/dist/set-x86_64-linux', '/dist/set-aarch64-linux', '/dist/set-aarch64-darwin']
  toolchains: ['system']
  options: {runFromWorkspaceRoot: true}
```

- Why one task: the claim `the-flakes-merge-gate-builds-each-system-and-boots` names one check that writes the three lists, and boomdrive-design's scope allows one task or one for each system. One task pays the devenv entry and the copy of the tree into the store once. timber names a task for each output, and one task can make three outputs when the cache bolt declares them.
- Not taken: a task for each system. That means three runs, each with its own entry into the shell and its own copy of the tree, for one evaluation's work.
- The inputs are the files that the packages read: the flake's files and the runner's source (`nix/packages/boomdrive.nix` reads `.prototools`, `Cargo.toml`, `Cargo.lock` and `crates/`). A landing that changes none of them, such as one that changes only `README.md`, does not run the task. Nothing reads the lists yet. The cache bolt, which makes each version take its list from the checks, decides how each version of the flake gets its own list.
- The task carries no layer's tag, as the other output tasks carry none, so `#check-static` keeps its meaning (`one-task-per-check`). The gate requires it by its name.

### D4. The task's key names the commit

The task's `env` gives `BOOMDRIVE_LISTS_REVISION` moon's token `$vcsRevision`. moon hashes a task's `env`, so the key, and sluice's record of a pass for it, names the checkout's commit. Without the commit in the key, the candidate replays the list that the agent's run made at the unit's commit. That list names another commit's runner path.

- This was checked with moon 2.6.1, the version that `.prototools` pins, in a scratch workspace. A second commit with the same inputs ran the task again, and its output named the second commit.
- Not taken: `options.cache: false`. sluice still counts a trusted pass for the same key (`a-replay-counts-only-through-a-trusted-pass-for-its-key`). The output also needs a key that names its bytes for timber to read later (`timber-reads-sluice-and-moon-and-neither-knows-timber`).
- This decision is proposed to Boom as `the-flakes-list-check-keys-on-its-commit`.

### D5. Every branch requires the task by name, with no `[place]`

`.config/sluice.toml` gives `[branches."bolt/*"]` and `[branches.main]` `required = ["#check-static", "nix:set-lists"]` (`a-bolts-merge-builds-the-same-files-as-a-merge-into-main`). The policy names no `[pools]`, so a check with no `[place]` entry runs on a host, deneb, as `a-policy-lists-where-a-check-may-run` says. So the list check runs on a host, as `the-flakes-merge-gate-builds-each-system-and-boots` says.

- The change adds no `[place]` table (boomdrive-design, 2026-12-16). sluice 0.133, which deneb runs, refuses a policy that holds `[place]`, so the table would stop every landing of boomdrive until deneb runs a sluice that reads it. A `[place]` entry for the list check comes with the boot's pool, in the unit that moves the boot into the gate.
- The rules test `every_branch_requires_check_static_alone` takes its new name and list, and it also holds that the policy names no `[pools]` and no `[place]`.

### D6. The documents name the new required task

CLAUDE.md's Checks section, `README.md`'s account of the gate, the comments of `.config/sluice.toml`, and `openspec/config.yaml`'s context say that every branch requires `#check-static` alone. Each one names `nix:set-lists` beside it, and says that the task evaluates the flake and builds nothing. So "no nix build runs in a gate" stays true.

## Risks / Trade-offs

- [The lists name the tested commit's runner, and sluice lands another commit with the same tree.] Main's `0d11dd46` carries `Sluice-Tested: c226478b` with the tree `4e4289b5`. The runner for `aarch64-darwin` is `/nix/store/26cpzd2c…-boomdrive` at `c226478b` and `/nix/store/h5f91mhq…-boomdrive` at `0d11dd46`. → Nothing reads the lists in this change, which writes each list as the flake evaluates at the checked commit and decides nothing about the runner's revision. Each way out changes an accepted claim, so the choice is the person's: the runner names its tree, the lists leave the runner out, or sluice lands the commit that it tested (boomdrive-design, 2026-12-16). The cache bolt waits on that answer before an apply compares a version's paths with its list.
- [Each landing that changes the flake or the runner's source waits for the evaluation, about 25 seconds on deneb.] → The bound is one evaluation for the three systems. No package is built, and `nix:typecheck` already evaluates every package in the same gate.
- [An input that the devenv shell has not fetched sends the evaluation to the network.] → The policy keeps the network open to checks (`[executor] network = true`). A fetch that fails fails the task and names the input, and nothing passes in silence.
- [A unit's agent with uncommitted changes sees `nix:set-lists` fail.] → D2 throws with words that name the cause, and an agent commits before it submits.

## Migration Plan

Nothing moves on a host. The first landing after this change runs `nix:set-lists` where its candidate changes the task's inputs. To roll back, remove `nix:set-lists` from `required`. `lib.setLists` and the task are inert without it.

## Open Questions

- How each version of the flake gets a list of its own landed commit (the Risks' first item). The person answers it, since each way out changes an accepted claim, and the cache bolt waits on that answer. The answer changes no requirement of this change.
