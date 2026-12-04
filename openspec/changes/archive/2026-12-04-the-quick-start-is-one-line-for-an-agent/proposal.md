# Proposal

## Why

The site's quick start, `/start/`, takes a person through a dozen steps by hand on a Mac or on NixOS: a `nix profile add`, the sign-ins, Flume's files, `boomdrive setup`, a state repository, the landing's policy and the drive's start. The user ruled that this is too much, and that the person gives their coding agent one line and the agent does the bulk of it (Boom: `the-quick-start-is-one-line-a-person-gives-their-agent@73fd25b94c40`, accepted 2026-12-04, which supersedes `each-quick-start-step-is-files-a-gate-test-runs`). The user then approved crew's proposal 166, which has the page also show the steps the agent takes in order, with what it asks the person at each, and a short guide to the drive's first planning cycle once it is up. crew v0.69.0 now carries the skill that line names, crew's setup skill `setting-up-crew`, with the host flake template it starts from, so the site can give the line.

## What Changes

- **BREAKING** The quick start becomes one page in four parts: what the reader brings (an Apple silicon Mac, a GitHub account and Claude Code); one line to give Claude Code that names crew's setup skill `setting-up-crew` at its address on the site; the steps the agent then takes, in order, as one numbered list that says at each step what it asks of the person (their Mac's password in macOS's own dialog, a sign-in, a Claude plan where they have none, or their choices); and a short numbered guide to the drive's first planning cycle, from telling the drive's console what to build to the bolt landing on the repository's main branch. The sections `On a Mac` and `On NixOS` and every step in them go.
- The site publishes crew's setup skill at one stable address, `https://boomdrivedev.github.io/boomdrive/start/setting-up-crew/SKILL.md`: the file of crew's tree at the release the devenv shell pins, as it stands, so the repository holds no copy of its words. The shell fetches crew's tree outside the gate's sandbox, as it fetches the site's packages, and gives the skill's path to the build.
- The step records, `site/src/content/start/`, their collection `start` and its schema, and the step files, `site/src/start/`, go.
- The step tests go: the runner's `tests/quick_start.rs` with the stand-in for Claude Code that only it runs (the crate's feature `stand-in` and its binary `boomdrive-stand-in`), the flake's `nix/tests/quick-start.nix`, and `site:test`'s checks of the steps' blocks and files. `site:test` keeps the page's checks: no script, the masthead's `Start`, none of our names, and the line's block in the page's tokens; and it gains the checks that the line names the address where the built site holds the skill, and that the line is followed by two sections, each a heading and a numbered list.
- The tasks, formatters and documents that name the step files lose them: the runner's, the flake's and the site's `test` inputs, treefmt's claims on `site/src/start/`, the site's design and working rules, and README's line on the quick start.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `quick-start`: the page is what to bring, the one line naming crew's setup skill, the agent's steps in order with what each asks, and a guide to the drive's first planning cycle, in place of a Mac's and NixOS's steps; the site publishes crew's setup skill at one address from the release the shell pins; every requirement of a step, its files, its record and its test is removed.

## Impact

- The site's design, `site/docs/site-design.md`: this change carries out the user's ruling on its section "The quick start", its site map's row `Start` and its types' row `Step`, and rewrites the three to match.
- Site: `src/pages/start.astro`, `src/content/pages/start.md`, `src/content.config.ts` (the collection `start` goes), a new endpoint `src/pages/start/setting-up-crew/SKILL.md.ts`, `src/styles/site.css`, `check-site.sh`, `moon.yml`, `CLAUDE.md`; `src/start/` and `src/content/start/` removed.
- Shell: `devenv.yaml` and `devenv.lock` gain crew's tree, not a flake, at `v0.69.0`; `devenv.nix` gives `BOOMDRIVE_CREW_SKILL`. The workflow `pages` already runs on a change to either file.
- Runner: `crates/boomdrive/tests/quick_start.rs` and `tests/stand-in/claude.rs` removed; `Cargo.toml` loses the feature `stand-in` and the binary `boomdrive-stand-in`; `moon.yml`'s `test` loses `--features stand-in` and `/site/src/start/**/*`; `tests/common/stand.rs`'s header names setup's tests alone.
- Flake: `nix/tests/quick-start.nix` removed and `nix/tests/default.nix` imports it no longer; `nix/moon.yml`'s `test` loses `/site/src/start/**/*`.
- Root: `treefmt.nix` loses `site/src/start/.shellcheckrc` and `site/src/start/**/*.toml`; README's "Installing with nix" says what the quick start now is; `install.sh`'s stop on Linux names the module a NixOS machine's own flake imports, and no quick start.
- No change to the set, its modules or its packages, to what `install.sh` installs, which crew's skill runs as it stands, or to `boomdrive setup`, whose own tests stay.
