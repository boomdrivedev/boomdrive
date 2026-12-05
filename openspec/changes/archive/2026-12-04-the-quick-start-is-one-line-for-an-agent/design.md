# Design

## Context

See proposal.md, Why. What stands at the bolt's base, `main` at 76f54d89:

- The quick start, `site/src/pages/start.astro`, renders the lede of `src/content/pages/start.md`, then `On a Mac` and `On NixOS`, each a numbered list of the collection `start`'s records (`src/content/start/*.md`, eleven), each record showing files of `site/src/start/` (eighteen, with `.shellcheckrc`) in blocks styled `.start-file pre` in `src/styles/site.css`. `site:test` (`check-site.sh`, the part `quick_start`) holds the page to the steps and the files. The runner's `tests/quick_start.rs` runs seven of the steps' files with the stand-in for Claude Code that only it builds (the feature `stand-in`, the binary `boomdrive-stand-in`, `tests/stand-in/claude.rs`), and the flake's `nix/tests/quick-start.nix` evaluates five. The three projects' `test` tasks take `site/src/start/**/*` as an input, and `treefmt.nix` claims the folder's TOML for taplo and excludes its `.shellcheckrc`.
- The decision `the-quick-start-is-one-line-a-person-gives-their-agent@73fd25b94c40` supersedes `each-quick-start-step-is-files-a-gate-test-runs`: the quick start says what to bring, gives one line to paste into Claude Code, and lists what the agent asks. The line names the setup skill at a stable address on the site, the repository holds the skill once, and the site publishes that file. No test reads the skill (`no-task-reads-markdown`). The user's approval of crew's proposal 166 has the page also show the steps the agent takes, in order, with what it asks at each, and a short guide to the drive's first planning cycle once it is up.
- crew holds the skill (crew's host-setup spec; its change `crews-setup-skill-writes-the-hosts-flake`, Decision 1): `plugin/skills/setting-up-crew/SKILL.md`, which crew's plugin carries and "the copy Boomdrive's site publishes from crew's tree" is. crew v0.69.0, released 2026-12-04, is the first release that holds it and its host template, `templates.darwin`. The skill sets up an Apple silicon Mac alone and stops on NixOS, a NixOS template being crew's later change. It runs Boomdrive's `install.sh` from Boomdrive's latest release, and reads crew's newest release from GitHub's API for the Mac's flake, so the Mac it sets up takes crew's flake, `boomdrive-crew` (`a-host-that-runs-crew-takes-the-boomdrive-crew-flake`), which installs crew's plugin, the skill in it.
- The skill at v0.69.0 takes eleven steps in order: the Mac (Apple silicon, or stop); Nix and the set, by Boomdrive's install; the Mac's flake, from crew's template at crew's newest release, in a git repository of its own; GitHub's sign-in, by a one-time code; the choices; the state repository, made private where none stands; the choices into the flake; the switch; the install's copy of the tools taken out of the profile; the sign-ins to Pending You and Claude Code; and the drive, whose console it names to the person at the end. Where the Mac runs nix-darwin already, it adds crew to that flake in place of the install, the new flake and the copy's removal. Its section *What you ask the person* names the Mac's password, in macOS's own dialog, for the install, each switch and a move under `/etc`; the sign-ins; a Claude plan where the person has none; and the choices.
- A drive's first planning cycle, as crew runs it (crew's README, *Bolts* and *Proposals*; its roles, `plugin/roles/`): the person talks to the drive in its console, the herdr session named for the drive, whose `operator` agent is the drive's one door and carries a request to the planner, or a design question to the design agent. The planner changes the plan only by a proposal the person approves, raised to them as a card in Pending You. Approval starts the bolt: each unit is built in a Flume place and lands on the bolt's line through sluice once its checks pass. The reviewer sums up each batch of built units for the person on a card, which they answer as fine or with notes for the planner. A proven bolt lands on the repository's main branch.
- The site's glossary (`src/content/terms/terms.yaml`) gives `operator` as the person who decides at the gate, so crew's role of that name is the console's agent on the page, and the reader is "you".
- Boomdrive's flake pins crew at `v0.68.5`, which holds no skill, for the set's package and modules. The planned bolt `boomdrives-set-leaves-crew-to-crews-flake` takes crew out of the set.
- The devenv shell already gives the site a file of another tool's from outside the gate's sandbox: `BOOMDRIVE_SITE_PACKAGES`, flume's `site/packages.nix` at the tag `flake.lock` names, which `site:install` reads (the site spec, *The site's packages are installed with no network*).
- `site/docs/site-design.md` describes the steps in its site map's row `Start`, its section "The quick start" and its types' row `Step`; `site/CLAUDE.md` cites the superseded claim; README's "Installing with nix" says every step is a gate's test; `install.sh`'s stop on Linux sends the person to "the quick start's NixOS steps".

