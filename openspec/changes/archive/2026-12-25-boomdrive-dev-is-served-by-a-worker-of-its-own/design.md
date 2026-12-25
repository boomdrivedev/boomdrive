# Design

## Context

See proposal.md for why. What shapes the approach:

- timber's policy, `.config/timber.toml`, declares one component, `flake`, whose two files sluice's pool builds under the setup `["nix", "proto"]`. A publish takes them from timber's store and builds nothing.
- flume, boom, sluice, timber, headwater and millpond each declare a component `site` and an installation `live` on `cloudflare_workers`. `flume.boomdrive.dev`, `sluice.boomdrive.dev` and `boom.boomdrive.dev` answer from Cloudflare today.
- This site differs from theirs in one thing: its build needs crew's setup skill, a file of another repository, which the devenv shell gives as `BOOMDRIVE_CREW_SKILL`. The pool has no devenv shell.
- `timber.yml` already passes `TIMBER_CREDENTIALS`, so the workflow does not change.
- The zone `boomdrive.dev` holds nine records that lead the apex and `www` to GitHub.
- `wrangler deploy` refuses a custom domain at a name that has a record it did not make, also with the override: `Hostname 'timber.dev' already has externally managed DNS records` (code 100117, run 51715441113 of `boomdrivedev/timber`).
- GitHub Pages answers `www` and `http` with a 301 to the same path at `https://boomdrive.dev`, and an address with no page with GitHub's own 404.

Claims relied on: `boomdrives-own-sites-deploy-to-cloudflare-workers-through-timber@239a34727949`, `boomdrive-dev-serves-the-site-at-its-apex-and-production-at-app@b3ed5bb15f6f`, `a-site-is-a-component-that-timber-publishes-and-applies@49a3c060963d`, `a-components-paths-hold-every-file-its-release-is-built-from`, `a-bolts-merge-builds-the-same-files-as-a-merge-into-main`, `a-workflow-runs-the-repositorys-tasks-with-the-tools-the-tree-pins`, `a-github-environment-that-holds-a-key-admits-the-default-branch-alone`, `tools-at-their-pinned-versions` and `the-quick-start-is-one-line-a-person-gives-their-agent`. The design makes no rule that guides other work, so it proposes no claim.

## Goals / Non-Goals

**Goals:**

- The site is built once, in the pool, and the archive that the gate built is the one that goes live.
- The files that name the site's way out, the policies, the tests and the documents, say one thing.

**Non-Goals:**

- A preview of each bolt's site. Point 7 of `boomdrives-own-sites-deploy-to-cloudflare-workers-through-timber` gives each site a second installation, on `alpha/*` in staging's account. The brief names the live one alone, and no tool's site has the other yet, so this change departs from that point and leaves it for a change of its own.
- What a page shows. That is content work (`a-change-to-what-the-site-shows-is-content-work`). The one page this change adds is `404.html` (D6), which the Worker's configuration names.
- An `llms.txt`. The site has none.
- Any record of the zone, the mail records among them, and `app.boomdrive.dev`.

## Decisions

### D1. The site is a component beside the flake

```toml
[[component]]
name = "site"
outputs = ["boomdrive-site.tar.gz"]
paths = ["site/**", ".prototools", "devenv.lock"]
prefix = "site-v"
projections = { "boomdrive-site.tar.gz" = "file" }

[build.outputs."boomdrive-site.tar.gz"]
task = "site:archive"

[installations.site.live]
channel = "beta"
runs = { ci = "github-actions" }
setup = "proto"

[installations.site.live.target.cloudflare_workers]
folder = "site"
archive = "boomdrive-site.tar.gz"
credentials = { CLOUDFLARE_API_TOKEN = "cloudflare-sites" }
```

The file is named for Boomdrive, since the repositories of a drive publish files under one space of names. `cloudflare-sites` is the credential's name in the tools' policies. `signers.forge` and `[acceptance]` gain the verdict of `site:archive`.

`devenv.lock` is among the paths because it pins crew's revision. It moves for other inputs too, and each move then makes a version of the site with the same pages. The workflow `pages` ran on the same file. Not taken: a pin of crew's in `site/`, which would be a second one to keep equal.

