# Verify

The change `the-site-serves-at-boomdrive-dev`, on the branch
`change/the-site-serves-at-boomdrive-dev` at `d8ccb56a`, cut from
`bolt/boomdrive-dev-serves-the-site`, verified on 2026-12-04.

**Verdict: the whole checks pass and the work holds. The change is
archived.**

## The whole checks

`devenv shell -- sluice exec main -- moon run ':#check-static' ':#check-fast'`,
run once, exited 0: 41 tasks completed, 2 of them replayed from the
cache (`site-address:test` and `root:releases`, each replaying a pass of
the same inputs), in 3 m 57 s.

| Project | Tasks | Outcome |
|---|---|---|
| `boomdrive` | format, lint, typecheck, test | pass; 796 tests, 796 passed |
| `boomdrive-control` | format, lint, typecheck, test | pass; 48 tests, 48 passed |
| `boomdrive-crew` | format, lint, typecheck, test | pass; 190 tests, 190 passed |
| `boomdrive-hosted` | format, lint, typecheck, test | pass; 234 tests, 234 passed |
| `nix` | format, lint, typecheck, test, mac-sh | pass |
| `site` | install, check, build, test, workflow | pass |
| `site-address` | install, format, lint, typecheck, test | pass; 32 tests across 3 files, 32 passed |
| `models` | typecheck | pass |
| `root` | format, toolchain, specs, changes, commits, releases, install, versions, workflow | pass; `root:specs` 29 passed, 0 failed |

What the change's tasks name, each in that run:

- `site:test`: "12 pages, every link at the root of boomdrive.dev, none
  under /boomdrive/ or protocol-relative, and none of the old address's
  or boomdrive-web's but the theme's"; "22 .astro files under src/, none
  writing a bare root path, each linking through url()"; "every page's
  masthead links /start/ at the root of boomdrive.dev as Start, 12 pages"
  (tasks 1.1, 1.2).
- `site:workflow` reported nothing (task 1.3).
- `boomdrive::rules the_static_checks_are_each_projects_format_lint_and_type_check`
  passed (task 2.1).
- `site-address:install` installed every locked package with no network,
  `bun install --frozen-lockfile --offline` from
  `BOOMDRIVE_SITE_ADDRESS_PACKAGES` (task 2.2).
- `root:toolchain`: "gh is 2.100.0" (task 2.3).
- `site-address:test` and `site-address:typecheck` passed (tasks 3.1 to
  3.3, 4.1).
- `root:releases`: "a feature that changes only site-address/ after
  v0.1.0 releases nothing" (task 5.1).

moon warned, without failing a task, that it could not store some
manifests in its shared local cache and could not archive some tasks'
outputs under `.moon/cache/outputs/`. Those are moon's caches as this
host keeps them, which this change does not touch.

## OpenSpec

- `openspec instructions apply --change the-site-serves-at-boomdrive-dev --json`:
  state `all_done`, each of the twelve tasks done.
- `openspec validate the-site-serves-at-boomdrive-dev --strict`:
  `Change 'the-site-serves-at-boomdrive-dev' is valid`.

## Tasks

- **1.1** `site/astro.config.mjs` names `site: "https://boomdrive.dev"`
  and no `base`; its comment and `site/src/lib/url.ts`'s name the root of
  `boomdrive.dev`. `site/check-site.sh`'s first check fails a built
  `href` or `src` at `/boomdrive` or under `/boomdrive/`, or starting with
  `//`, and a page that names `boomdrivedev.github.io/boomdrive` or
  boomdrive-web but in the theme's entries, read from
  `@agentplot/site-theme/family`. The quick start's check reads the
  masthead's link as `/start/`.
- **1.2** `site/check-site.sh` reads each `.astro` file under `site/src/`
  and fails one that writes `href="/`, `href='/`, `src="/` or `src='/`,
  naming the file and the line; `site/moon.yml`'s `test` takes
  `src/**/*.astro` among its inputs.
- **1.3** `site/moon.yml`'s comment on `build` and
  `.github/workflows/pages.yml`'s header name the root of
  `boomdrive.dev`; nothing else of the workflow changes.
