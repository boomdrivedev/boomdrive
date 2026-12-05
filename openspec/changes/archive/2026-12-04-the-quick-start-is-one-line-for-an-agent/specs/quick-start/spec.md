# Spec Delta

## ADDED Requirements

### Requirement: The quick start is one line for a coding agent

The site SHALL serve the quick start at `/boomdrive/start/`, titled `Quick start`, linked from the masthead's sections as `Start`. It SHALL open on a lede that says what the reader brings: an Apple silicon Mac, a GitHub account and Claude Code. Then it SHALL show the line in one block of its own, then the agent's steps, then the guide to the drive's first planning cycle, each a section of its own. The page SHALL hold no script.

#### Scenario: The page in its order

- **WHEN** `site:test` reads `site/dist/start/index.html`
- **THEN** it holds the lede, then the line's block, then two sections, each opening on a heading and holding a numbered list, in that order, and no `script` element

#### Scenario: Reached from the masthead

- **WHEN** `site:test` reads any built page
- **THEN** its masthead links `/boomdrive/start/` as `Start`

### Requirement: The page lists the agent's steps in order, with what each asks

The first section after the line SHALL list, as one numbered list in their order, the steps that crew's setup skill takes. At each step that asks something of the reader, it SHALL say what: their Mac's password in macOS's own dialog, a sign-in, a Claude plan where they have none, or their choices. It SHALL ask the reader to run no command.

#### Scenario: The agent's steps as one numbered list

- **WHEN** `site:test` reads the built quick start
- **THEN** the first section after the line's block opens on a heading and holds a numbered list and no `code` element

### Requirement: The page ends on a guide to the drive's first planning cycle

The last section SHALL be a short guide, as one numbered list, to the drive's first planning cycle once the drive is up: where the drive's console is, telling it what to build, approving the bolt the drive's planner proposes, answering the review of its units, and the bolt landing on the repository's main branch. It SHALL ask the reader to run no command.

#### Scenario: The first planning cycle as one numbered list

- **WHEN** `site:test` reads the built quick start
- **THEN** the second section after the line's block is the page's last, and it opens on a heading and holds a numbered list and no `code` element

### Requirement: The line names crew's setup skill at its address on the site

The line SHALL be one line that the reader pastes into Claude Code, which asks it to set crew up on this Mac by crew's setup skill. It SHALL name the skill, `setting-up-crew`, and the skill's full address on the site, `https://boomdrivedev.github.io/boomdrive/start/setting-up-crew/SKILL.md`, which SHALL be the address where the built site holds the skill.

#### Scenario: The line and its address

- **WHEN** `site:test` reads the built quick start's line and lists the built site
- **THEN** the line's block holds one line, which names `setting-up-crew` and `https://boomdrivedev.github.io/boomdrive/start/setting-up-crew/SKILL.md`, and the built site holds `start/setting-up-crew/SKILL.md`

### Requirement: The site publishes crew's setup skill as crew's tree holds it

The site SHALL publish, at `/boomdrive/start/setting-up-crew/SKILL.md`, the file `plugin/skills/setting-up-crew/SKILL.md` of crew's tree at the release the devenv shell pins, as it stands. The shell SHALL fetch that tree outside the gate's sandbox and give the file's path as `BOOMDRIVE_CREW_SKILL`. The build SHALL fail, naming the variable, where it names no file. The site's sources SHALL hold no copy of the skill.

#### Scenario: Published from the shell's pin

- **WHEN** `site:test` lists the site that `site:build` built in the devenv shell
- **THEN** `site/dist/start/setting-up-crew/SKILL.md` stands and is not empty, and the test reads none of its words

#### Scenario: No copy in the site's sources

- **WHEN** `site:test` lists `site/src` and `site/public`
- **THEN** no file there is named `SKILL.md`

## MODIFIED Requirements

### Requirement: The quick start names none of ours

Nothing on the quick start SHALL name a drive or a machine of the fleet's contexts, and the page SHALL present no name of ours as the reader's own (site.7; Boom: `our-fleets-names-appear-only-on-measurement-and-field-note-pages`).

#### Scenario: None of our drives or machines

- **WHEN** `site:test` reads every drive's and machine's name in `site/src/content/contexts/contexts.yaml`
- **THEN** none appears on the built quick start