`.prototools` and `devenv.lock` are in both components, as `.prototools` is in the tools'. `check-component.sh` still holds each tracked file to exactly one of the flake's paths and `exclude_paths`. `exclude_paths` keeps `site/**` and `policies/**`, and its comment says that they are the paths the flake does not version.

### D2. One script builds the archive

`site:archive` runs `site/scripts/archive.sh`, which in order:

1. fetches crew's skill into a scratch folder, by D3's script;
2. runs `bun install --frozen-lockfile --production`, which leaves wrangler out;
3. runs `bun ./node_modules/astro/bin/astro.mjs build`, with the skill's path and Astro's telemetry off;
4. writes `dist/boomdrive-site.tar.gz` at the repository's root with `tar -C dist .`, and runs `site/scripts/archive-holds.ts` on it.

`archive-holds.ts <archive>` reads what the archive must hold from the site's sources: a page for each file of `src/pages`, one page at least for each `[id]` page that has something to show, each file of `public/`, the diagrams among them, `404.html` and `start/setting-up-crew/SKILL.md`. It names each file that is missing or empty. A page or a diagram that is added later is held with no change here. `site:test` runs it on an archive of the built site, and on copies that each lack one of these.

bun runs Astro's program itself, so no Node.js is asked for. This was tried on this tree with no `node` on `PATH`: all 12 pages and the skill were built. The root's `/dist` is where the flake's outputs go, and git and `root:format` already leave it out. The task shares the mutex `astro` with `check` and `build`, which write the same folders.

Not taken: an archive made from `site:build`. That task installs from a cache that only the devenv shell gives.

### D3. The skill is fetched by a script of the site's

`site/scripts/crew-skill.ts <lock> <file>` reads `nodes.crew.locked` from the lock and fetches the file from `raw.githubusercontent.com`. It writes the file only once the answer is good and holds a byte. Its work is a function that takes the fetch as an argument, so `site:test` proves it with no network. bun is on the pool, and `jq` is only on some runners.

`src/pages/start/setting-up-crew/SKILL.md.ts` keeps reading `BOOMDRIVE_CREW_SKILL`, so the shell's build and the pool's take the skill one way. Its error and its comment name the task in place of the workflow.

### D4. bun is pinned in `.prototools`

`bun = "1.4.2"`, `devenv.nix`'s `bunVersion`. The pool's setup and the installation's both install it. `site:test` holds the two versions equal, as it held the workflow's. In the shell, proto then puts `~/.bun/bin`, a person's own global tools, before the pinned ones, so `devenv.nix` drops that folder from `PATH` again, as Headwater's does.

### D5. The Worker, and how `www` leads to the apex

```jsonc
{
  "$schema": "./node_modules/wrangler/config-schema.json",
  "name": "boomdrive-site",
  "main": "worker/www.ts",
  "compatibility_date": "2026-12-01",
  "routes": [
    { "pattern": "boomdrive.dev", "custom_domain": true },
    { "pattern": "www.boomdrive.dev", "custom_domain": true }
  ],
  "assets": {
    "binding": "ASSETS",
    "run_worker_first": true,
    "not_found_handling": "404-page"
  }
}
```

A Worker with files alone cannot do it. Its `_redirects` file takes no rule for a host: Cloudflare's documentation lists domain-level redirects as unsupported, and wrangler skips a rule whose source is a full address. So `worker/www.ts` runs before the files. It answers a request for `www.boomdrive.dev`, or over `http`, with a 301 to the same path and query at `https://boomdrive.dev`, and hands every other request to the files.

`site:test` starts the Worker in Cloudflare's own runtime, by wrangler's `unstable_startWorker` on the built site and on a loopback port, and asks each name for real answers. No test deploys.

wrangler is `4.176.0`, a development dependency, the version in the tools' lockfiles. The devenv shell's packages come from the same lockfile, so they take it too. Biome formats the configuration, by a pattern `site/*.jsonc` in `treefmt.nix`.

Not taken: a redirect rule of the zone. It is one more record of the zone that no file of this repository would hold, and the deploy's key reaches no rule of a zone. Not taken: the same pages at both names, which gives each page two addresses.

### D6. The page 404.html

`src/pages/404.astro` is a page in the site's own layout that says that there is no page at the address and links the home page. Astro writes it to `dist/404.html`, and `not_found_handling` serves it with the status 404.

### D7. The notes of the site's versions

