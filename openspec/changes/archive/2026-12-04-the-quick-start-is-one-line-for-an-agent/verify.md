# Verify: the-quick-start-is-one-line-for-an-agent

Verified on `change/the-quick-start-is-one-line-for-an-agent` at `e072cece`, 2026-12-04. The whole checks pass, OpenSpec's commands pass, and the work meets every requirement and scenario of the delta. The change is ready to archive.

## The whole checks

`devenv shell -- sluice exec main -- moon run :#check-static :#check-fast`, run once: **pass**, exit 0, `Tasks: 36 completed (31 cached)` in 4.8s.

- Every crate's `format`, `lint`, `typecheck` and `test`: boomdrive 789 tests passed, boomdrive-crew 190, boomdrive-hosted 234, boomdrive-control 48, none skipped.
- `nix:format`, `nix:lint`, `nix:typecheck`, `nix:mac-sh`, `nix:test`.
- `root:format`, `root:toolchain`, `root:specs`, `root:changes`, `root:commits`, `root:releases`, `root:versions`, `root:install`, `root:workflow`.
- `site:install`, `site:check`, `site:build`, `site:test`, `site:workflow`; `models:typecheck`.
- Five tasks ran: `site:install`, `root:commits`, `root:changes`, `root:toolchain`, `root:format`. The other 31 replayed a passing run with the same inputs from moon's cache, the crates' tests and `site:test` among them. `site:test`'s replay prints each quick-start check passing:
  - `the quick start is its lede, the line's block, then two sections, each a heading and a numbered list, and no script`
  - `the quick start's first section, the agent's steps, is a heading and a numbered list, with no code`
  - `the quick start's second section, the first planning cycle, is its last, a heading and a numbered list, with no code`
  - `every page's masthead links /boomdrive/start/ as Start, 12 pages`
  - `the quick start's line names setting-up-crew at https://boomdrivedev.github.io/boomdrive/start/setting-up-crew/SKILL.md, which the built site holds`
  - `dist/start/setting-up-crew/SKILL.md is not empty, read by its size alone`
  - `src and public hold no file named SKILL.md`
  - `the built quick start names none of our 3 drives and machines`
  - `the line's block carries no style and takes its colours from the page's tokens alone`
  - `the line's block wraps its line and breaks a word where it must`
- moon warned that it could not write its shared cache from inside sluice's sandbox. That changes no result.

## OpenSpec

- `devenv shell -- openspec instructions apply --change the-quick-start-is-one-line-for-an-agent --json`: `state` `all_done`, the 11 tracked tasks (1.1 to 5.1) each `done: true`.
- `devenv shell -- openspec validate the-quick-start-is-one-line-for-an-agent --strict`: `Change 'the-quick-start-is-one-line-for-an-agent' is valid`, exit 0.

## The tasks against the tree

- 1.1: `devenv.yaml` holds the input `crew`, `github:boomdrivedev/crew/v0.69.0`, `flake: false`, with its comment; `devenv.lock` locks it. `devenv.nix` sets `BOOMDRIVE_CREW_SKILL`; in the shell it names `/nix/store/…-source/plugin/skills/setting-up-crew/SKILL.md`, a file that is not empty.
- 2.1: `tests/quick_start.rs` and `tests/stand-in/` are gone; `Cargo.toml` holds the one binary `boomdrive` and no feature `stand-in`; `boomdrive:test` runs `cargo nextest run -p boomdrive` with no `/site/src/start/**/*`; `common/stand.rs`'s header says setup's tests write the stand-ins.
- 2.2: `nix/tests/quick-start.nix` is gone, `nix/tests/default.nix` imports it no longer, and `nix:test` has no `/site/src/start/**/*`.
- 3.1: `site/src/pages/start/setting-up-crew/SKILL.md.ts` is prerendered, answers with the file's bytes as `text/markdown; charset=utf-8`, and throws naming `BOOMDRIVE_CREW_SKILL` where it is unset or names no file it can read. `site:build` takes `$BOOMDRIVE_CREW_SKILL` among its inputs. The built `dist/start/setting-up-crew/SKILL.md` is byte for byte the shell's file (`cmp`).
- 3.2: `start.astro` cuts `start.md`'s HTML at its first `<h2`, renders `.start-lede`, then `<figure class="start-line">` with the line set by `set:text`, its address `new URL(url("/start/setting-up-crew/SKILL.md"), Astro.site).href`, then each part after a heading in a `<section class="start-section">`, and no script. `start.md` holds Decision 1's words: the lede ending on what the agent asks; `What your agent does`, eleven numbered steps with each ask in bold, then the sentence on a nix-darwin flake; `Your first planning cycle`, six numbered steps; no word set as code. The built line reads `Set up crew on this Mac with crew&#39;s setup skill, setting-up-crew, at https://boomdrivedev.github.io/boomdrive/start/setting-up-crew/SKILL.md`.
- 3.3: `src/content/start/` and `src/start/` are gone; `content.config.ts` has no collection `start`; `site.css` holds `.start-line` and `.start-line pre` with the `--ap-` tokens, `white-space: pre-wrap` and `overflow-wrap: anywhere`; `treefmt.nix` names no `site/src/start/`.
- 3.4: `check-site.sh`'s part `quick_start` holds each scenario of the delta, reads the structure of the sections and no word of them, reads the skill's file by its size alone and no file of `src/start/`; its header cites the quick-start spec and `no-task-reads-markdown`. `site:test`'s inputs hold `src/**/*` and `public/**/*`.
- 3.5: `git grep -n -E 'src/start/|each-quick-start-step|On NixOS|Step \||then the asks|What your agent asks of you' -- site/docs/site-design.md site/CLAUDE.md` prints nothing; `git grep -c 'first planning cycle' -- site/docs/site-design.md` counts 2; the types read "Fifteen types"; `site/CLAUDE.md` cites both claims.
- 4.1: `git grep -n -E 'whose every step|a NixOS machine, is the quick start' -- README.md` prints nothing; "Installing with nix" says the quick start is one line for an Apple silicon Mac, naming `setting-up-crew`.
- 4.2: `install.sh`'s stop on Linux names `services.boomdrive` and a NixOS machine's own flake, and no quick start; `root:install` passes.
- 5.1: the strict check above.
- Beyond the tasks: `git grep` for `src/start/`, `boomdrive-stand-in`, `features stand-in`, `quick-start.nix`, `start-step`, `start-file` and `each-quick-start-step`, outside `openspec/`, finds nothing.