### Requirement: The page's blocks follow the reader's theme and width

The line's block SHALL take its colours from the page's own tokens, carrying no colour of its own, so it follows light and dark as the page does. It SHALL wrap the line at the page's width, breaking the address where it must, so the whole line reads at phone width and the page never scrolls sideways.

#### Scenario: No colour of its own

- **WHEN** `site:test` reads the built quick start and the site's built stylesheet
- **THEN** the line's block carries no `style` attribute, and the stylesheet's rule for it sets no colour but the page's tokens

#### Scenario: A long line at phone width

- **WHEN** `site:test` reads the site's built stylesheet
- **THEN** the line's block wraps its line, `white-space: pre-wrap`, and breaks a word where it must, `overflow-wrap: anywhere`

## REMOVED Requirements

### Requirement: The quick start is one page of a Mac's steps and NixOS's

**Reason**: The quick start is one line that a person gives their coding agent (Boom: `the-quick-start-is-one-line-a-person-gives-their-agent`), so the page has no steps and no section for each platform.
**Migration**: The page is what the reader brings, the line, the agent's steps and the guide to the drive's first planning cycle, under *The quick start is one line for a coding agent*.

### Requirement: The page shows each step's files as they stand

**Reason**: The page has no step and shows no file; the decision supersedes `each-quick-start-step-is-files-a-gate-test-runs`.
**Migration**: The page shows the line alone, under *The line names crew's setup skill at its address on the site*.

### Requirement: The Mac's install brings the set and what the steps run

**Reason**: The reader runs no install. crew's setup skill runs Boomdrive's one install, `install.sh`, which the gate still tests (the install spec).
**Migration**: None on the site. The install's own cases in `root:install` stay.

### Requirement: The sign-ins are those setup names

**Reason**: The agent runs each sign-in and asks the reader only for the sign-in itself, as crew's setup skill says.
**Migration**: The page says what the agent asks at each step, under *The page lists the agent's steps in order, with what each asks*.

### Requirement: A Mac's Flume files open agents in herdr, where crew's roles answer

**Reason**: No person writes a tool's file by hand. The Mac's own flake, which crew's setup skill writes from crew's template, gives Flume its files through the set's module.
**Migration**: crew's host template and its evaluated cases (crew's host-setup spec).

### Requirement: The Mac's setup sets up the drive as written

**Reason**: The reader runs no `boomdrive setup`. crew's setup skill sets the drive up through the Mac's flake.
**Migration**: `boomdrive setup`'s own tests stay (the setup spec).

### Requirement: NixOS's flake takes the set's module and the drive's file

**Reason**: The page gives no NixOS flake. crew's setup skill sets up an Apple silicon Mac alone, and a NixOS machine's flake is crew's later template.
**Migration**: The set's NixOS module keeps its own evaluated cases.

### Requirement: NixOS's drive file gives the drive to the runner, crew and Flume

**Reason**: The page gives no drive file for NixOS.
**Migration**: The set's NixOS module keeps its own evaluated cases.

### Requirement: NixOS's switch builds the configuration the flake gives

**Reason**: The page gives no switch line. The agent switches the host it sets up.
**Migration**: None.

### Requirement: The state repository is made as setup makes it

**Reason**: The agent makes the drive's state repository through GitHub's API, as crew's setup skill says.
**Migration**: `boomdrive setup`'s own tests stay (the setup spec).

### Requirement: The landing step's files are the ones sluice and Flume land main by

**Reason**: The page gives no landing step's files.
**Migration**: sluice's and Flume's own tests hold their files.

### Requirement: The drive's agents start as setup says

**Reason**: The agent starts the drive's agents, as crew's setup skill says.
**Migration**: `boomdrive setup`'s own tests stay (the setup spec).

### Requirement: A change the drive is given lands

**Reason**: The test ran the quick start's files through the runner, the set's Flume and the set's sluice. The page has no files, and each command that crew's setup skill runs is tested in its own tool.
**Migration**: The runner's tests with the set's Flume and sluice, `crates/boomdrive/tests/family.rs`, stay.

### Requirement: A step is a record its writers keep whole

**Reason**: The page has no step, so the collection `start` and its schema go.
**Migration**: None.

### Requirement: Every file of the quick start's is on its page

**Reason**: `site/src/start/` goes with the steps.
**Migration**: None.