- **2.1** `.moon/workspace.yml` lists `site-address: 'site-address'` and
  its comment names it. `site-address/moon.yml` declares TypeScript and
  the tasks `install` (no layer, not cached), `format`, `lint` and
  `typecheck` (each `check-fast` and `check-static`), `test`
  (`check-fast`) and `apply` (no layer, not cached, `runInCI: false`,
  interactive), each with its inputs, `/devenv.nix`, `/devenv.lock` and
  `/.prototools` among them. `tsconfig.json` checks the project with
  bun's types. `treefmt.nix`'s Biome claims `site-address/**/*.ts` and
  `site-address/*.ts`. `rules.rs` expects the three static tasks.
- **2.2** `site-address/package.json` holds each package at its exact
  version and the scripts `typecheck` and `test`; `bun.lock` is
  committed. `devenv.nix` builds the packages with flume's
  `site/packages.nix`, gives them as `BOOMDRIVE_SITE_ADDRESS_PACKAGES`,
  and sets `ALCHEMY_TELEMETRY_DISABLED` to `1`.
  `site-address/scripts/install.sh` installs them with no network.
  `.gitignore` ignores `site-address/node_modules/`, which the root's
  `moon.yml` negates in `root:format`'s inputs and `treefmt.nix`
  excludes, each with its reason.
- **2.3** `devenv.nix` puts nixpkgs' `gh` on the shell's `PATH`,
  asserted to be `ghVersion` (`2.100.0`), and `check-toolchain.sh`
  checks it.
- **3.1** `site-address/address.ts` declares the stage `boomdrive-dev`:
  the zone `boomdrive.dev`, the four A and four AAAA records at the apex
  and the CNAME `www.boomdrive.dev` to `boomdrivedev.github.io`, each
  `proxied: false` with TTL 1, and the custom domain of
  `boomdrivedev/boomdrive` with the records' names. `declaration()`
  throws for any other stage, naming it and `boomdrive-dev`.
  `test/address.test.ts` proves "The records", "The domain waits on the
  records" and, as a property over 206 stage names, "A stage the program
  does not know".
- **3.2** `site-address/pages.ts` gives `GitHub.PagesDomain` and its
  provider: the token from `Config.Redacted("GITHUB_TOKEN")`, `fetch`
  from its `Fetch` layer, GitHub's media type and API version
  `2022-11-28`, each call ended after 30 seconds of Effect's clock, the
  certificate read every 30 seconds for 120 reads, a `GitHubError` that
  names the call, the status and GitHub's message, with any token's
  shape masked, and attributes of the owner, the repository, the domain
  and `httpsEnforced` alone. `test/pages.test.ts` proves every scenario
  the task names against a stub of GitHub's API on Effect's `TestClock`,
  asserting no bound on real time.
- **3.3** `site-address/alchemy.run.ts` declares the stack
  `site-address` with Cloudflare's providers and `pages.ts`'s,
  `Alchemy.localState()` and `Alchemy.Secrets.ProcessEnv()`; it looks up
  the zone by name, declares each record as a `Cloudflare.DNS.Record`,
  and the `GitHub.PagesDomain` with the records' names from their
  outputs. No account id is in the tree.