timber renders each component's notes under the one `cliff.toml`. Its template ends with `Moving a host` and `Tools`, which are the flake's. The template leaves both out where the version starts with `site-v`. This was tried with git-cliff on a scratch history. `tag_pattern` stays `^v…`, so `release-preview`, `root:commits` and the workflow `cache` read no tag of the site's.

### D8. What goes

- `pages.yml`, `site:workflow`, and the parts of `check-site.sh` that read the workflow.
- `site-address/` whole, its project in `.moon/workspace.yml`, its packages and `ALCHEMY_TELEMETRY_DISABLED` in `devenv.nix`, its patterns in `treefmt.nix`, `moon.yml`, `.gitignore` and `cliff.toml`, its case in `check-releases.sh`, and its tasks in the rules test.

The program is deleted. Nobody runs its apply or its destroy: the person deletes its nine records by hand (Migration Plan).

## Risks / Trade-offs

- [The deploy's token reaches every Worker of production's account] → The claim accepts it. The token is in the environment `live`, which admits `main` alone.
- [The first apply fails while the nine records stand] → It is planned. The site stays up on Pages until they go.
- [The site is away from the delete to the end of the next deploy, some minutes] → The first apply has already uploaded the Worker and its files, and the second is started at once.
- [A program that still declares the nine records makes them again at its next apply, and the names break or its apply fails] → No program declares them by then. This change removes this repository's, and ops makes sure of the cloud's program before the delete.
- [Every request runs the script, and Cloudflare counts each one, where files alone are free] → The script is a few lines and the site is small.
- [The pool's build needs GitHub and the npm registry] → So did the workflow, and the tools' archives do.

## Migration Plan

This work goes to `main` only at ops' word. No task of this change does a step below, since each is on a live system.

1. The key stands. The GitHub environment `live` of `boomdrivedev/boomdrive`, which admits `main` alone, holds the secret `TIMBER_CREDENTIALS` with the line `cloudflare-sites=<the token>`. This is the form that `timber-action@v1` reads, v1.2.1 on 25 December, and the other sites use it. The environment does not exist today.
2. ops says the word, and the bolt lands on `main`. The publish names the first version of the site, `beta` takes it, and its deploy uploads the Worker.
3. That deploy fails, and on nothing but the two names: code 100117. Any other failure is mended first, while Pages still serves the site.
4. The person deletes the nine records by hand, on ops' card. The site is away from here.
5. The deploy runs again at once, by a dispatch of the workflow `timber` for the component `site` and the environment `live`. The Worker takes both names, and Cloudflare writes their records and certificates. The site is back.
6. The proof: `https://boomdrive.dev/` answers 200 with `server: cloudflare` and the page of the newest merge. `https://www.boomdrive.dev/start/?a=b` answers 301 to `https://boomdrive.dev/start/?a=b`. An address with no page answers 404 with the site's page. `/start/setting-up-crew/SKILL.md` answers with crew's skill at `devenv.lock`'s revision.

**The nine records that go**, each of `boomdrive.dev`:

| Name | Type | Value |
|---|---|---|
| `boomdrive.dev` | A | `185.199.108.153` |
| `boomdrive.dev` | A | `185.199.109.153` |
| `boomdrive.dev` | A | `185.199.110.153` |
| `boomdrive.dev` | A | `185.199.111.153` |
| `boomdrive.dev` | AAAA | `2606:50c0:8000::153` |
| `boomdrive.dev` | AAAA | `2606:50c0:8001::153` |
| `boomdrive.dev` | AAAA | `2606:50c0:8002::153` |
| `boomdrive.dev` | AAAA | `2606:50c0:8003::153` |
| `www.boomdrive.dev` | CNAME | `boomdrivedev.github.io` |

**The records that stay**, every other one of the zone:

- `app.boomdrive.dev`, production's.
- Each tool's own name: `boom`, `flume`, `headwater`, `millpond` and `sluice` under `boomdrive.dev`, and any other that a tool's Worker holds by then.
- Any mail record: MX, and the TXT and CNAME records of SPF, DKIM and DMARC. Public DNS showed no MX and no TXT at the apex on 25 December. One that the zone shows stays all the same.

To go back once the names have moved: `beta` is moved back to the version before. To go back to Pages: this change is reverted, the Worker's two custom domains are removed, and the nine records of the table are made again.
