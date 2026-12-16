# Verify: boomdrives-publish-and-pages-install-no-nix

Verified on `change/boomdrives-publish-and-pages-install-no-nix` at `d901831a`, against `bolt/boomdrive-publishes-and-builds-its-pages-without-nix`, on 2026-12-16.

Outcome: the checks pass, every task is done, the change passes OpenSpec's strict check, and the work meets each requirement and scenario of its spec. The change is ready to archive.

## The checks

`sluice exec bolt/boomdrive-publishes-and-builds-its-pages-without-nix`, run once with no command: **passed**, 4 tasks, with 4 results recorded under their keys for `d901831`. sluice read the bolt at `80f5d60` and ran the checks that the branch's changes affect:

- `root:format`: 864 files, 0 changed.
- `nix:lint`: passed.
- `site:check`: `astro check`, 33 files, 0 errors, 0 warnings, 0 hints.
- `site:workflow`: actionlint, passed. sluice found no recorded result for it or for `site:check` and ran both again. Both passed.

The bolt's gate is `check-static`. It runs no test, so `site:test` (`site/check-site.sh`) did not run in this stage. The work holds the scenarios that `site:test` proves, as read below. Its section on the workflow `pages` was also run alone, under macOS's `/bin/sh`, with no build. It printed each of its eight pass lines and no failure.

## OpenSpec

- `openspec instructions apply --change boomdrives-publish-and-pages-install-no-nix --json`: state `all_done`. All 3 tasks are done (1.1, 1.2, 2.1).
- `openspec validate boomdrives-publish-and-pages-install-no-nix --strict`: "Change 'boomdrives-publish-and-pages-install-no-nix' is valid".

## The spec against the work

### site

#### The workflow pages publishes main's site (modified)

- **The workflow's trigger.** `.github/workflows/pages.yml` runs on a push to `main` with the paths `site/**`, `.github/workflows/pages.yml` and `devenv.lock`, and on `workflow_dispatch`. Its concurrency is the group `pages` with `cancel-in-progress: false`. `check-site.sh`'s `want_on` holds that block whole, and its pass and fail lines name the site, the workflow and `devenv.lock`.
- **The workflow's build.** The job `build` runs `bun install --frozen-lockfile` and then `bun run build`, each with `working-directory: site`. The build's `env` holds `ASTRO_TELEMETRY_DISABLED: '1'` and `BOOMDRIVE_CREW_SKILL: ${{ steps.crew.outputs.skill }}`. The job uploads `site/dist` with `actions/upload-pages-artifact`, and the job `deploy` deploys it to `github-pages`. The permissions, the concurrency and the job `deploy` are unchanged. `check-site.sh` matches each of these lines once, and two `working-directory: site` lines. Its check that no `run:` line runs a check of the gate's is unchanged and passes.
- **The workflow's lint.** `site:workflow` passed in the checks above.

#### The workflow pages installs no Nix (added)

- **No Nix in the workflow.** No step uses `cachix/install-nix-action` or `cachix/cachix-action`, and no step runs `nix` or `devenv`. `cachix`, `nix` and `devenv` appear only in comments, and as the file name `devenv.lock`. `check-site.sh` takes the comments out of the workflow's lines and fails on a line that names `cachix` or runs `nix` or `devenv` as a command. The regular expression was tried on single lines. It flags `run: nix profile add nixpkgs#devenv`, `run: devenv shell -- moon run site:build` and `uses: cachix/install-nix-action@…`. It does not flag `- devenv.lock`, the `jq … devenv.lock` line or `run: bun run build`.

#### The workflow pages takes bun and Node.js at the shell's pins (added)

- **The shell's bun and Node.js.** The workflow takes `oven-sh/setup-bun@0c5077e51419868618aeaa5fe8019c62421857d6 # v2.2.0` with `bun-version: 1.4.2`, and `actions/setup-node@8fccf151e3ba8038c300f83b40c8fd1e94f9c5ce # v7.2.0` with `node-version: 24.20.0`. `devenv.nix` pins `bunVersion = "1.4.2"` and `nodeVersion = "24.20.0"`. `check-site.sh`'s `pins` reads both files and prints nothing for the tree's workflow. It also checks that each action is pinned by a commit of forty hexadecimal digits. On GitHub, the tag `v2.2.0` of `oven-sh/setup-bun` and the tag `v7.2.0` of `actions/setup-node` each name the commit the workflow pins. bun v1.4.2's Linux build and Node.js v24.20.0's Linux build are both published.
- **A pin that moved in one file.** The case copies the workflow into a scratch folder with `bun-version: 0.0.0` and runs `pins` on it. The case fails unless `pins` prints exactly "bun: the workflow's bun-version is 0.0.0, and devenv.nix's bunVersion is 1.4.2". The run printed that line. `pins` treats Node.js in the same way, by `node-version` and `nodeVersion`.

#### The workflow pages publishes crew's skill at the shell's pin (added)

- **The skill at devenv.lock's revision.** The step `id: crew` reads `devenv.lock`'s `.nodes.crew.locked` owner, repository and revision with `jq`. Then it fetches `plugin/skills/setting-up-crew/SKILL.md` from `https://raw.githubusercontent.com/<owner>/<repo>/<rev>/` with `curl --fail --silent --show-error --location --retry 3 --create-dirs` into `$RUNNER_TEMP/setting-up-crew/SKILL.md`, and writes `skill=<path>` to `$GITHUB_OUTPUT`. The build's `BOOMDRIVE_CREW_SKILL` is that output. The workflow's `defaults.run.shell` is `bash`, which GitHub runs with `-eo pipefail`, so a failed fetch fails the step. `devenv.lock` locks `boomdrivedev/crew` at `316bbad0e703ef2f8c9c01bdd2a3c587cc6579d5`. crew's repository is public, and the skill at that revision answers 200. `boomdrivedev/site-theme`, from which `bun.lock` takes `@agentplot/site-theme`, is public too. `check-site.sh` matches the step's id, the line that reads `.nodes.crew.locked` of `devenv.lock`, the fetch from `raw.githubusercontent.com` with `--fail`, and the skill's path, each once.

### The words that name the shell

The comments of `site/moon.yml`'s tasks `build` and `test` say that the devenv shell or the workflow `pages` gives `BOOMDRIVE_CREW_SKILL`. So do `site/src/pages/start/setting-up-crew/SKILL.md.ts`'s head comment and its error where the variable is unset. Each says the variable comes from crew's tree at the revision `devenv.lock` pins. `root:format` changed no file.

## Claims

- The work relies on `nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages@0d6f717edaec`, accepted, and on `tools-at-their-pinned-versions@274efe1244ff`.
- The decision `boomdrives-pages-job-takes-the-shells-bun-and-node-by-their-setup-actions-and-installs-no-nix` is proposed in Boom (`dc4d102b8db2`, entry 5799), as the proposal and design say. It waits on a person's accept. The workflow's head comment cites it.
- Unchanged, as the proposal says: `.github/workflows/publish.yml`, `.github/workflows/cache.yml`, `.config/sluice.toml`, `.config/timber.toml`, `devenv.nix`, `devenv.yaml`, `devenv.lock` and `site:install`.
