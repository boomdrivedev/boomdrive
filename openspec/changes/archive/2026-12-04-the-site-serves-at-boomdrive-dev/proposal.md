# Proposal

## Why

The user holds `boomdrive.dev` in Cloudflare, and Boomdrive's site still serves at `https://boomdrivedev.github.io/boomdrive/`. The accepted decision `boomdrive-dev-serves-the-site-at-its-apex-and-each-live-stage-at-a-name-under-it` puts the site at the domain's apex, over HTTPS, from GitHub Pages, with a small Alchemy program of boomdrive's own that declares the site's address. The accepted rule `the-site-is-served-at-boomdrive-dev-and-links-through-url` builds the site for the root of `boomdrive.dev`. The user asked for it on 2026-12-04: "let's get a boomdrive.dev dns setup too. i have the domain setup on cloudflare" (signal `2026-12-04-boomdrive-planner-32b9fe35/01-boomdrive-dev-dns`).

The change carries out the open question of `site/docs/site-design.md`, "The domain for Boomdrive?", and its Decisions' "The domain is still open". It changes where the site is served and how its links are built, and no words, figure or diagram of a page, so it is no content work (`a-change-to-what-the-site-shows-is-content-work`).

## What Changes

- **BREAKING** for a reader's bookmark only: the site is built for the root of `boomdrive.dev`, not under `/boomdrive/`. `site/astro.config.mjs` names the site `https://boomdrive.dev` with no base. Every link still goes through `url()` in `site/src/lib/url.ts`. GitHub Pages leads each old address at `boomdrivedev.github.io/boomdrive/` to the same page at `boomdrive.dev`.
- `site:test` holds the built pages to the root: no link or asset under `/boomdrive/` or protocol-relative, no link to the site's own old `github.io` address but the family's entries that `@agentplot/site-theme` draws, and no page or component of `site/src/` that writes a link as a bare root path. The quick start's masthead link is `/start/`.
- A new moon project, `site-address` at `site-address/`, holds the Alchemy program that declares the site's address. Its one stage, `boomdrive-dev`, declares in the zone `boomdrive.dev` the four A records and four AAAA records that GitHub's Pages documentation gives for an apex domain, and a CNAME record for `www.boomdrive.dev` to `boomdrivedev.github.io`, none of them through Cloudflare's proxy. It declares the Pages site's custom domain, `boomdrive.dev` with HTTPS enforced, by a resource of its own over GitHub's Pages API.
- The project's apply, `site-address:apply`, is the user's, run from their Mac. It is in no layer and never runs in a gate or CI. It signs in to Cloudflare by Alchemy's own profile, gives the program the user's GitHub token from their `gh` login, and keeps the program's state, which holds no secret, in the user's state folder, outside every tree and every clone of the host.
- The project's checks are one task each: `format`, `lint` and `typecheck`, tagged `check-fast` and `check-static`, and `test`, tagged `check-fast`. Its packages are installed with no network, from the packages the devenv shell fetches by flume's `site/packages.nix`, as the site's are.
- The devenv shell pins `gh`, which the apply reads the user's token from, as it pins git, and turns Alchemy's telemetry off.
- A commit that changes only `site-address/` is in no release's notes and bumps no version, as a commit that changes only the site is: `cliff.toml` leaves it out.
- The repository's words that name the site's address, the root's and the site's `CLAUDE.md`, the site's `README.md`, `openspec/config.yaml`'s context, `site/docs/site-design.md` and the comments of `site/astro.config.mjs`, `site/src/lib/url.ts` and `.github/workflows/pages.yml`, name `https://boomdrive.dev`.

## Capabilities

### New Capabilities

- `site-address`: the Alchemy program that declares where Boomdrive's site is served, `boomdrive.dev`'s records in Cloudflare and the Pages site's custom domain on GitHub, its moon project and checks, and its apply, which only the user runs.

### Modified Capabilities

- `site`: the site is served at the root of `boomdrive.dev`, not under `/boomdrive/`, and `site:test` holds its built pages and its sources to that root.
- `quick-start`: the quick start is served at `/start/`, and every page's masthead links `/start/` as `Start`.
- `merge-gate`: the tasks tagged `check-static` include `site-address:format`, `site-address:lint` and `site-address:typecheck`.
- `releases`: a commit that changes only `site-address/` releases nothing, as one that changes only `site/` releases nothing.

## Impact

- `site/astro.config.mjs`, `site/src/lib/url.ts`, `site/check-site.sh`, `site/moon.yml`'s comments, `.github/workflows/pages.yml`'s comments.
- New: `site-address/` (the program, its GitHub Pages resource, its apply script, its tests, `package.json`, `bun.lock`, `tsconfig.json`, `moon.yml`), and its entry in `.moon/workspace.yml`.
- `devenv.nix` (the program's packages and `gh`), `check-toolchain.sh`, `treefmt.nix`, `.gitignore` and the root's `moon.yml` (`root:format`'s inputs), `crates/boomdrive/tests/rules.rs` (the static tasks), and `cliff.toml` and `check-releases.sh` (the site's paths).
- Packages: `alchemy` and `@alchemy.run/cloudflare` at `2.0.0-beta.88`, and `effect` and `@effect/platform-node` at `4.2.0`, the versions the cloud's program runs.
- Outside the tree, at the user's apply after the landing: the zone `boomdrive.dev`'s records in Cloudflare, and the custom domain of the Pages site of `boomdrivedev/boomdrive`. The cloud's names, `staging.boomdrive.dev` and `app.boomdrive.dev`, and the Boomdrive App's settings are boomdrive-cloud's and the user's, not this change's.
