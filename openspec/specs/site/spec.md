# site Specification

## Purpose
Boomdrive's site, `site/`: the Method, its field notes and the fleet's measurements, an Astro site that is a moon project of its own, checked in the gate's sandbox from packages the devenv shell fetches outside it, served at `https://agentplot.github.io/boomdrive/`, and published from `main` by the workflow `pages` (records 0025 and 0038; site.1 to site.7; core.7, core.8).

## Requirements

### Requirement: The site is a moon project of its own

`.moon/workspace.yml` SHALL list the project `site` at `site/`, its language TypeScript. Each of its tasks SHALL declare its inputs, `/devenv.nix`, `/devenv.lock` and `/.prototools` among them, so a candidate that changes none of the site's inputs replays the site's checks (core.7).

#### Scenario: The project's tasks run

- **WHEN** `moon run site:check` runs from the repository's root
- **THEN** moon finds the project `site` at `site/` and runs its task there

### Requirement: Each of the site's checks is one task

The site's check-fast tasks SHALL be one check each: `check`, Astro's type check; `build`, the site built into `site/dist`; `test`, the site's tests; and `workflow`, actionlint over `.github/workflows/pages.yml`. Its `install` and `vocab` tasks SHALL be in no layer, run as the tasks and the shell's scripts that need them ask. No task of the site's SHALL read a Markdown file of the site's but its type check and its build, Astro's own reading of its content (core.7; record 0049).

#### Scenario: The site's type check

- **WHEN** `moon run site:check` runs
- **THEN** Astro's check reports no error in the site's pages, components or content, every content reference resolving

#### Scenario: The site's build

- **WHEN** `moon run site:build` runs
- **THEN** the site is built into `site/dist`, its content's schemas and references holding

### Requirement: The site's packages are installed with no network

`site:install` SHALL install every package `site/bun.lock` locks from the packages the devenv shell fetched outside the gate's sandbox, given by `BOOMDRIVE_SITE_PACKAGES`, and SHALL reach no registry. The shell SHALL build those packages with flume's `site/packages.nix`, at the tag of flume the flake's lock names, from `site/bun.lock` and `site/package.json` (flume's record 0059).

#### Scenario: Installed in the gate's sandbox

- **WHEN** `site:install` runs in the gate's sandbox, which reaches nothing past the host
- **THEN** it installs every package `site/bun.lock` locks, and `site:check` and `site:build`, which follow it, find each

### Requirement: The workflow pages publishes main's site

The workflow `pages` SHALL run on a push to `main` that changes `site/`, the workflow itself, `devenv.nix`, `devenv.yaml`, `devenv.lock` or `flake.lock`, and when it is dispatched, one run at a time, none cancelled. It SHALL build the site in the devenv shell with `moon run site:build`, upload `site/dist` as the Pages artifact, and deploy it to the `github-pages` environment. It SHALL run no other check, since `main` holds only what sluice's gate passed.

#### Scenario: The workflow's trigger

- **WHEN** `site:test` reads the workflow `pages`
- **THEN** it runs on a push to `main` limited to those paths and on `workflow_dispatch`, in the concurrency group `pages` with no run cancelled

#### Scenario: The workflow's build

- **WHEN** `site:test` reads the workflow `pages`
- **THEN** it runs `devenv shell -- moon run site:build`, uploads `site/dist`, and deploys to `github-pages`

#### Scenario: The workflow's lint

- **WHEN** `moon run site:workflow` runs
- **THEN** actionlint reports nothing in `.github/workflows/pages.yml`

### Requirement: The content kind and a place's site are the repository's

The repository's `.config/flume.toml` SHALL declare the `content` kind, each of its stages' prompts a file under `site/docs/prompts/`, resolved against the declaration's own folder. `.config/sluice.toml` SHALL hold a `web` port for every checkout and name `site-stop` as the command sluice runs at a release, which SHALL exit zero where nothing was served (site.5).

#### Scenario: The kind's prompts

- **WHEN** `site:test` resolves each `prompt` of `[kinds.content]` against `.config/`
- **THEN** each names `site/docs/prompts/content-change.md` or `site/docs/prompts/content-preview.md`, and that file exists

#### Scenario: A release where nothing was served

