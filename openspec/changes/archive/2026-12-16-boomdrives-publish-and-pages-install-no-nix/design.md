# Design

## Context

The job `build` of `.github/workflows/pages.yml` runs on `ubuntu-24.04`. It checks out the tree, installs Nix with `cachix/install-nix-action`, takes devenv's cache with `cachix/cachix-action`, adds devenv with `nix profile add nixpkgs#devenv`, and runs `devenv shell -- moon run site:build`. In that shell:

- `site:install` installs `site/bun.lock`'s packages with no network, from the bun cache that flume's `site/packages.nix` builds at the flume tag that `flake.lock` names, given as `BOOMDRIVE_SITE_PACKAGES` (`flumes-site-installs-its-packages-with-no-network`).
- `site:build` runs `bun run build` in `site/` with `ASTRO_TELEMETRY_DISABLED=1`. Astro's bin runs under the shell's Node.js.
- The build publishes crew's setup skill from `BOOMDRIVE_CREW_SKILL`, which `devenv.nix` sets to `plugin/skills/setting-up-crew/SKILL.md` of crew's tree at the input `crew` that `devenv.yaml` names (`v0.73.0`) and `devenv.lock` locks (`boomdrivedev/crew` at `316bbad0`). `src/pages/start/setting-up-crew/SKILL.md.ts` fails the build where the variable names no file.

`devenv.nix` pins bun as `bunVersion = "1.4.2"` and Node.js as `nodeVersion = "24.20.0"`, and asserts nixpkgs' builds against them. `root:toolchain` holds the shell's `bun --version` and `node --version` to the two pins. The site reads no other variable of the shell: `src/lib/url.ts` reads Astro's own `BASE_URL`.

`site:test` (`site/check-site.sh`) reads `pages.yml` line by line as yamlfmt lays it out. It holds the workflow's trigger and concurrency to a whole block, and the build, upload and deploy steps to one line each. Its inputs already hold `/.github/workflows/pages.yml`, `/devenv.nix` and `/devenv.lock`.

Claims this design relies on:

- `nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages`: it names a pages job that installs Nix or enters a shell that Nix builds as a break.
- `a-tool-runs-in-a-workflow-only-as-one-step-of-its-own-action`: it binds a family tool's steps. The pages job runs no family tool, so its setup steps are its own.
- `tools-at-their-pinned-versions`: two files that pin one tool are held equal by a check.
- `the-quick-start-is-one-line-a-person-gives-their-agent` and `no-task-reads-markdown`: the site publishes crew's skill as it stands, and no task reads its words.
- `boomdrives-version-is-git-cliffs-from-its-conventional-commits`: a commit that changes only the site's paths makes no version.

Sections of `site/docs/site-design.md` this design relies on: Decisions ("Served at `boomdrive.dev`", by GitHub Pages) and The quick start ("The skill is crew's, published as it stands", from the release the devenv shell pins).

Boom's pages job builds its site the same way in the change `booms-pages-build-installs-no-nix`. Its decision, `booms-pages-job-takes-the-shells-bun-by-setup-bun-and-installs-no-nix`, is proposed.

## Goals / Non-Goals

**Goals:**

- The pages job builds the site that `site:build` proves, with the bun and Node.js that the shell pins, crew's skill at the shell's pin and no Nix.
- `site:test` fails where the job's bun or Node.js and the shell's pins differ.

**Non-Goals:**

- `site:install`, `site:check`, `site:build` and `site:test` in the gate and in the shell keep how they run. `devenv.nix`, `devenv.yaml` and `devenv.lock` do not change.
- The job `deploy`, the workflow's permissions and concurrency, and the versions of `actions/checkout`, `actions/upload-pages-artifact` and `actions/deploy-pages` do not change.
- `.github/workflows/publish.yml` and `.github/workflows/cache.yml` do not change. The publish's move to one step of timber's action waits on timber and timber-action releases. It also waits on main's gate and the output tasks' cache entries (Migration Plan).

## Decisions

