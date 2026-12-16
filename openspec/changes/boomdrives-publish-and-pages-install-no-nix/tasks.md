# Tasks

Each check runs as written from the worktree's root. `site:test` is `site/check-site.sh`, run once `site:build` has built `site/dist`. The verify stage runs the bolt's checks once, after the last task.

## 1. The pages job builds with no Nix

- [ ] 1.1 `.github/workflows/pages.yml` builds the site with no Nix, as the spec `site` says and the design's Decisions 1 to 4 lay out. Its trigger's paths are `site/**`, `.github/workflows/pages.yml` and `devenv.lock`, with `workflow_dispatch`. The job `build`'s steps, in order:
  - `actions/checkout` as today;
  - `oven-sh/setup-bun@0c5077e51419868618aeaa5fe8019c62421857d6 # v2.2.0` with `bun-version: 1.4.2`;
  - `actions/setup-node@8fccf151e3ba8038c300f83b40c8fd1e94f9c5ce # v7.2.0` with `node-version: 24.20.0`;
  - the step `id: crew`, which reads `devenv.lock`'s `.nodes.crew.locked` owner, repository and revision with `jq`, fetches `plugin/skills/setting-up-crew/SKILL.md` from `https://raw.githubusercontent.com/<owner>/<repo>/<rev>/` with `curl --fail --silent --show-error --location --retry 3 --create-dirs` into `$RUNNER_TEMP/setting-up-crew/SKILL.md`, and writes `skill=<that path>` to `$GITHUB_OUTPUT`;
  - `run: bun install --frozen-lockfile` with `working-directory: site`;
  - `run: bun run build` with `working-directory: site` and `env` holding `ASTRO_TELEMETRY_DISABLED: '1'` and `BOOMDRIVE_CREW_SKILL: ${{ steps.crew.outputs.skill }}`;
  - `actions/upload-pages-artifact` with `path: site/dist`, as today.

  The permissions, the concurrency and the job `deploy` stay as they are. A comment above the two setup steps names `devenv.nix`'s `bunVersion` and `nodeVersion` and `tools-at-their-pinned-versions`. The head comment says how the job gets bun, Node.js, the packages and crew's skill, naming `nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages` and `boomdrives-pages-job-takes-the-shells-bun-and-node-by-their-setup-actions-and-installs-no-nix`. No line that is not a comment names `cachix` or runs `nix` or `devenv`.

  In the same edit, `site/check-site.sh`'s section on the workflow holds it (design, Decision 5):
  - `want_on` gives the three paths, and its pass and fail lines name the site, the workflow and `devenv.lock`;
  - the build check matches once each `run: bun install --frozen-lockfile`, `run: bun run build`, `ASTRO_TELEMETRY_DISABLED: '1'` and `BOOMDRIVE_CREW_SKILL: ${{ steps.crew.outputs.skill }}` in place of `devenv shell -- moon run site:build`, and keeps the upload and deploy lines;
  - a check that no line, comments left out, names `cachix` or runs `nix ` or `devenv ` as a command, matched so that `devenv.lock` does not match;
  - a check that one line reads `.nodes.crew.locked` of `devenv.lock`, one fetches from `https://raw.githubusercontent.com/` with `--fail`, and one names `plugin/skills/setting-up-crew/SKILL.md`.

  Verify: `sluice exec main -- moon run site:workflow` reports nothing, and `sluice exec main -- moon run site:test` passes, printing the workflow's trigger, its build with no Nix and its crew step.
- [ ] 1.2 `site/check-site.sh` has a function `pins <workflow>`, which prints one line for each of bun and Node.js where the workflow's `bun-version` or `node-version` differs from `devenv.nix`'s `bunVersion` or `nodeVersion`, naming the tool, the workflow's version and `devenv.nix`'s. It also prints a line where `oven-sh/setup-bun` or `actions/setup-node` is not pinned by a commit of forty hexadecimal digits. The case runs it on the tree's workflow and fails on any line. It then runs it on a copy in a scratch folder whose `bun-version` is `0.0.0`, and fails unless it prints the line naming bun, `0.0.0` and `devenv.nix`'s `bunVersion` (design, Decision 5). Verify: `sluice exec main -- moon run site:test` passes, printing the case of the tree's pins and the case of the moved pin.

## 2. The words that name the shell

- [ ] 2.1 The comments of `site/moon.yml`'s tasks `build` and `test`, and `site/src/pages/start/setting-up-crew/SKILL.md.ts`'s head comment and its error where `BOOMDRIVE_CREW_SKILL` is unset, say that the devenv shell or the workflow `pages` gives the variable, from crew's tree at the revision `devenv.lock` pins (design, Decision 5). Verify: `sluice exec main -- moon run site:check` passes, and `devenv shell -- treefmt --ci site/moon.yml site/src/pages/start/setting-up-crew/SKILL.md.ts` changes no file.
