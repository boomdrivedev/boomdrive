# quick-start Specification

## Purpose
Boomdrive's quick start, the site's page `/start/`: one line a person gives their coding agent, naming crew's setup skill, `setting-up-crew`, which the site publishes from crew's tree at the release the devenv shell pins, with what the person brings and what the agent asks of them (Boom: `the-quick-start-is-one-line-a-person-gives-their-agent`; site.7).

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

The site SHALL serve the quick start at `/boomdrive/start/`, titled `Quick start`, linked from the masthead's sections as `Start`. It SHALL open on the words of `src/content/pages/start.md` before their first section, which say what the reader brings: an Apple silicon Mac, a GitHub account and Claude Code. Then it SHALL show the line in one block of its own, then those words' sections, which say what the agent asks of the reader. The page SHALL hold no script.

#### Scenario: The page in its order

- **WHEN** `site:test` reads `site/dist/start/index.html`
- **THEN** it holds the lede, then the line's block, then a section with a heading, in that order, and no `script` element

#### Scenario: Reached from the masthead

- **WHEN** `site:test` reads any built page
- **THEN** its masthead links `/boomdrive/start/` as `Start`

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