- **WHEN** `site:test` runs `site-stop` with a state directory that holds no port
- **THEN** it exits zero

### Requirement: The site is served at the root of boomdrive.dev

The site SHALL be built for the root of `https://boomdrive.dev`, each link and asset of its own pages written through `url()` in `site/src/lib/url.ts`, never as a bare root path (`the-site-is-served-at-boomdrive-dev-and-links-through-url`). No page SHALL name boomdrive-web or link the site's old address, and its repository link SHALL be `https://github.com/boomdrivedev/boomdrive` (site.6). The family's entries `@agentplot/site-theme` draws SHALL stand as the theme gives them (record 0040).

#### Scenario: Every link at the root

- **WHEN** `site:test` reads every page of `site/dist`
- **THEN** no `href` or `src` starts with `/boomdrive/` or with `//`

#### Scenario: The old address is gone

- **WHEN** `site:test` reads every page of `site/dist`
- **THEN** no page names `boomdrivedev.github.io/boomdrive` but in the entries `@agentplot/site-theme`'s family gives, its Boomdrive member's `site` and its `hub`

#### Scenario: No bare root path in a page or a component

- **WHEN** `site:test` reads each `.astro` file under `site/src/`
- **THEN** none writes an `href` or a `src` as a quoted path that starts with `/`

#### Scenario: boomdrive-web's name is gone

- **WHEN** `site:test` reads every page of `site/dist`
- **THEN** no page names boomdrive-web but in the entries `@agentplot/site-theme`'s family gives, its Boomdrive member's `site` and its `hub`, and every page that links the site's repository links `https://github.com/boomdrivedev/boomdrive`

### Requirement: Every page's masthead links the app's pricing and sign-up

Every page's masthead SHALL link `Pricing` to `https://app.boomdrive.dev/pricing` and `Sign up` to `https://app.boomdrive.dev/auth/sign-in?product=boomdrive`, the app's sign-up for Boomdrive (`each-products-site-holds-no-price-and-the-cloud-serves-its-pricing`). On a phone both SHALL be in the masthead's menu, which opens with scripts off. `Sign up` SHALL be the masthead's call, in the accent's lighter tone in light and dark, and SHALL not move.

#### Scenario: Every page's masthead

- **WHEN** `site:test` reads every built page
- **THEN** its masthead's sections link `https://app.boomdrive.dev/pricing` as `Pricing`, and its masthead links `https://app.boomdrive.dev/auth/sign-in?product=boomdrive` as `Sign up`

#### Scenario: At a phone's width, with scripts off

- **WHEN** `site:test` reads every built page
- **THEN** the masthead's menu, a `details` element, holds a link `Pricing` to `https://app.boomdrive.dev/pricing` and a link `Sign up` to `https://app.boomdrive.dev/auth/sign-in?product=boomdrive`

#### Scenario: The call in light and dark

- **WHEN** `site:test` reads the built stylesheet
- **THEN** the rule of the masthead's `Sign up` call takes its colour from `--accent-text`, which the stylesheet sets for the light theme and for the dark theme

#### Scenario: The call holds still

- **WHEN** `site:test` reads the built stylesheet
- **THEN** no rule of the masthead's `Sign up` call sets a `transition` or an `animation`, so the call moves for no reader, reduced motion or not

### Requirement: The site holds no price of Boomdrive's

The site SHALL serve no pricing page and no sign-up page of its own, every link named `Pricing` or `Sign up` SHALL lead to `https://app.boomdrive.dev`, and no page SHALL link or name Stripe's address. Boomdrive's plans, their prices and their limits are the app's alone (`the-site-shows-a-product-only-as-a-waitlist`, `no-public-repository-holds-a-price`).

#### Scenario: No pricing or sign-up page of the site's own

- **WHEN** `site:test` lists `site/dist`
- **THEN** it holds no page under `pricing/`, `sign-up/`, `signup/` or `auth/`

#### Scenario: Pricing and Sign up lead to the app

- **WHEN** `site:test` reads every built page
- **THEN** each link whose text is `Pricing` or `Sign up` leads to an address that starts with `https://app.boomdrive.dev/`

#### Scenario: No link to Stripe

- **WHEN** `site:test` reads every built page
- **THEN** no page links or names an address at `stripe.com`
