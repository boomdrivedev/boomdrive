# Proposal

## Why

GitHub Pages serves `boomdrive.dev`, from a workflow that builds and deploys the site by steps of its own. The person chose on 2026-12-16 to serve each of Boomdrive's own sites from a Cloudflare Worker of its own, deployed by timber (`boomdrives-own-sites-deploy-to-cloudflare-workers-through-timber@239a34727949`, `boomdrive-dev-serves-the-site-at-its-apex-and-production-at-app@b3ed5bb15f6f`), and most of the tools' sites are already served that way.

It carries out the decision "Served at `boomdrive.dev`" of `site/docs/site-design.md`, whose words it brings up to date.

## What Changes

- The site is a second component of timber's policy, `site`. Its versions are tagged `site-v<version>`, and its one output, `boomdrive-site.tar.gz`, is the built site in one archive.
- A new task, `site:archive`, builds that archive in sluice's pool, and every branch's gate requires it. It fetches crew's setup skill at the revision that `devenv.lock` pins, so `/start/setting-up-crew/SKILL.md` is served as today.
- A new installation, `live`, follows `beta`. timber's `cloudflare_workers` deploys each version to the Worker `boomdrive-site`, which holds `boomdrive.dev` and `www.boomdrive.dev` as custom domains. So a change to the site goes live when it lands on `main`.
- `www.boomdrive.dev` still sends a visitor on to the same page at the apex, and `http` to `https`, as GitHub Pages does today. The Worker holds a script of a few lines for it, since a Worker with files alone cannot tell its names apart.
- An address with no page answers with a page of the site's own, `404.html`, in place of GitHub's.
- The archive's build fails unless the archive holds each page, each diagram, `404.html` and crew's skill.
- The workflow `.github/workflows/pages.yml` goes, with its lint `site:workflow` and its tests.
- **BREAKING** The program `site-address/` goes, with its checks, its packages in the devenv shell and its spec. `moon run site-address:apply` exists no more.
- The notes of a version of the site leave out the two sections that speak of a host's move and of the set's tools.

No mail record and nothing at `app.boomdrive.dev` is touched, and the site still holds no price (`each-products-site-holds-no-price-and-the-cloud-serves-its-pricing@2b4994ae66c5`).

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `site`: timber publishes the site as a component and deploys it to a Worker of its own; the workflow `pages` and its lint go.
- `site-address`: retired. Every requirement is removed.
- `merge-gate`: each branch also requires `site:archive`, which the pool runs, and the static tasks lose those of `site-address` and `site:workflow`.
- `releases`: the policy declares two components, `flake` and `site`, a version of the site counts on its own verdict, and the site's paths lose `site-address/` and the workflow.
- `flake-channels`: the site's installation follows `beta`, and no installation of the flake does.

## Impact

- **Files**: `.config/timber.toml`, `.config/sluice.toml`, `.prototools`, `.moon/workspace.yml`, `cliff.toml`, `devenv.nix`, `treefmt.nix`, `moon.yml`, `.gitignore`, `site/`, the tests in `nix/tests/`, `crates/boomdrive/tests/rules.rs`, `check-releases.sh`, and the documents that name the workflow or the program.
- **Dependencies**: the site takes wrangler, which timber's apply runs from the site's lockfile. `.prototools` pins bun, for the pool and for timber's job.
- **Outside this repository** (design, Migration Plan): the GitHub environment `live` with its deploy key, and nine records of the zone that the person deletes by hand just before the deploy. The site is away for some minutes. This work goes to `main` only at ops' word.