### 1. bun and Node.js come from their setup actions at `devenv.nix`'s pins

The job takes `oven-sh/setup-bun` with `bun-version` and `actions/setup-node` with `node-version`. Each action is pinned by its commit with its release in a comment, as the workflow's other actions are: `oven-sh/setup-bun@0c5077e51419868618aeaa5fe8019c62421857d6 # v2.2.0` and `actions/setup-node@8fccf151e3ba8038c300f83b40c8fd1e94f9c5ce # v7.2.0` (each release's commit, read on GitHub 2026-12-16). `site:test` reads `devenv.nix`'s `bunVersion` and `nodeVersion` lines and fails where the workflow's versions differ. A comment above the two steps names `devenv.nix`'s two pins and `tools-at-their-pinned-versions`.

The job needs Node.js because `site:build` runs `bun run build`, whose script `astro build` runs Astro's bin by its `#!/usr/bin/env node` line. With the shell's Node.js on its `PATH`, the job runs Astro under the Node.js that the gate's build runs it under.

Paths not taken:

- **`moonrepo/setup-toolchain` with proto, then `moon run site:build`.** proto installs every pin of `.prototools`, Rust among them, which the site does not use. Also, `site:install` refuses to run where the devenv shell did not set `BOOMDRIVE_SITE_PACKAGES`.
- **Astro's bin run by bun, `bun ./node_modules/astro/bin/astro.mjs build`, with no Node.js, as boom's job does.** boomdrive's `site:build` runs `bun run build` under the shell's Node.js. The job runs the gate's command with the gate's tools, so it takes Node.js too.
- **`bun-version-file` or `node-version-file`.** Neither action reads `devenv.nix`, and a third file of pins would need its own check.
- **The versions with no check.** Two files would pin one tool and nothing would fail when they differ.

### 2. crew's skill is fetched at `devenv.lock`'s revision

One step, `id: crew`, reads `devenv.lock`'s `.nodes.crew.locked` owner, repository and revision with `jq`, which the runner carries. It fetches `https://raw.githubusercontent.com/<owner>/<repo>/<rev>/plugin/skills/setting-up-crew/SKILL.md` with `curl --fail --silent --show-error --location --retry 3` into `$RUNNER_TEMP/setting-up-crew/SKILL.md`. Then it writes `skill=<that path>` to `$GITHUB_OUTPUT`. The build step gives `BOOMDRIVE_CREW_SKILL: ${{ steps.crew.outputs.skill }}`. crew's repository is public, so the fetch needs no token. A revision that names no file fails the step, and the build never runs with no skill.

`devenv.lock` stays the one pin of crew's skill: moving `devenv.yaml`'s tag and running `devenv update crew` moves the shell's skill and the job's together, and the workflow names no revision of its own.

Paths not taken:

- **`actions/checkout` of crew's repository at the revision, sparse.** It needs a step to read the revision first anyway, and it checks out a tree to publish one file.
- **The revision written in the workflow, held to `devenv.lock` by `site:test`.** It would make a second pin for a check to hold equal, where reading the lock leaves one.

### 3. The job installs `site/bun.lock` from the registry

The job runs `bun install --frozen-lockfile` in `site/`, with the runner's network. `bun.lock` fixes each package by its integrity, and `@agentplot/site-theme` by its commit of the public `boomdrivedev/site-theme`. `--frozen-lockfile` fails the job where `package.json` and `bun.lock` disagree.

`site:install`'s install with no network exists for the gate's sandbox, whose network reaches only localhost. A GitHub-hosted runner is no gate, and has no flume cache without Nix. So the gate keeps `site:install` as it is, and the job departs from the consequence of `flumes-site-installs-its-packages-with-no-network` that a CI shell installs from the same cache. That consequence is flume's own, and its decision binds flume alone.

### 4. The workflow's paths are the site, itself and `devenv.lock`

