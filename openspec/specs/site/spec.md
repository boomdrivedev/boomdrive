# site Specification

## Purpose
Boomdrive's site, `site/`: the Method, its field notes and the fleet's measurements, an Astro site that is a moon project of its own, checked in the gate's sandbox from packages the devenv shell fetches outside it, served at `https://boomdrive.dev` from a Cloudflare Worker of its own, to which timber deploys each version that lands on `main` (records 0025 and 0038; site.1 to site.7; core.7, core.8).

## Requirements

### Requirement: The site is a moon project of its own

`.moon/workspace.yml` SHALL list the project `site` at `site/`, its language TypeScript. Each of its tasks SHALL declare its inputs, `/devenv.nix`, `/devenv.lock` and `/.prototools` among them, so a candidate that changes none of the site's inputs replays the site's checks (core.7).

#### Scenario: The project's tasks run

- **WHEN** `moon run site:check` runs from the repository's root
- **THEN** moon finds the project `site` at `site/` and runs its task there

### Requirement: Each of the site's checks is one task

The site's check-fast tasks SHALL be one check each: `check`, Astro's type check; `build`, the site built into `site/dist`; and `test`, the site's tests. Its `install`, `vocab` and `archive` tasks SHALL be in no layer, run as the tasks, the gates and the shell's scripts that need them ask. No task of the site's SHALL read a Markdown file of the site's but its type check and its build, Astro's own reading of its content (core.7; record 0049).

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

### Requirement: The content kind and a place's site are the repository's

The repository's `.config/flume.toml` SHALL declare the `content` kind, each of its stages' prompts a file under `site/docs/prompts/`, resolved against the declaration's own folder. `.config/sluice.toml` SHALL hold a `web` port for every checkout and run `site-stop` at a release where a site was served, and its release command SHALL exit zero where nothing was served, with the devenv shell or without it (site.5).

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

### Requirement: The site is a component that timber publishes

`.config/timber.toml` SHALL declare the `[[component]]` `site`, with the tag `prefix` `site-v` and the one output `boomdrive-site.tar.gz`, a `file` that `site:archive` makes. Its paths SHALL be `site/**`, `.prototools` and `devenv.lock`, which hold every file the archive is built from (`a-site-is-a-component-that-timber-publishes-and-applies@49a3c060963d`, `a-components-paths-hold-every-file-its-release-is-built-from`).

#### Scenario: The component

- **WHEN** the nix project's test reads `.config/timber.toml` as TOML
- **THEN** the component `site` gives that prefix, that output, the projection `file` for it and those three paths, and `[build.outputs."boomdrive-site.tar.gz"]` gives the task `site:archive`

#### Scenario: A component that misses a file the archive is built from

- **WHEN** a copy of the policy gives the component `site` the paths `site/**` and `.prototools` alone
- **THEN** the nix project's publish case names `site` and `devenv.lock`

### Requirement: One task builds the site into one archive

`site:archive` SHALL install the packages that `site/bun.lock` locks, build the site and write `dist/boomdrive-site.tar.gz` at the repository's root, its one declared output, with the site's files at the archive's root. It SHALL need no devenv shell, no Nix and no Node.js, since the pool gives it proto's tools alone. Its inputs SHALL be the component's paths.

#### Scenario: The task

- **WHEN** `site:test` reads `site/moon.yml`
- **THEN** the task `archive` declares `/dist/boomdrive-site.tar.gz` as its one output, reads `/site/**/*` less what git ignores there, `/.prototools` and `/devenv.lock`, and carries no layer's tag

### Requirement: The archive holds the whole site

`site:archive` SHALL fail, naming each file that is missing or empty, unless its archive holds a page for each file of `site/src/pages`, each file of `site/public`, the diagrams among them, `404.html` and `start/setting-up-crew/SKILL.md`. What it asks for SHALL be read from the site's sources, so a page or a diagram added later is asked for too. `site:test` SHALL hold the built site to the same.

#### Scenario: The built site

- **WHEN** `site:test` packs the built site and reads the archive
- **THEN** it holds every page, every diagram, `404.html` and the skill, and nothing is named

#### Scenario: An archive that lacks a file

- **WHEN** an archive lacks `about/index.html`, `diagrams/one-shell.svg`, `404.html` or `start/setting-up-crew/SKILL.md`, or holds one of them empty
- **THEN** the reading fails, naming that file

#### Scenario: A page of a collection

- **WHEN** an archive holds `fleet/index.html` and no page under `fleet/` for a measurement
- **THEN** the reading fails, naming `fleet/[id]`

### Requirement: The archive holds crew's skill at the revision devenv.lock pins

