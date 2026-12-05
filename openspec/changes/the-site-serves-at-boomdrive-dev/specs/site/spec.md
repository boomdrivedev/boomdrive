# Spec Delta

## ADDED Requirements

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

## REMOVED Requirements

### Requirement: The site is served under /boomdrive/

**Reason**: The site moves from its `github.io` project path to the root of `boomdrive.dev` (`boomdrive-dev-serves-the-site-at-its-apex-and-each-live-stage-at-a-name-under-it`), and `the-site-is-served-at-boomdrive-dev-and-links-through-url` supersedes `the-site-is-served-under-boomdrive-and-links-through-url`.

**Migration**: The requirement "The site is served at the root of boomdrive.dev" holds each link at the root. GitHub Pages leads each address under `boomdrivedev.github.io/boomdrive/` to the same page at `boomdrive.dev`, so a reader's old link still reaches its page.
