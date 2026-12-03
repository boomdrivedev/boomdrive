# Tasks

Work through the tasks in order. A task is done once the check it names passes, run as it names it.

## 1. The gate requires check-static alone

- [x] 1.1 Tag the twenty tasks of design Decision 1 `check-static` beside `check-fast`: `format`, `lint` and `typecheck` of each crate, `nix:format`, `nix:lint`, `nix:typecheck`, `root:format`, `root:workflow`, `site:check`, `site:workflow` and `models:typecheck`. Check: `devenv shell -- moon query tasks 'taskTag=check-static'` lists those twenty and no other.
- [x] 1.2 `.config/sluice.toml` requires `"#check-static"` alone of `bolt/*` and `main`, nothing else in either table moving, with a comment that quotes the user's word (design Decision 2). Check: `devenv shell -- cargo nextest run -p boomdrive --test rules every_branch_requires_check_static_alone` passes.
- [x] 1.3 `crates/boomdrive/tests/rules.rs` holds the policy and the twenty tasks, and `boomdrive:test` takes `.config/sluice.toml`, `.moon/workspace.yml` and each project's `moon.yml` outside `crates/` as inputs (design Decision 4). Check: `devenv shell -- cargo nextest run -p boomdrive --test rules` passes, proving "boomdrive's policy" and "The static tasks".
- [x] 1.4 `.moon/workspace.yml`'s comment, CLAUDE.md's table of layers, README's **Rules and checks**, `site/CLAUDE.md`, `site/docs/content-brief.md` and `openspec/config.yaml` say that the gate requires `check-static` alone and that the layers are run by hand. Check: `sluice exec main -- moon run root:format root:changes` passes.
- [x] 1.5 The specs that say the gate runs a test or a check outside `check-static` say that the task runs it, by hand. Check: `sluice exec main -- moon run root:changes` passes.