## The requirements and scenarios

| Requirement | Scenario | Where it is met |
|---|---|---|
| The quick start is one line for a coding agent | The page in its order | `start.astro`'s order; `check-site.sh`'s first scenario |
| | Reached from the masthead | the masthead, unchanged; `check-site.sh` over every built page |
| The page lists the agent's steps in order, with what each asks | The agent's steps as one numbered list | `start.md`'s `What your agent does`; `check-site.sh`'s first section, `<ol` and no `<code` |
| The page ends on a guide to the drive's first planning cycle | The first planning cycle as one numbered list | `start.md`'s `Your first planning cycle`; `check-site.sh`'s second section, last before `</main>` |
| The line names crew's setup skill at its address on the site | The line and its address | `start.astro`'s `line`; `check-site.sh` reads the `pre`, the escaped address and `dist/start/setting-up-crew/SKILL.md` |
| The site publishes crew's setup skill as crew's tree holds it | Published from the shell's pin | the endpoint and `BOOMDRIVE_CREW_SKILL`; `check-site.sh` by `statSync` alone |
| | No copy in the site's sources | `check-site.sh` lists `src` and `public` for `SKILL.md` |
| The quick start names none of ours | None of our drives or machines | `check-site.sh` over the built page alone |
| The page's blocks follow the reader's theme and width | No colour of its own | `.start-line pre` takes `--ap-` tokens; `check-site.sh` reads the figure's and `pre`'s attributes and the built rule |
| | A long line at phone width | `.start-line pre`'s `white-space: pre-wrap` and `overflow-wrap: anywhere`; `check-site.sh` reads the built rule |

The requirements that ask the reader to run no command hold: neither section sets a word as code or names a command, and the lede names the four asks.

The fifteen removed requirements leave nothing behind: their files, records, collection, tests, feature and binary are gone, and each Migration names what stands in their place.

The design's departure from `the-quick-start-is-one-line-a-person-gives-their-agent@73fd25b94c40` (an Apple silicon Mac alone, no NixOS machine) is named in design.md with its reason, and the page and README hold to it.

## The archive

`devenv shell -- openspec archive the-quick-start-is-one-line-for-an-agent --yes`: exit 0, `Task status: ✓ Complete`, `quick-start: update`, `+ 5 added, ~ 2 modified, - 15 removed`, `Change 'the-quick-start-is-one-line-for-an-agent' archived as '2026-12-04-the-quick-start-is-one-line-for-an-agent'`. It warned, without blocking, that the proposal has more than 10 deltas. `devenv shell -- openspec validate --specs --strict` after it: `Totals: 29 passed, 0 failed`.

The quick-start spec's Purpose still reads as the steps' page did: "on an Apple silicon Mac or a NixOS machine … each step's text a file the page shows as it stands and a test of the gate runs as it stands". The tasks' workflow follow-up asks that it say the quick start is one line a person gives their coding agent. No OpenSpec command writes a Purpose, and this stage writes no spec by hand (the repository's rule: never edit a spec file directly), so the Purpose stands as the archive left it. Its requirements, which bind, are the change's. A later OpenSpec change, or the person, rewrites the Purpose.