## Goals / Non-Goals

**Goals:**

- The page a reader reads in a few minutes: what to bring, the line, what the agent does and asks at each step, and how to take the drive's first planning cycle.
- crew's skill on the site at one address that holds across crew's releases, as crew's tree holds it, with no copy of its words in this repository.
- No test, task, formatter or document left naming a step, a step's file or the stand-in that only the steps' test ran.

**Non-Goals:**

- The skill's words, its steps and its template: crew's (crew's host-setup spec).
- crew's planning cycle itself: its roles, proposals, cards and landings are crew's.
- The set's crew pin, `flake.lock`'s `crew`: unchanged here; `boomdrives-set-leaves-crew-to-crews-flake` takes crew out of the set.
- A NixOS line or NixOS's words on the page: crew's skill sets up no NixOS machine yet.
- `boomdrive setup`, its own tests and the setup spec, and `common::stand`'s stand-ins, which setup's tests keep.
- A copy button: it needs a script, and the page holds none.

## Decisions

### Decision 1: The page is the lede, the line, the agent's steps, then the first planning cycle, from one Markdown record

`start.md` keeps the page's words, so Vale reads them and the content kind keeps them (`a-change-to-what-the-site-shows-is-content-work`). The page cuts its rendered HTML at its first `<h2`, as the Tools hub cuts `tools.md` (`src/pages/tools.astro`): the part before the cut is the lede, `<div class="start-lede">`; then the line, `<figure class="start-line"><pre>…</pre></figure>`; then the rest, cut again at each `<h2`, each part set in a `<section class="start-section">`, so the agent's steps and the first planning cycle are a section each. The collection `start`, its schema and its records go, so the page reads `pages` alone, with no `import.meta.glob` of `src/start/`. The sections take the site's own styles for a heading and a list, so `site.css` gains no rule for them.

The words say:

- **The lede.** Give your coding agent one line, and it sets a drive of crew's up on your Mac: it installs Nix and the family's tools, writes the Mac's own flake, makes the drive's state repository and starts the drive's agents; later, the same agent adds a repository, changes an account or takes a new release by changing that flake. Bring an Apple silicon Mac, a [GitHub account](https://github.com/signup) and [Claude Code](https://docs.claude.com/en/docs/claude-code/setup). Paste the line below into Claude Code. Your agent asks you only for your Mac's password, your sign-ins, a Claude plan where you have none, and your choices.
- **What your agent does**, a numbered list of the skill's eleven steps, one line each, what it asks of the reader in bold at its step:
  1. Checks that your Mac is an Apple silicon Mac.
  2. Installs Nix and the family's tools. **It asks for your Mac's password**, in macOS's own dialog.
  3. Starts your Mac's own flake from crew's template, at crew's newest release, in a git repository of its own, so you can see and undo each change.
  4. Signs you in to GitHub. **You enter the code it gives you** on GitHub's page.
  5. **Asks your choices**, with a proposal for each: the repositories the drive works on, the drive's name, its state repository, your Claude account's name and the host that review links open on.
  6. Makes the drive's state repository on GitHub, private.
  7. Writes your choices into the flake.
  8. Switches your Mac to the flake. **It asks for your Mac's password** again. A first switch can take many minutes.
  9. Takes the install's copy of the tools out of your profile, so every tool you run is the flake's.
  10. Signs you in to Pending You and Claude Code. **You finish each sign-in in your browser**, and **choose a Claude plan** where you have none.
  11. Starts the drive and its agents, and tells you where the drive's console is.

  Then one sentence: where your Mac has a nix-darwin flake already, your agent asks where it is and adds crew to it, making no second flake.
- **Your first planning cycle**, a numbered list of six:
  1. Open the drive's console where your agent said: the herdr session named for the drive, its console workspace. The agent there is your one door to the drive.
  2. Tell it what you want built, in your own words. It carries your words to the drive's planner, and a question of how something should behave to the drive's design agent.
  3. The planner proposes a bolt: the units it would build, each one reviewable change, in order. Its proposal comes to you as a card in Pending You. Approve it, or say what to change.
  4. Your approval starts the bolt. Each unit is built in a worktree of its own and lands on the bolt's line once its checks pass.
  5. The drive's reviewer sums up each batch of built units for you on a card. Say the batch is fine, or give your notes, which go to the planner.
  6. Once every unit has landed and the bolt's checks pass, the bolt lands on your repository's main branch. Ask the console at any time where your work stands.

The steps are the skill's in the site's own words, one line each, and copy no sentence of the skill's. The page names no placeholder, no name of ours and no command, and sets no word as code, so the reader is asked to type nothing but the line.

Alternative: a section of the asks apart from the steps. Not taken: an ask at its step tells the reader when it comes, and the lede names every ask in one sentence. Alternative: the guide to the first planning cycle on a page of its own, or a link to crew's README. Not taken: proposal 166 puts it on the quick start, and crew's README is crew's reference, not a guide. Alternative: a record in `pages` for each section. Not taken: one record reads as one page, and the cut at each heading is the site's way already.

### Decision 2: The line is set by the page, its address built from the site's own

`start.astro` sets the line in its block with `set:text`, as one sentence with the address in it:

`Set up crew on this Mac with crew's setup skill, setting-up-crew, at https://boomdrivedev.github.io/boomdrive/start/setting-up-crew/SKILL.md`

The address is `new URL(url("/start/setting-up-crew/SKILL.md"), Astro.site).href`, so it moves with the site's `site` and base (`the-site-is-served-under-boomdrive-and-links-through-url`) and is the route Decision 3 serves; no writer keeps it by hand. The line names the skill by its name, so an agent that has crew's plugin already finds it, and by its address, so an agent with nothing installed reads it.

Alternative: the line written in `start.md` as a fenced block. Not taken: Astro's Markdown highlights a fence with colours of its own in a `style` attribute, against *The page's blocks follow the reader's theme and width*, and the address would be a second thing to keep in step with the route.

### Decision 3: The site serves crew's file, from the shell's own pin of crew's tree

An endpoint, `src/pages/start/setting-up-crew/SKILL.md.ts`, prerendered at build, answers its `GET` with the bytes of the file `process.env.BOOMDRIVE_CREW_SKILL` names, `Content-Type: text/markdown; charset=utf-8`, and throws, naming `BOOMDRIVE_CREW_SKILL`, where the variable is unset or names no file. The build writes it as `dist/start/setting-up-crew/SKILL.md`, which GitHub Pages serves at the line's address. The repository holds no copy: the file is crew's, read at build (the site spec's *Each of the site's checks is one task*: the build is the one task that reads it).

The shell pins crew's tree on its own, apart from the set's pin:

- `devenv.yaml` gains the input `crew`, `url: github:boomdrivedev/crew/v0.69.0`, `flake: false`, which `devenv.lock` locks; `devenv.nix` takes `inputs` and sets `env.BOOMDRIVE_CREW_SKILL = "${inputs.crew}/plugin/skills/setting-up-crew/SKILL.md"`. The shell fetches it outside the gate's sandbox, as it fetches `flake.lock`'s inputs (`tools-at-their-pinned-versions`).
- `site:build` takes `$BOOMDRIVE_CREW_SKILL` among its inputs, as `boomdrive:test` takes `$BOOMDRIVE_SET_FLUME`, so a moved pin builds again (`a-tasks-key-names-only-files-the-commit-holds`). The workflow `pages` runs on a change to `devenv.yaml` or `devenv.lock` already, so a moved pin publishes.
- A new skill reaches the site by a chore that sets the input's tag to crew's release and runs `devenv update crew`.

Alternative: `flake.lock`'s `crew`, as `BOOMDRIVE_SITE_PACKAGES` takes flume's tag from it. Not taken: that pin is the set's crew package and modules, at `v0.68.5`, which holds no skill; moving it moves the set's crew for every host, which this change does not ask; and the planned bolt takes crew out of the set. Alternative: the line names crew's file on GitHub. Not taken: the decision puts the address on the site, and an address on GitHub names a tag or a branch, so it moves with each release or follows main.

### Decision 4: `site:test` keeps the page's checks and reads no word of the skill

The part `quick_start` of `check-site.sh` reads the built page and stylesheet, the contexts and the listing of the built site and of `src` and `public`:

- **The page in its order:** `<div class="start-lede">`, then `<figure class="start-line">`, then exactly two `<section class="start-section">`, each opening on an `<h2` and holding an `<ol`, in that order, and no `<script`.
- **The agent's steps as one numbered list** and **The first planning cycle as one numbered list:** the first and the second section each hold an `<ol` and no `<code`, and the second is the page's last section. The test reads the page's structure, never its words, so the content kind rewords a step without changing a test.
- **The line and its address:** the block's `<pre>` holds one line, which holds `setting-up-crew` and `https://boomdrivedev.github.io/boomdrive/start/setting-up-crew/SKILL.md`, escaped as Astro escapes a text it sets; and `dist/start/setting-up-crew/SKILL.md` stands.
- **Published from the shell's pin:** that file is not empty (`test -s`, or its size from `statSync`); its text is never read (`no-task-reads-markdown`).
- **No copy in the site's sources:** no file under `src` or `public` is named `SKILL.md`.
- **No colour of its own, a long line at phone width:** the figure and its `pre` carry no `style` attribute; the built stylesheet's rule `.start-line pre` sets `white-space:pre-wrap` and `overflow-wrap:anywhere`, and no colour, background or border but the page's tokens (`var(--ap-…)`).
- **Reached from the masthead** and **None of our drives or machines**, as they stand, the latter over the built page alone.

`site:test`'s inputs lose `src/start/**/*` and gain `src/**/*` and `public/**/*`, which its listing reads (`a-test-tasks-key-changes-only-with-what-its-tests-read`).

The line's block wraps where the step files' blocks scrolled: a sentence that a reader reads before they copy it, at phone width, reads whole; the copy is one line, since the wrap is the browser's. The page has no motion and no script, so reduced motion and scripts off show it as it is.

### Decision 5: The step tests go whole, with what only they used

`crates/boomdrive/tests/quick_start.rs` goes, and with it `tests/stand-in/claude.rs`, the feature `stand-in` and the binary `boomdrive-stand-in` in `Cargo.toml`, `--features stand-in` in `moon.yml`'s `test` and that task's input `/site/src/start/**/*`. `common::stand` stays for setup's tests, its header naming them alone. `nix/tests/quick-start.nix` goes, `nix/tests/default.nix` imports it no longer, and `nix/moon.yml`'s `test` loses `/site/src/start/**/*`. `treefmt.nix` loses `site/src/start/.shellcheckrc` from its excludes and `site/src/start/**/*.toml` from taplo's includes (`each-tracked-file-has-a-formatter`: no file is left unclaimed, since the folder goes).

The quick start's last test ran a change from crew's records through the runner, the set's Flume and the set's sluice to `main`. It goes with the steps: the runner's seams with the set's Flume and sluice stay in `tests/family.rs` (`logic-is-tested-as-units-and-few-tests-run-the-binary`), and each command crew's skill runs is tested in its own tool, as the decision says.

### Decision 6: What names the steps is rewritten to name the line

- `site/docs/site-design.md`: the row `Start` says the quick start is one line a reader gives their coding agent, naming crew's setup skill, which the site publishes from crew's tree, with what to bring, the agent's steps with what each asks, and a short guide to the drive's first planning cycle, changing with crew's skill and crew's planning cycle; the section "The quick start" says Decisions 1 to 4 in its own form; the row `Step` goes, and "Sixteen types" reads "Fifteen types".
- `site/CLAUDE.md`: the bullet on the steps says the quick start is the one line naming crew's setup skill, which the site publishes from crew's tree at the release the shell pins, that the repository holds no copy of its words and no test reads them, citing `the-quick-start-is-one-line-a-person-gives-their-agent` and `no-task-reads-markdown`.
- README's "Installing with nix": the quick start is one line a person gives their coding agent, naming crew's setup skill, for an Apple silicon Mac.
- `install.sh`'s stop on Linux names `services.boomdrive` as the module a NixOS machine's own flake imports, and no quick start (the install spec still holds: it names `services.boomdrive` and exits 2).
- Comments that cite the steps (`start.astro`, `content.config.ts`, `check-site.sh`, `site.css`, the three `moon.yml`) say what now stands.

### Claims this design relies on and departs from

Relies on: `the-quick-start-is-one-line-a-person-gives-their-agent`, `a-host-that-runs-crew-takes-the-boomdrive-crew-flake`, `no-task-reads-markdown`, `an-example-a-test-checks-is-a-file-of-its-own` (the line is set from the route, so no test holds a copy to a file), `our-fleets-names-appear-only-on-measurement-and-field-note-pages`, `the-glossary-is-the-sites-one-vocabulary` (the console's agent, not crew's role name, since the glossary's `operator` is the reader), `the-site-is-served-under-boomdrive-and-links-through-url`, `tools-at-their-pinned-versions`, `each-tracked-file-has-a-formatter`, `a-tasks-key-names-only-files-the-commit-holds`, `a-test-tasks-key-changes-only-with-what-its-tests-read`, `the-one-install-is-a-script-that-adds-the-set-from-the-flake`.

The agent's steps and the guide to the first planning cycle keep to `the-quick-start-is-one-line-a-person-gives-their-agent`: the reader's one step is still the line, since the list says what the agent does and the guide says what the reader tells and answers, and neither asks the reader to type a command; and the steps, one line each in the site's words, are no second copy of the skill's words.

Departs from:

- `the-quick-start-is-one-line-a-person-gives-their-agent`'s Outcome, which lists "an Apple silicon Mac or a NixOS machine" to bring: the page names an Apple silicon Mac alone, since the one skill the line names sets up a Mac and stops on NixOS (crew's host-setup spec). The page names NixOS when crew's skill sets it up, as content work.
- `a-change-to-what-the-site-shows-is-content-work`, for the page's first words in its new form: the specs say what the lede, the line, the agent's steps and the first planning cycle hold, and the page cannot be built without them, so this change writes them once (Decision 1). Every later word is the content kind's.

Sections of `site/docs/site-design.md` relied on: the site map, "The quick start", the content model's types; this change rewrites the first and the third's row and the second whole (Decision 6), carrying out the decision above.

## Risks / Trade-offs

- [The site's pin of crew lags crew's skill] → The skill reads crew's newest release itself, so a lagging skill still installs the newest crew; its words move when the pin moves, by one chore (Decision 3).
- [The page's list of the agent's steps, or its guide, drifts from crew's skill or crew's planning cycle] → The list is one line for each step and names no command, so a reworded step leaves it true; the chore that moves the shell's pin reads the skill's steps against the list, and a step added or taken away is content work, which the site design's row `Start` names as changing with crew's skill.
- [The site's pin and the set's pin of crew differ] → They serve two things: the set's package for hosts that take Boomdrive's flake, and the skill's words on the site. The planned bolt takes the set's pin away.
- [The skill's words are checked by nothing here] → By the decision, as crew's own design says; crew's tree holds them, and `site:test` proves the site serves a file at the address.
- [GitHub Pages serves `.md` with a type an agent's fetch shows as text] → It is text; Claude Code's fetch reads it as the page. The endpoint's header holds in `astro dev` and `astro preview`, where Pages' own type does not apply.
- [The end-to-end test from crew's records to `main` goes] → The runner's seams stay in `tests/family.rs`; the runner itself is on its way out (`a-host-has-no-runner`).

## Migration Plan

None on a host. A reader of the old page finds the line in its place. Once the bolt lands, `pages` publishes the page and the skill; the person tries the line on the published site, which is the unit's preview (`a-units-proof-is-its-gate-and-its-preview`). To roll back, revert the landing; `pages` publishes the steps again.