`site:archive` SHALL fetch `plugin/skills/setting-up-crew/SKILL.md` of crew's tree at the owner, repository and revision that `devenv.lock` pins for the input `crew`, and SHALL give the build that file's path as `BOOMDRIVE_CREW_SKILL`, so the site publishes the skill of the release that the devenv shell pins. The task SHALL fail where the file cannot be fetched or is empty.

#### Scenario: The skill's address

- **WHEN** `site:test` gives the skill's script a lock that pins `crew` at the owner `o`, the repository `r` and the revision `abc`
- **THEN** it asks for `https://raw.githubusercontent.com/o/r/abc/plugin/skills/setting-up-crew/SKILL.md` and writes the bytes of the answer as they stand

#### Scenario: A skill that cannot be fetched

- **WHEN** the answer is a 404, or holds no byte
- **THEN** the script exits other than zero, names the address, and leaves no file

#### Scenario: A lock with no crew

- **WHEN** the lock holds no input `crew`
- **THEN** the script exits other than zero, naming `crew`, and asks for nothing

### Requirement: The archive is built with the shell's bun

`.prototools` SHALL pin `bun` at the version that `devenv.nix` pins as `bunVersion`, so the pool builds the archive, and timber's job deploys it, with the bun that the devenv shell checks the site with (`tools-at-their-pinned-versions`).

#### Scenario: One version

- **WHEN** `site:test` reads `.prototools` and `devenv.nix`
- **THEN** the two versions of bun are the same

#### Scenario: A pin that moved in one file

- **WHEN** `site:test` reads a `.prototools` whose `bun` is `0.0.0`
- **THEN** it fails, naming bun, `0.0.0` and `devenv.nix`'s version

### Requirement: Each version of the site goes live as it lands

`.config/timber.toml` SHALL declare the installation `live` of the component `site`. It SHALL follow `beta`, run in GitHub Actions under the setup `proto`, and deploy through `cloudflare_workers` from the folder `site`, with the archive `boomdrive-site.tar.gz` and the credential `cloudflare-sites` as `CLOUDFLARE_API_TOKEN` (`boomdrives-own-sites-deploy-to-cloudflare-workers-through-timber@239a34727949`). No other workflow SHALL build or deploy the site.

#### Scenario: The installation

- **WHEN** the nix project's test reads `.config/timber.toml` as TOML
- **THEN** `installations.site` holds `live` alone, with that channel, `runs`, setup and target

#### Scenario: An installation that waits for stable

- **WHEN** a copy of the policy gives `installations.site.live` the `channel` `stable`
- **THEN** the nix project's channels case names `site.live` and `beta`

#### Scenario: No workflow of the site's own

- **WHEN** `site:test` lists `.github/workflows/`
- **THEN** it holds no `pages.yml`, and no workflow there names `actions/deploy-pages`

### Requirement: The site's Worker holds the apex and www

`site/wrangler.jsonc` SHALL name the Worker `boomdrive-site`, and SHALL give it `boomdrive.dev` and `www.boomdrive.dev` as its custom domains and no other route, so that Cloudflare writes the two names' records and no file of this repository declares a record of the zone (`boomdrive-dev-serves-the-site-at-its-apex-and-production-at-app@b3ed5bb15f6f`). It SHALL name no account. The site's lockfile SHALL fix the wrangler that deploys it.

#### Scenario: The Worker

- **WHEN** `site:test` reads `site/wrangler.jsonc` and `site/package.json`
- **THEN** the configuration's `name` is `boomdrive-site`, its `routes` are the two names, each with `custom_domain` true, it holds no `account_id`, and the package pins `wrangler` at an exact version

### Requirement: Every address leads to the apex over https

The Worker SHALL answer a request for `www.boomdrive.dev`, or one over `http`, with a 301 to the same path and query at `https://boomdrive.dev`, and SHALL serve every other request from the site's files. An address with no file SHALL answer 404 with the site's own `404.html`. `site:test` SHALL ask the Worker itself, run in Cloudflare's runtime on the built site.

#### Scenario: The apex

- **WHEN** `https://boomdrive.dev/`, `/start/` and `/start/setting-up-crew/SKILL.md` are asked for
- **THEN** each answers 200 with the bytes of its file

#### Scenario: www

- **WHEN** `https://www.boomdrive.dev/start/?a=b` is asked for
- **THEN** it answers 301 to `https://boomdrive.dev/start/?a=b`

#### Scenario: http

- **WHEN** `http://boomdrive.dev/start/` is asked for
- **THEN** it answers 301 to `https://boomdrive.dev/start/`

#### Scenario: An address with no page

- **WHEN** `https://boomdrive.dev/no-such-page` is asked for
- **THEN** it answers 404 with the bytes of `404.html`
