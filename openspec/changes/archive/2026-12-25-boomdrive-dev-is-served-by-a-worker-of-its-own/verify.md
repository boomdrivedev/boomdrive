# Verify

The verify stage of `boomdrive-dev-is-served-by-a-worker-of-its-own`, on `change/boomdrive-dev-is-served-by-a-worker-of-its-own` at `df8d0ca67`, cut from `bolt/boomdrives-site-is-served-from-cloudflare` at `03fcc0839`.

**Outcome: the checks pass. Every task is done, the change is valid, and the work meets every requirement and scenario of its specs.** Two things are proven only later: `site:archive` in the pool, and the live site (see "What this stage did not prove").

## The checks

`sluice exec bolt/boomdrives-site-is-served-from-cloudflare` ran once on `df8d0ca67` and exited 0: `passed: 42 tasks (36 replayed)`, `recorded 6 results under their keys for df8d0ca`. A replayed task is one whose inputs an earlier run had already passed.

| project | result |
|---|---|
| `boomdrive` | 1028 tests passed, 1 skipped; the count, 25 passed |
| `boomdrive-control`, `boomdrive-crew`, `boomdrive-hosted`, `boomdrive-versions` | 49, 214, 235 and 11 tests passed |
| `nix` | format, lint, typecheck, mac-sh, test (`every case holds`) and set-lists |
| `root` | format, workflow, install, licenses, commits, releases, component, openspec (39 specs and 1 open change valid) |
| `site` | install, check, build, test |
| `policies`, `examples`, `models` | every task passed |

sluice left out `root:release-install` and `nix:release-versions`, which run only in the pool `forge`.

## OpenSpec

- `openspec instructions apply --change boomdrive-dev-is-served-by-a-worker-of-its-own --json`: 19 tasks, 19 complete, 0 remaining.
- `openspec validate boomdrive-dev-is-served-by-a-worker-of-its-own --strict`: `Change 'boomdrive-dev-is-served-by-a-worker-of-its-own' is valid`.

## The specs

### site

| requirement | what holds it |
|---|---|
| The site is a component that timber publishes | `.config/timber.toml`; `nix/tests/publish.nix`, "The site's component" and "A component that misses a file the archive is built from" |
| One task builds the site into one archive | `site/moon.yml`'s `archive` and `site/scripts/archive.sh`, which calls bun alone; `site:test` holds its output, its inputs and that it has no tag |
| The archive holds the whole site | `site/scripts/archive-holds.ts`; `site:test` passes the built site, and has five spoiled copies fail, each naming its file alone |
| The archive holds crew's skill at the revision devenv.lock pins | `site/scripts/crew-skill.ts`; `site:test` holds the address, the bytes, a 404, an empty answer and a lock with no `crew` |
| The archive is built with the shell's bun | `.prototools` and `devenv.nix` both give 1.4.2; `site:test` holds them equal, and names a planted `0.0.0` |
| Each version of the site goes live as it lands | `installations.site.live`; `nix/tests/channels.nix`, "The site goes live from beta" and "A site that waits for stable is named"; `site:test` finds no `pages.yml` and no `actions/deploy-pages` |
| The site's Worker holds the apex and www | `site/wrangler.jsonc`; `site:test` holds the name, the two custom domains, no `account_id` and wrangler at an exact version |
| Every address leads to the apex over https | `site/worker/www.ts`; `site/check-worker.mjs` asks the Worker in Cloudflare's runtime for the apex, `www` and an address with no page. The answer to `http://boomdrive.dev` is asked of the script itself, since wrangler's local proxy rewrites that redirect; `http://www.boomdrive.dev` is asked in the runtime |
| Each of the site's checks is one task (modified) | `site/moon.yml`: `check`, `build` and `test` in `check-fast`; `install`, `vocab` and `archive` in no layer; `workflow` gone |

The four removed requirements of the workflow `pages` are met by its absence: `.github/workflows/pages.yml` and `site:workflow` are gone.

`archive-holds.ts` leaves `notes/[id].astro` out by name, since every note may be a draft, as the one note is today. A ready note that failed to build would not be named. Design D2 asks for a page only where a collection has something to show, so this holds today.

### releases

| requirement | what holds it |
|---|---|
| The notes of a version of the site name no host and no tool | `cliff.toml`'s template; `root:releases` renders `site-v0.1.1` and `v0.1.1` from one history |
| A commit of the site or the policy library alone is in no notes of the flake | `exclude_paths`, `site/**` and `policies/**`; three cases of `root:releases` |
| The flake is one component of timber's policy | `publish.nix` admits `flake` and `site` alone, and names a planted `runner` |
| The component's paths are every path but the site's and the policy library's | `root:component` on the tree, and `root:releases`' six cases of `check-component.sh` |
| A version of the flake counts on main's provenance and the pool's verdicts | `signers.forge` and `[acceptance]` hold the three checks; `publish.nix` |
| The pool pushes a version's files to timber's store | the push step of `.github/workflows/sluice.yml`, unchanged but for its comment; `nix:test` |
| Each output of the flake is a file that its moon task makes | `[build.outputs]`; `publish.nix` |

### flake-channels, merge-gate and site-address

- **flake-channels**: `site.live` alone follows `beta` and nothing gives an `after`. `channels.nix` still names a planted `flake.host-b`.
- **merge-gate**: the rules tests `every_branch_requires_the_layers_the_flakes_lists_and_a_versions_files` and `the_static_checks_are_each_projects_format_lint_and_type_check` hold the seven checks, their places and systems, and the static tasks.
- **site-address**: all 11 requirements are removed, and so is the program, with its project, its packages in the shell and its patterns. Outside `openspec/`, no tracked file names `site-address`.

## What this stage did not prove

- **`site:archive` did not run in this stage.** sluice read its checks from the bolt at `03fcc0839`, whose policy does not name the task yet. The apply stage ran it in this place: `dist/boomdrive-site.tar.gz` is there, with each page, `404.html` and a skill byte for byte the devenv shell's. Its first run on GitHub comes with the merge.
- **Nothing was deployed.** The GitHub environment `live`, its key and the zone's nine records are steps of the design's Migration Plan, on ops' word.
