# quick-start Specification

## Purpose
Boomdrive's quick start, the site's page `/start/`, which takes a stranger with nothing of the family installed, on an Apple silicon Mac or a NixOS machine, to a drive whose agents build and land a change, each step's text a file the page shows as it stands and a test of the gate runs as it stands (record 0043; site.7, site.8).

## Requirements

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

### Requirement: The quick start is one line for a coding agent

The site SHALL serve the quick start at `/start/` at the root of `boomdrive.dev`, titled `Quick start`, linked from the masthead's sections as `Start`. It SHALL open on a lede that says what the reader brings: an Apple silicon Mac, a GitHub account and Claude Code. Then it SHALL show the line in one block of its own, then the agent's steps, then the guide to the drive's first planning cycle, each a section of its own. The page SHALL hold no script.

#### Scenario: The page in its order

- **WHEN** `site:test` reads `site/dist/start/index.html`
- **THEN** it holds the lede, then the line's block, then two sections, each opening on a heading and holding a numbered list, in that order, and no `script` element

#### Scenario: Reached from the masthead

- **WHEN** `site:test` reads any built page
- **THEN** its masthead links `/start/` as `Start`

### Requirement: The page lists the agent's steps in order, with what each asks

The first section after the line SHALL list, as one numbered list in their order, the steps that crew's setup skill takes. At each step that asks something of the reader, it SHALL say what: their Mac's password in macOS's own dialog, a sign-in, a Claude plan where they have none, or their choices. It SHALL ask the reader to run no command.

#### Scenario: The agent's steps as one numbered list

- **WHEN** `site:test` reads the built quick start
- **THEN** the first section after the line's block opens on a heading and holds a numbered list and no `code` element

### Requirement: The page asks only what the reader alone can do

Each thing that the page's steps ask of the reader SHALL be an act that only the reader can do, and each sign-in one that the reader finishes in the browser. No step SHALL ask the reader to write a tool's file (`the-quick-start-is-one-line-a-person-gives-their-agent`).

#### Scenario: What the steps ask

- **WHEN** the built quick start's list of the agent's steps is read
- **THEN** its steps ask for the Mac's password, the sign-ins, a Claude plan and the choices alone, and the agent installs the tools and writes the flake

### Requirement: The page names each choice that the reader makes

The step that asks the choices SHALL name each one, with the agent's proposal for it: the drive's state repository, the Claude account's name and the host that review links open on. On a Mac that is not connected to a Boomdrive Cloud account, it SHALL also name the drive's repositories and its name. On a connected Mac, it SHALL say that the account's page keeps those two.

#### Scenario: The choices on the page

- **WHEN** the built quick start's list of the agent's steps is read
- **THEN** one step asks the choices, and gives the drive's repositories and name as the reader's on a Mac that is not connected, and as the account's on one that is

### Requirement: The page ends on a guide to the drive's first planning cycle

The last section SHALL be a short guide, as one numbered list, to the drive's first planning cycle once the drive is up: where the drive's console is, telling it what to build, approving the bolt the drive's planner proposes, answering the review of its units, and the bolt landing on the repository's main branch. It SHALL ask the reader to run no command.

#### Scenario: The first planning cycle as one numbered list

- **WHEN** `site:test` reads the built quick start
- **THEN** the second section after the line's block is the page's last, and it opens on a heading and holds a numbered list and no `code` element

### Requirement: The line names crew's setup skill at its address on the site

The line SHALL be one line that the reader pastes into Claude Code, which asks it to set crew up on this Mac by crew's setup skill. It SHALL name the skill, `setting-up-crew`, and the skill's full address on the site, `https://boomdrive.dev/start/setting-up-crew/SKILL.md`, which SHALL be the address where the built site holds the skill.

#### Scenario: The line and its address

- **WHEN** `site:test` reads the built quick start's line and lists the built site
- **THEN** the line's block holds one line, which names `setting-up-crew` and `https://boomdrive.dev/start/setting-up-crew/SKILL.md`, and the built site holds `start/setting-up-crew/SKILL.md`

### Requirement: The site publishes crew's setup skill as crew's tree holds it

The site SHALL publish, at `/start/setting-up-crew/SKILL.md`, the file `plugin/skills/setting-up-crew/SKILL.md` of crew's tree at the release the devenv shell pins, as it stands. The shell SHALL fetch that tree outside the gate's sandbox and give the file's path as `BOOMDRIVE_CREW_SKILL`. The build SHALL fail, naming the variable, where it names no file. The site's sources SHALL hold no copy of the skill.

#### Scenario: Published from the shell's pin

- **WHEN** `site:test` lists the site that `site:build` built in the devenv shell
- **THEN** `site/dist/start/setting-up-crew/SKILL.md` stands and is not empty, and the test reads none of its words

#### Scenario: No copy in the site's sources

- **WHEN** `site:test` lists `site/src` and `site/public`
- **THEN** no file there is named `SKILL.md`
