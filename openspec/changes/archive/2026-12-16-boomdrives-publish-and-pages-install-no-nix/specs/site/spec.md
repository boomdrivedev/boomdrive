# Spec Delta

## MODIFIED Requirements

### Requirement: The workflow pages publishes main's site

The workflow `pages` SHALL run on a push to `main` that changes `site/`, itself or `devenv.lock`, and when dispatched, one run at a time, none cancelled. It SHALL install `site/bun.lock`'s packages, build the site with `site:build`'s command, upload `site/dist` as the Pages artifact, and deploy it to `github-pages`. It SHALL run no other check, since `main` holds only what sluice's gate passed.

#### Scenario: The workflow's trigger

- **WHEN** `site:test` reads the workflow `pages`
- **THEN** it runs on a push to `main` limited to `site/**`, `.github/workflows/pages.yml` and `devenv.lock`, and on `workflow_dispatch`, in the concurrency group `pages` with no run cancelled

#### Scenario: The workflow's build

- **WHEN** `site:test` reads the workflow `pages`
- **THEN** it runs `bun install --frozen-lockfile` and then `bun run build` in `site/`, the build with Astro's telemetry off, uploads `site/dist`, deploys to `github-pages`, and runs no check of the gate's

#### Scenario: The workflow's lint

- **WHEN** `moon run site:workflow` runs
- **THEN** actionlint reports nothing in `.github/workflows/pages.yml`

## ADDED Requirements

### Requirement: The workflow pages installs no Nix

No step of the workflow `pages` SHALL install Nix, take a Nix cache, or run `nix` or `devenv`, since the site is no Nix package and a GitHub-hosted runner gets Nix only in a job that builds Nix packages (`nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages`).

#### Scenario: No Nix in the workflow

- **WHEN** `site:test` reads the workflow `pages`, its comments left out
- **THEN** no line names `cachix`, and no line runs the command `nix` or the command `devenv`

### Requirement: The workflow pages takes bun and Node.js at the shell's pins

The workflow `pages` SHALL take bun at the version that `devenv.nix` pins as `bunVersion` and Node.js at the one it pins as `nodeVersion`, each by its setup action pinned by its commit, so the job builds with the tools the devenv shell builds with (`tools-at-their-pinned-versions`).

#### Scenario: The shell's bun and Node.js

- **WHEN** `site:test` reads the workflow `pages` and `devenv.nix`
- **THEN** the workflow's `bun-version` is `devenv.nix`'s `bunVersion`, its `node-version` is `devenv.nix`'s `nodeVersion`, and each setup action is pinned by a commit of forty hexadecimal digits

#### Scenario: A pin that moved in one file

- **WHEN** `site:test` reads a workflow `pages` whose `bun-version` or `node-version` differs from `devenv.nix`'s
- **THEN** it fails, naming the tool, the workflow's version and `devenv.nix`'s

### Requirement: The workflow pages publishes crew's skill at the shell's pin

The workflow `pages` SHALL fetch `plugin/skills/setting-up-crew/SKILL.md` of crew's tree at the owner, repository and revision that `devenv.lock` pins for the input `crew`, and SHALL give the build that file's path as `BOOMDRIVE_CREW_SKILL`, so the site publishes the skill of the release the devenv shell pins. The step SHALL fail where the file cannot be fetched.

#### Scenario: The skill at devenv.lock's revision

- **WHEN** `site:test` reads the workflow `pages`
- **THEN** one step reads the input `crew`'s locked owner, repository and revision from `devenv.lock`, fetches `plugin/skills/setting-up-crew/SKILL.md` of that tree with a fetch that fails on an error, and the build step's `BOOMDRIVE_CREW_SKILL` is that step's file