- **4.1** `site-address/scripts/apply.sh` refuses `--yes`, `-y` and
  `--yes=*` wherever they stand, any stage but `boomdrive-dev` by
  `--stage`, `--stage=` or `ALCHEMY_STAGE`, a `--stage` with no stage, an
  argument of its own before `--`, and `ALCHEMY_TELEMETRY_DISABLED` other
  than `1`, each with exit 2; unsets the four Cloudflare variables and
  `CI`; reads `gh auth token`, exiting 1 naming `gh auth login` where it
  gives none; and execs the project's `alchemy deploy --stage
  boomdrive-dev --config <project>/alchemy.run.ts` with what follows
  `--`, in `${XDG_STATE_HOME:-$HOME/.local/state}/boomdrive/site-address`.
  `site-address/apply-cases/` holds nine cases, excluded by name in
  `treefmt.nix` with its reason; `test/apply.test.ts` reads them as one
  table and proves each scenario the task names from a place of a
  scratch git repository, with a stub `alchemy` and a stub `gh`.
- **5.1** `cliff.toml`'s `exclude_paths` adds `site-address/**`, its
  comment naming it; `check-releases.sh` adds "A change to the site's
  address alone".
- **6.1** The root's `CLAUDE.md` serves the site at
  `https://boomdrive.dev`, names `site-address` among the moon projects
  and in each layer of its table, and its apply as the user's alone.
  `site/CLAUDE.md` serves the site at the root of `https://boomdrive.dev`
  and cites `the-site-is-served-at-boomdrive-dev-and-links-through-url`.
  `site/README.md` and `openspec/config.yaml`'s context name the root of
  `https://boomdrive.dev`. `site/docs/site-design.md`'s Decisions serve
  the site by GitHub Pages at `boomdrive.dev` with its records in
  Cloudflare, The Tools hub names `boomdrive.dev/tools/`, and neither
  "The domain is still open" nor "The domain for Boomdrive?" stands. The
  task's `grep` prints nothing.

## Requirements and scenarios

### site

- **The site is served at the root of boomdrive.dev.** "Every link at
  the root", "The old address is gone" and "boomdrive-web's name is
  gone" hold by `check-site.sh`'s first check, which passed over the 12
  built pages; "No bare root path in a page or a component" holds by its
  second, which passed over 22 `.astro` files.
- **The site is served under /boomdrive/** is removed, with its reason
  and migration.

### quick-start

- **The quick start is one page of a Mac's steps and NixOS's.** "The
  page and its two ways" and "Reached from the masthead" hold:
  `site:test` passed on `dist/start/index.html` and on each page's
  masthead link `/start/`.

### merge-gate

- **The static tasks are each project's format, lint and type check.**
  "The static tasks" holds: the rules test, which reads every project's
  `moon.yml`, passed with the three `site-address` tasks among the
  static ones.

### releases

- **A commit that changes only the site releases nothing.** "A change to
  the site's address alone" holds by `check-releases.sh`'s new scenario;
  the other three scenarios hold as before. `cliff.toml` excludes
  `site/**`, `site-address/**` and `.github/workflows/pages.yml`.

### site-address

- **The site's address is a moon project of its own.** "The project's
  type check" and "The project's static tasks" hold.
- **The program's packages are installed with no network.** "Installed
  in the gate's sandbox" holds: the install ran under sluice's sandbox
  executor, offline, and the type check found every package.
- **The project's files are the tree's formatters'.** "The tree's
  format" holds: `root:format` (`treefmt --ci`) passed.
- **The program declares the apex's and www's records.** "The records"
  and "A stage the program does not know" hold by `address.test.ts`.
- **The program sets the Pages site's custom domain.** "The domain waits
  on the records" holds by `address.test.ts` and by `alchemy.run.ts`,
  which passes the records' output names; "A site with no custom domain"
  and "A site that already holds the domain" by `pages.test.ts`.
- **HTTPS is enforced once GitHub's certificate is approved.** "The
  certificate is approved after a wait" (reads at 0, 30 and 60 seconds,
  then one `PUT` of `https_enforced`) and "The certificate is not
  approved within the hour" (reads every 30 seconds to 3,600 seconds, no
  write) hold by `pages.test.ts`.
- **The resource finds its domain again and removes it.** "A lost
  state", "A removal" and "A removal with nothing to remove" (another
  `cname`, none, and 404) hold by `pages.test.ts`.
- **GitHub's refusals name the call and never the token.** "A refusal",
  "A call that never answers" and "The state holds no token" hold by
  `pages.test.ts`.
- **The apply is the user's alone.** "The apply's refusals" holds by the
  table of nine cases; "An apply that runs" by `apply.test.ts`. The task
  is in no layer, not cached and `runInCI: false`.
- **The apply signs in by the user's own logins.** "The user's logins"
  and "No GitHub login" hold by `apply.test.ts`.
- **The program's state is outside every tree and clone.** "The state's
  folder" and "No XDG_STATE_HOME", unset and empty, hold by
  `apply.test.ts`.

## Notes

- The Purpose of `openspec/specs/site/spec.md` still says the site is
  served at `https://agentplot.github.io/boomdrive/`. A spec delta
  changes requirements, not a Purpose, and no task of this change names
  it, so it stands after the archive for a later change to correct.
- The proof that the site serves at `https://boomdrive.dev` is the
  user's apply and test after the landing, as the tasks' workflow
  follow-up names (`a-units-proof-is-its-gate-and-its-preview`).
