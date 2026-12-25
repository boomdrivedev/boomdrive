# Tasks

Each check runs in the devenv shell, as `devenv shell -- <command>`. No task deploys, touches a record of the zone, or runs the apply or the destroy of `site-address/`.

## 1. The site builds its archive with proto's tools alone

- [x] 1.1 `.prototools` pins `bun = "1.4.2"`. In `site/check-site.sh`, the test that held the workflow's bun and Node.js to `devenv.nix` holds `.prototools`' bun to `bunVersion`, with the planted case of `0.0.0`, and `devenv.nix`'s comment on the two versions says so. Check: `sluice exec main -- moon run site:test`.
- [x] 1.2 `site/scripts/crew-skill.ts` fetches crew's skill at the lock's revision (design D3). `site/check-site.sh` proves the spec's three scenarios of it, by a fetch of the test's own and no network: the address and the bytes, a 404 and an empty answer, and a lock with no `crew`. Check: `sluice exec main -- moon run site:test`.
- [x] 1.3 `site/scripts/archive.sh` and the task `site:archive` build `dist/boomdrive-site.tar.gz` at the repository's root (design D2), in no layer and with the mutex `astro`. The page `SKILL.md.ts` names the task in place of the workflow, in its comment and its error. `site/check-site.sh` reads the task's output, inputs and missing tag from `site/moon.yml`, and `site:test` names `moon.yml`, `scripts/**/*` and `/devenv.lock` among its inputs. Check: `sluice exec main -- moon run site:archive`, and `sluice exec main -- moon run site:test`.
- [x] 1.4 `site/src/pages/404.astro` is the page for an address with no page (design D6). `site/scripts/archive-holds.ts` names each file that an archive should hold and does not, and `site/scripts/archive.sh` runs it on what it packed. `site/check-site.sh` proves the three scenarios of "The archive holds the whole site". Check: `sluice exec main -- moon run site:test`, and `sluice exec main -- moon run site:archive`.

## 2. The site's Worker

- [x] 2.1 `site/package.json` takes `wrangler` `4.176.0` as a development dependency, and `site/bun.lock` locks it. Check: in a shell entered anew, `sluice exec main -- moon run site:install` installs every package with no network.
- [x] 2.2 `site/wrangler.jsonc` and `site/worker/www.ts` are as design D5 gives them, and `treefmt.nix` gives `site/*.jsonc` to Biome. `site/check-site.sh` proves the scenario "The Worker", and `site:test` names the file among its inputs. Check: `sluice exec main -- moon run site:test`, and `treefmt --ci site/wrangler.jsonc`.
- [x] 2.3 `site/check-worker.mjs`, which `site/check-site.sh` runs, starts the Worker on the built site and proves the four scenarios of "Every address leads to the apex over https". The comments of `site/astro.config.mjs` and `site/src/lib/url.ts` say that the site's Worker serves it. Check: `sluice exec main -- moon run site:test`.

## 3. timber publishes the site and deploys it

- [x] 3.1 `.config/timber.toml` declares the component `site`, its output's task and the verdict of `site:archive` in `signers.forge` and `[acceptance]` (design D1). `nix/tests/publish.nix` admits `site` beside `flake`, names any other, and gains the cases of the `site` spec's "The site is a component that timber publishes", the one of a component without `devenv.lock` among them. Its cases of the signers and the acceptance hold three checks. Check: `sluice exec main -- moon run nix:test`.
- [x] 3.2 `.config/timber.toml` declares `installations.site.live` (design D1). `nix/tests/channels.nix` holds that `site.live` alone follows `beta`, still names a `flake.host-b` that does, and gains the cases of the `site` spec's "Each version of the site goes live as it lands", the one of `stable` among them. Check: `sluice exec main -- moon run nix:test`.
- [x] 3.3 `.config/sluice.toml` requires `site:archive` of `bolt/*` and of `main`, on `linux-x64`, and `[place]` puts it in `forge`. Its comments and the comment of the push step in `.github/workflows/sluice.yml` speak of the three files, and no other line of the workflow changes. The rules test in `crates/boomdrive/tests/rules.rs` holds the seven checks, the place and the system. Check: `sluice exec main -- moon run boomdrive:test-files -- --test rules every_branch_requires_the_layers_the_flakes_lists_and_a_versions_files`.
- [x] 3.4 `cliff.toml`'s template leaves `Moving a host` and `Tools` out of the notes of a tag that starts with `site-v` (design D7). `check-releases.sh` gains the two scenarios of "The notes of a version of the site name no host and no tool". Check: `sluice exec main -- moon run root:releases`.

## 4. The workflow pages goes

- [x] 4.1 `.github/workflows/pages.yml` and the task `site:workflow` are gone. `site/check-site.sh` no longer reads the workflow, and holds that `.github/workflows/` has no `pages.yml` and names no `actions/deploy-pages`; `site:test` names `/.github/workflows/**/*` among its inputs. Check: `sluice exec main -- moon run site:test`.

## 5. The program site-address goes

- [x] 5.1 `site-address/` is deleted, with its project in `.moon/workspace.yml` and its lines in `.gitignore`, `moon.yml` and `treefmt.nix`. `cliff.toml`'s `exclude_paths` holds `site/**` and `policies/**` alone, and its comment and those of `check-component.sh` and `.config/timber.toml` say that they are the paths the flake does not version. `check-releases.sh` loses its case of a change to the site's address alone. Check: `sluice exec main -- moon run root:component` and `sluice exec main -- moon run root:releases`.
- [x] 5.2 `devenv.nix` loses `siteAddressPackages`, `BOOMDRIVE_SITE_ADDRESS_PACKAGES` and `ALCHEMY_TELEMETRY_DISABLED`. Check: `devenv shell -- sh -c 'test -z "${BOOMDRIVE_SITE_ADDRESS_PACKAGES:-}${ALCHEMY_TELEMETRY_DISABLED:-}"'` exits 0.
- [x] 5.3 The rules test's list of static tasks loses `site:workflow` and the three of `site-address`. Check: `sluice exec main -- moon run boomdrive:test-files -- --test rules the_static_checks_are_each_projects_format_lint_and_type_check`.

## 6. The documents say how the site is served

- [x] 6.1 `CLAUDE.md` and `README.md` say that the policy declares two components, that the pool builds three files, that `cache` is the one workflow beside `timber.yml` that departs from the rule, that the site is a Worker that timber deploys from `beta`, and that a landing of the site alone makes a version of the site and none of the flake. They name neither `site-address` nor `pages.yml`, and `CLAUDE.md`'s table of layers and list of projects lose both. Check: `! grep -nE 'site-address|pages\.yml|site:workflow' CLAUDE.md README.md`.
- [x] 6.2 `site/CLAUDE.md`, `site/README.md`, the decision "Served at `boomdrive.dev`" and the line above it in `site/docs/site-design.md`, and the site's paragraph in `openspec/config.yaml` say the same. Check: `! grep -nE 'site-address|pages\.yml|workflow .?pages|GitHub Pages' site/CLAUDE.md site/README.md site/docs/site-design.md openspec/config.yaml`.
- [x] 6.3 The Purpose of `openspec/specs/site/spec.md` says that the site is served at `https://boomdrive.dev` from a Worker of its own that timber deploys, and names no old address and no workflow `pages`. No requirement of the file is edited, since the archive writes those. Check: `sluice exec main -- check-openspec`.

## 7. The whole gate

- [ ] 7.1 The bolt's whole gate passes on the change. Check: `sluice exec bolt/boomdrives-site-is-served-from-cloudflare`.
