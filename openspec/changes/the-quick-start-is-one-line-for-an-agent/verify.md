# Verify: the-quick-start-is-one-line-for-an-agent

Verified on `change/the-quick-start-is-one-line-for-an-agent` at `dfea2f63`, 2026-12-04. The whole checks pass, OpenSpec's commands pass, and the work meets every requirement and scenario of the delta. The change is ready to archive.

## The whole checks

`devenv shell -- sluice exec main -- moon run :#check-static :#check-fast`, run once: **pass**, exit 0, `Tasks: 36 completed (5 cached)` in 1m 34s.

- Every crate's `format`, `lint`, `typecheck` and `test`: boomdrive 789 tests passed, boomdrive-crew 190, boomdrive-hosted 234, boomdrive-control 48, none skipped.
- `nix:format`, `nix:lint`, `nix:typecheck`, `nix:mac-sh`, `nix:test`.
- `root:format`, `root:toolchain`, `root:specs`, `root:changes`, `root:commits`, `root:releases`, `root:versions`, `root:install`, `root:workflow`.
- `site:install`, `site:check`, `site:build`, `site:test`, `site:workflow`; `models:typecheck`.
- Five tasks replayed a passing run with the same inputs from moon's cache: `boomdrive:lint`, `nix:test`, `root:install`, `site:build`, `site:test`. `site:test`'s replay prints each quick-start check passing, among them:
  - `the quick start is its lede, then the line's block, then a section with a heading, and no script`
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

- 1.1: `devenv.yaml` holds the input `crew`, `github:boomdrivedev/crew/v0.69.0`, `flake: false`, with its comment; `devenv.lock` locks it at `f828a8f1`. `devenv.nix` takes `inputs` and sets `BOOMDRIVE_CREW_SKILL`; in the shell it names `/nix/store/…-source/plugin/skills/setting-up-crew/SKILL.md`, a file that is not empty.
- 2.1: `tests/quick_start.rs`, `tests/stand-in/claude.rs`, the feature `stand-in` and the binary `boomdrive-stand-in` are gone; `boomdrive:test` runs `cargo nextest run -p boomdrive` with no `/site/src/start/**/*`; `common/stand.rs`'s header names setup's tests alone.
- 2.2: `nix/tests/quick-start.nix` is gone, `nix/tests/default.nix` imports it no longer, and `nix:test` has no `/site/src/start/**/*`.
- 3.1: `site/src/pages/start/setting-up-crew/SKILL.md.ts` is prerendered, answers with the file's bytes as `text/markdown; charset=utf-8`, and throws naming `BOOMDRIVE_CREW_SKILL` where it is unset or names no file it can read. `site:build` takes `$BOOMDRIVE_CREW_SKILL` among its inputs.
- 3.2: `start.astro` cuts `start.md`'s HTML at its first `<h2`, renders `.start-lede`, then `<figure class="start-line">` with the line set by `set:text`, its address `new URL(url("/start/setting-up-crew/SKILL.md"), Astro.site).href`, then `<section class="start-asks">`, and no script. `start.md` holds Decision 1's words, its one section `What your agent asks of you`.
- 3.3: `src/content/start/` and `src/start/` are gone; `content.config.ts` has no collection `start`; `site.css` holds `.start-line` and `.start-line pre` with the page's tokens, `white-space: pre-wrap` and `overflow-wrap: anywhere`; `treefmt.nix` names no `site/src/start/`.
- 3.4: `check-site.sh`'s part `quick_start` holds each scenario of the delta, reads the skill's file by its size alone and no file of `src/start/`; `site:test`'s inputs hold `src/**/*` and `public/**/*`.
- 3.5: `git grep -n -E 'src/start/|each-quick-start-step|On NixOS|Step \|' -- site/docs/site-design.md site/CLAUDE.md` prints nothing.
- 4.1: `git grep -n -E 'whose every step|a NixOS machine, is the quick start' -- README.md` prints nothing.
- 4.2: `install.sh`'s stop on Linux names `services.boomdrive` and a NixOS machine's own flake, and no quick start.
- 5.1: the strict check above.
- Beyond the tasks: `git grep` for `src/start/`, `boomdrive-stand-in`, `features stand-in`, `quick-start.nix`, `start-step`, `start-file` and `each-quick-start-step`, outside `openspec/`, finds nothing; `quick_start` stands only as `check-site.sh`'s part.

## The requirements and scenarios

| Requirement | Scenario | Where it is met |
|---|---|---|
| The quick start is one line for a coding agent | The page in its order | `start.astro`'s order; `check-site.sh`'s first scenario |
| | Reached from the masthead | the masthead, unchanged; `check-site.sh` over every built page |
| The line names crew's setup skill at its address on the site | The line and its address | `start.astro`'s `line`; `check-site.sh` reads the `pre`, the escaped address and `dist/start/setting-up-crew/SKILL.md` |
| The site publishes crew's setup skill as crew's tree holds it | Published from the shell's pin | the endpoint and `BOOMDRIVE_CREW_SKILL`; `check-site.sh` by `statSync` alone |
| | No copy in the site's sources | `check-site.sh` lists `src` and `public` for `SKILL.md` |
| The quick start names none of ours | None of our drives or machines | `check-site.sh` over the built page alone |
| The page's blocks follow the reader's theme and width | No colour of its own | `.start-line pre` takes `--ap-` tokens; `check-site.sh` reads the figure's and `pre`'s attributes and the built rule |
| | A long line at phone width | `.start-line pre`'s `white-space: pre-wrap` and `overflow-wrap: anywhere`; `check-site.sh` reads the built rule |

The fifteen removed requirements leave nothing behind: their files, records, collection, tests, feature and binary are gone, and each Migration names what stands in their place.

The design's departure from `the-quick-start-is-one-line-a-person-gives-their-agent@73fd25b94c40` (an Apple silicon Mac alone, no NixOS machine) is named in design.md with its reason, and the page and README hold to it.
