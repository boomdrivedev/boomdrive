# Design

## Context

See `proposal.md` for why. moon runs boomdrive's checks, one task per check (one-task-per-check), each project's tasks tagged `check-fast` (`.moon/workspace.yml`). sluice's gate runs what `.config/sluice.toml` requires of the branch a candidate lands on, for the projects the candidate affects. Before this change both `bolt/*` and `main` required `#check-fast`.

The other kits of the family made the same change on 2026-12-03, each with the tag `check-static` beside its layers' tags: sluice (format, lint and typecheck of its root, flake, models and plugin), crew (the flake's format, lint and typecheck) and timber (its root's format and lints, its flake's lint and typecheck, and each crate's lint and typecheck). This design follows them, one name and one shape in every kit.

This design relies on these claims:

- `one-task-per-check` and `each-part-is-a-moon-project`: each project keeps its format, lint, type check and test as one task each, in `check-fast`, and the gate's set is a subset of those tasks by tag.
- `each-tracked-file-has-a-formatter`: `root:format`, treefmt, stays in the gate.
- `a-tasks-key-names-only-files-the-commit-holds` and `a-test-tasks-key-changes-only-with-what-its-tests-read`: `boomdrive:test` takes as inputs the files its new rules tests read, `.config/sluice.toml`, `.moon/workspace.yml` and each project's `moon.yml` outside `crates/`.

## Decisions

### 1. The static tasks are each project's format, lint and type check

A task carries `check-static` where it formats, lints or type-checks, runs no test and builds nothing:

- each crate's `format` (rustfmt), `lint` (clippy) and `typecheck` (cargo check), which compile no test binary and link nothing;
- `nix:format` (nixfmt), `nix:lint` (statix, deadnix, actionlint over the workflow `cache`) and `nix:typecheck`, which evaluates every package and module offline and read-only against no store (`nix/check.sh`) and builds nothing;
- `root:format` (treefmt) and `root:workflow`, actionlint over the workflow `release`, the root's lint;
- `site:check`, Astro's type check, which writes no `site/dist`, and `site:workflow`, actionlint over the workflow `pages`, the site's lint. `site:check` runs `site:install` first, which installs from the packages the shell fetched and reaches no registry;
- `models:typecheck`, Allium's check of the design model.

No other task carries it. `root:toolchain`, `root:specs`, `root:changes`, `root:commits` and `root:versions` check the tree but are no format, lint or type check; `root:releases`, `root:install`, `boomdrive-hosted:cloud-protocol-checks`, `nix:test`, `site:test` and each crate's `test` run tests; `boomdrive-hosted:cloud-protocol` reads boomdrive-cloud's `main` over the network; `nix:mac-sh` reads scripts with bash 3.2.57's `-n` but is named and specified as its own check, not a lint; `site:build` builds the site. Tagging `nix:mac-sh`, `root:specs` and `root:changes` too was the path not taken: the brief names format, lint and typecheck exactly, and sluice's change left its own specs and changes checks out for the same reason.

### 2. Every branch requires `#check-static` alone

`[branches."bolt/*"]` and `[branches.main]` each require `["#check-static"]`. Nothing else in either table moves. The `[executor]` keeps `network = true`, since `boomdrive-hosted:cloud-protocol` still reaches boomdrive-cloud when run by hand through `sluice exec`.

### 3. The layers stay, run by hand

Every task keeps `check-fast`, so `devenv shell -- moon run :#check-fast` runs every check as before, and `sluice exec main -- moon run <project>:<task>` runs any one.

### 4. The rules tests pin the gate

`crates/boomdrive/tests/rules.rs` gains `every_branch_requires_check_static_alone`, which reads `.config/sluice.toml` with the `toml` crate, and `the_static_checks_are_each_projects_format_lint_and_type_check`, which reads each project's `moon.yml` that `.moon/workspace.yml` lists and holds the tasks tagged `check-static` to the twenty of Decision 1, each also in `check-fast`. They run in `boomdrive:test`, by hand, as every test now does.

### 5. Specs whose Purpose names the gate

`releases` and `quick-start` name the gate in their Purpose, which a delta does not change. Their requirements, changed here, no longer do.

## Claims this change departs from

The user's word of 2026-12-03 is newer than each of these. Their new versions are design's to propose.

- `a-bolts-gate-runs-the-unit-and-seam-tiers-and-mains-gate-adds-the-binary-tier`: no tier of tests runs in a gate.
- `the-gate-validates-specs-strictly`: `root:specs` and `root:changes` run by hand.
- `each-tool-offers-only-schema-versions-the-cloud-speaks`: `boomdrive-hosted:cloud-protocol` runs by hand, so no gate refuses a change that breaks it.
- `the-gate-reads-each-mac-script-with-macos-bin-sh`: `nix:mac-sh` runs by hand.
- `the-gate-proves-the-flakes-set-with-its-own-binaries` and `each-quick-start-step-is-files-a-gate-test-runs`: `boomdrive:test` runs by hand.
- `tools-at-their-pinned-versions`: `root:toolchain`, which checks it on the host that runs the gate, runs by hand.
- `a-gate-test-asserts-no-real-time-bound`: no test runs in a gate, so its bound holds for tests run by hand.

## Risks

- A change that breaks a test, the protocol's agreement with boomdrive-cloud, the specs' validity or a Mac script lands on green. An agent's verify, and a person, run `:#check-fast` by hand to find it.
