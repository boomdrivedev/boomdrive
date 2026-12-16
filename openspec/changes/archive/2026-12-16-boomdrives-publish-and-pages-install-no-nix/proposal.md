# Proposal

## Why

The job `build` of `.github/workflows/pages.yml` installs Nix on a GitHub-hosted runner, takes devenv's cache, adds devenv and builds the site in the devenv shell. The site is no Nix package, and a GitHub-hosted runner gets Nix only in a job that builds Nix packages (`nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages@0d6f717edaec`, which names a pages job that installs Nix as a break). So the pages job gets bun, Node.js, the site's packages and crew's setup skill without Nix, and builds the site that `site:build` proves.

This carries out two parts of `site/docs/site-design.md`: its Decisions, the site served by GitHub Pages at `boomdrive.dev`, and its quick start, the skill that is crew's, published as it stands from the release the devenv shell pins.

## What Changes

- The job `build` installs no Nix and enters no devenv shell: no `cachix/install-nix-action`, no `cachix/cachix-action`, no `nix profile add` and no `devenv shell`.
- `oven-sh/setup-bun` gives the job bun at `devenv.nix`'s `bunVersion`, and `actions/setup-node` gives it Node.js at `devenv.nix`'s `nodeVersion`, each pinned by its commit as the workflow's other actions are. `site:test` fails where the workflow's two versions and `devenv.nix`'s differ (`tools-at-their-pinned-versions@274efe1244ff`).
- The job reads the revision of crew that `devenv.lock` pins for the input `crew`, fetches `plugin/skills/setting-up-crew/SKILL.md` of crew's tree at that revision, and gives the build its path as `BOOMDRIVE_CREW_SKILL`, as the devenv shell does. So the site publishes the skill of the release the shell pins.
- The job installs `site/bun.lock`'s packages with `bun install --frozen-lockfile` in `site/`, and builds with the command of `site:build`, `bun run build` in `site/`, with Astro's telemetry off. It uploads `site/dist` as before. The job `deploy`, the permissions and the concurrency do not change.
- The workflow runs on a push to `main` that changes `site/`, the workflow itself or `devenv.lock`, which pins crew's tree, and when it is dispatched. A change to `devenv.nix`, `devenv.yaml` or `flake.lock` alone no longer starts it: a move of a pin in `devenv.nix` moves the workflow's version with it, and a move of crew's tag moves `devenv.lock`.
- `site:install` in the gate and in the shell does not change: it installs with no network from the packages that flume's `site/packages.nix` fetches (`flumes-site-installs-its-packages-with-no-network@e3fb1b26996e`).
- boomdrive's publish stays as it is. The workflow `publish` is not one step of timber's action in this change. That waits for a timber release whose publish runs no build tool (`a-publish-runs-no-build-tool@7a55a947d341`) and for a timber-action release that installs it. It also waits for verdicts of the flake's and the library's output tasks on each landing, and for their cache entries in timber's store.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `site`: the workflow `pages` builds the site with no Nix. It takes bun and Node.js at `devenv.nix`'s pins and crew's skill at `devenv.lock`'s revision. It installs `bun.lock`'s packages from the registry and runs on a push that changes the site, itself or `devenv.lock`.

## Impact

- `.github/workflows/pages.yml`: its head comment, its paths and the steps of the job `build`.
- `site/check-site.sh`: the workflow's checks, and `site/moon.yml`'s comments on `build` and `test`.
- `site/src/pages/start/setting-up-crew/SKILL.md.ts`: its head comment and its error's words, which name the workflow beside the shell.
- Boom: the decision `boomdrives-pages-job-takes-the-shells-bun-and-node-by-their-setup-actions-and-installs-no-nix`, proposed with this change, as boom's pages job has it (`booms-pages-job-takes-the-shells-bun-by-setup-bun-and-installs-no-nix`, proposed).
- Unchanged: `.github/workflows/publish.yml`, `.github/workflows/cache.yml`, `.config/sluice.toml`, `.config/timber.toml`, `devenv.nix`, `devenv.yaml`, `devenv.lock`, `site:install` and the site's other tasks.
