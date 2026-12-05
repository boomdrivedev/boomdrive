# Spec Delta

## MODIFIED Requirements

### Requirement: The quick start is one page of a Mac's steps and NixOS's

The site SHALL serve the quick start at `/start/`, titled `Quick start`, linked from the masthead's sections as `Start`. It SHALL open on the words of `src/content/pages/start.md`, then show the section `On a Mac` and the section `On NixOS`, each holding its steps in their order, numbered from 1. Every step SHALL be on the page with no script, and the page SHALL hold no script of its own.

#### Scenario: The page and its two ways

- **WHEN** `site:test` reads `site/dist/start/index.html`
- **THEN** it holds the lede, then the section `On a Mac` with each Mac step numbered in order, then the section `On NixOS` with each NixOS step numbered in order, and no `script` element

#### Scenario: Reached from the masthead

- **WHEN** `site:test` reads any built page
- **THEN** its masthead links `/start/` as `Start`