The workflow runs on a push to `main` that changes `site/**`, `.github/workflows/pages.yml` or `devenv.lock`, and on `workflow_dispatch`. Each path that the job reads is among them: a move of `bunVersion` or `nodeVersion` in `devenv.nix` moves the workflow with it, which `site:test` holds, and a move of crew's pin moves `devenv.lock`. `flake.lock` and `devenv.yaml` hold nothing the job reads. A push that moves `devenv.lock` for nixpkgs alone builds the site again and deploys the same pages, which is harmless.

### 5. `site:test` holds the workflow

`site/check-site.sh`'s section on the workflow keeps its style: a whole block for the trigger and the concurrency, and one line, matched once, for each step that matters. It gains:

- the steps `bun install --frozen-lockfile` and `bun run build`, each with `working-directory: site`, in place of `devenv shell -- moon run site:build`, and the build's two variables;
- a check that no line, comments left out, names `cachix` or runs `nix` or `devenv` as a command;
- a function `pins <workflow>` that prints one line for each of bun and Node.js whose version in the workflow differs from `devenv.nix`'s, or whose action is not pinned by a commit. The case runs it on the tree's workflow, which must print nothing, and on a copy whose `bun-version` is changed, which must name bun and both versions. That proves the scenario of a pin that moved in one file;
- a check of the crew step: it reads `.nodes.crew.locked` of `devenv.lock`, fetches from `https://raw.githubusercontent.com/` with `--fail`, and names `plugin/skills/setting-up-crew/SKILL.md`.

`site:test`'s inputs already hold every file it reads. The comments of `site/moon.yml`'s `build` and `test` tasks, and `SKILL.md.ts`'s head comment and error, say that the shell or the workflow `pages` gives `BOOMDRIVE_CREW_SKILL`.

### 6. The decision goes to Boom

This design makes one decision for boomdrive: `boomdrives-pages-job-takes-the-shells-bun-and-node-by-their-setup-actions-and-installs-no-nix`. It is a decision bound to boomdrive, caused by `nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages`, with the sources `a-tool-runs-in-a-workflow-only-as-one-step-of-its-own-action`, `tools-at-their-pinned-versions` and `the-quick-start-is-one-line-a-person-gives-their-agent`. It is proposed with this change, and waits on a person's accept. It and boom's `booms-pages-job-takes-the-shells-bun-by-setup-bun-and-installs-no-nix` are one design: each site's job takes its shell's pins by setup actions, which its own test holds. They differ only where the two sites' build commands differ.

## Risks / Trade-offs

- [The job reaches npm's registry, GitHub's API for `@agentplot/site-theme` and raw.githubusercontent.com for crew's skill, and fails when one does not answer] → Nothing deploys, and the pages served stay as they were. A run of `workflow_dispatch` builds again. The gate depends on none of them.
- [A package of the registry that does not match its integrity in `bun.lock`] → bun fails the install, and nothing deploys.
- [setup-node finds no build of `nodeVersion`] → The step fails and nothing deploys. A move of `nodeVersion` that nixpkgs builds but nodejs.org does not publish fails the job, not the gate.
- [A new variable of `site:build`'s environment] → `site:test` holds the two variables the build reads today. A variable that a later change gives the shell for the build needs the same line in the workflow, which the test does not see unless that change adds it.
- [The runner's `jq` and `curl` are not pinned] → The step reads one field and fetches one file. Their output is the skill's bytes, which `site:test` holds by size in the gate's build.

## Migration Plan

The landing's push to `main` changes `.github/workflows/pages.yml`, so it runs the new workflow at once. To roll back, revert the landing's commit, and the next push that touches the workflow runs the old one.

boomdrive's publish moves to one step of timber's action in a later change, once each of these stands:

- a timber release whose publish runs no build tool (`a-publish-runs-no-build-tool`, built on timber's bolt `a-publish-runs-no-build-tool`), and a timber-action release that installs it;
- verdicts of `root:release-install`, `nix:release-versions` and `policies:release-recommended` on each landing of `main`, which main's gate does not run today (the merge-gate spec);
- each verdict's cache entry in timber's store, pushed from the host that ran it.
