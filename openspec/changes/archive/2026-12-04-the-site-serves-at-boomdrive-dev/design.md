# Design

## Context

See proposal.md for why.

**How the site is served now.** `site/astro.config.mjs` names the site `https://boomdrivedev.github.io` with the base `/boomdrive`. `url()` in `site/src/lib/url.ts` puts Astro's `BASE_URL` before each path, and every page and component links through it: no `.astro` file under `site/src/` writes an `href` or `src` as a quoted root path. `site:test` (`site/check-site.sh`) holds each built link that starts with `/` under `/boomdrive/`, and each page's masthead to `/boomdrive/start/`. The workflow `pages` builds the site with `moon run site:build`, uploads `site/dist` and deploys it with `actions/deploy-pages`. The site has no `public/CNAME`, and needs none: GitHub Pages ignores a CNAME file for a site that a workflow publishes, and keeps the custom domain in the site's settings, which its REST API sets (`PUT /repos/{owner}/{repo}/pages`, fields `cname` and `https_enforced`, and `https_certificate.state` in its `GET`).

**What GitHub asks of an apex domain.** GitHub's Pages documentation gives, for an apex domain, the A records `185.199.108.153` to `185.199.111.153` and the AAAA records `2606:50c0:8000::153` to `2606:50c0:8003::153`, and for `www` a CNAME to the owner's `github.io` host, `boomdrivedev.github.io`. With both in place and the apex as the site's custom domain, Pages leads `www.boomdrive.dev` to `boomdrive.dev`, and each address under `boomdrivedev.github.io/boomdrive/` to the same path at `boomdrive.dev`. GitHub issues the domain's certificate only once the records point at Pages, which can take up to an hour, and refuses `https_enforced` until then.

**What Alchemy gives.** The cloud's program (`boomdrive-cloud`, `workers/control-plane/alchemy.run.ts`) runs Alchemy `2.0.0-beta.88` with `effect` `4.2.0` and `@effect/platform-node` `4.2.0`, the platform services Alchemy's CLI loads when Node runs it, as its `node_modules/.bin/alchemy` does. `@alchemy.run/cloudflare` gives `Cloudflare.DNS.Record`, one record with its zone's id, and `Cloudflare.DNS.Records`, a set of records that share one type and one content and differ by name. Its `Zone` module finds a zone's id by its name. Alchemy's GitHub package has no Pages resource. The cloud writes its own resources for WorkOS (`workos.ts`) as Alchemy's custom provider guide shapes them: a `Resource` type, and a provider of one reconcile that converges from any state, a read that finds the thing again, and an idempotent delete. The cloud's staging apply (`scripts/apply-staging.sh`) runs `alchemy deploy --stage staging --config <program>` from a state folder, signs in to Cloudflare by Alchemy's own profile with every Cloudflare variable unset, and refuses `--yes`.

**How boomdrive installs packages in the gate's sandbox.** The site's `install` installs `site/bun.lock` with no network, from bun's cache that flume's `site/packages.nix` builds in the devenv shell (`BOOMDRIVE_SITE_PACKAGES`). The function takes any `lock` and `manifest`.

**What binds this design.** It carries out the accepted decision `boomdrive-dev-serves-the-site-at-its-apex-and-each-live-stage-at-a-name-under-it`, items 1 to 3, and the accepted rule `the-site-is-served-at-boomdrive-dev-and-links-through-url`. It relies on these accepted claims: `each-part-is-a-moon-project`, `one-task-per-check`, `each-tracked-file-has-a-formatter`, `tools-at-their-pinned-versions`, `a-tasks-key-names-only-files-the-commit-holds`, `no-credential-in-the-repository`, `no-private-text-or-real-host-name-in-the-repository`, `the-hosts-clones-hold-only-what-is-made-again`, `a-host-runs-only-the-work-that-planning-or-a-person-asked-for`, `no-connection-comes-in-to-a-host`, `a-gate-test-asserts-no-real-time-bound`, `wrong-input-is-one-table-of-cases-for-each-input`, `an-example-a-test-checks-is-a-file-of-its-own`, `no-task-reads-markdown`, `boomdrives-version-is-git-cliffs-from-its-conventional-commits` and `a-units-proof-is-its-gate-and-its-preview`. It takes the family's thirty-second limit on a call to a remote from `no-try-of-a-git-call-to-a-remote-runs-past-thirty-seconds` for each call to GitHub's API.

It is no content work (`a-change-to-what-the-site-shows-is-content-work`): no page's words, figure or diagram changes. It does not break `one-github-client-per-host`, whose breaks name `boomdrive`, `flume` and sluice's clients: the program is no tool of a host and runs only at the user's apply.

From `site/docs/site-design.md` it relies on "Decisions" and "The Tools hub", and answers the open question "The domain for Boomdrive?". It departs from one decision there, "hosted on Cloudflare": the site is served by GitHub Pages, and Cloudflare holds only the domain's records, as the accepted decision has it. The design document is amended to say so (Decision 7).

It proposes no new claim: each decision below carries out the accepted decision, or is this change's own way to do so.

## Goals / Non-Goals

**Goals:**

- The site builds for the root of `boomdrive.dev`, and `site:test` holds every built link and every page's source to that root.
- One program declares every part of the site's address that an API sets: the records and the Pages site's custom domain, with HTTPS enforced.
- The program's checks run in the gate's sandbox with no network and no credential, and its apply runs only from the user's Mac, signed in by the user's own logins.

**Non-Goals:**

- `staging.boomdrive.dev` and `app.boomdrive.dev`, items 4 and 5 of the decision. The cloud's program declares them, in boomdrive-cloud.
- The Boomdrive App's callbacks, Setup URL and homepage, item 6 of the decision. The user sets them on the App's page, since no API sets them.
- Verifying `boomdrive.dev` for the `boomdrivedev` organization on GitHub. No REST API adds an organization's verified Pages domain.
- The zone `boomdrive.dev` itself, its other records (mail among them) and its settings. The user made the zone, and the program touches no record it does not declare.
- The family's entries that `@agentplot/site-theme` draws, the Boomdrive member's `site` and `hub`. They stand as the theme gives them, and Pages leads their old address to the new one.

## Decisions

### 1. The site is built for the root, with url() kept

`site/astro.config.mjs` names `site: "https://boomdrive.dev"` and no `base`. `BASE_URL` is then `/`, `url()` gives each path as it is written, and no page or component changes. `url()` stays, so a later move of the base is one line, and the rule keeps every link through it.

Not taken:

- **A `public/CNAME` file.** Pages ignores it for a site a workflow publishes, and the domain is the program's to declare.
- **Dropping `url()`.** `the-site-is-served-at-boomdrive-dev-and-links-through-url` keeps every internal link through it.

### 2. site:test holds the built pages and the sources to the root

`site/check-site.sh`'s first check, read from `site/dist`, fails a built `href` or `src` that starts with `/boomdrive/`, a base left behind, or with `//`, which leaves the site's host, and a page that names `boomdrivedev.github.io/boomdrive` but in the theme's entries, which it reads from the theme as it reads them now for boomdrive-web's name. A second check reads each `.astro` file under `site/src/` and fails one that writes `href="/` or `src="/`, a bare root path, the first break the rule names. It reads no Markdown file (`no-task-reads-markdown`). The quick start's check reads the masthead's link as `/start/`. The task's `inputs` add `src/**/*.astro`, which the second check reads.

Not taken:

- **Checking that each root link names a file of `dist`.** It is a link checker of its own, and finds broken links that are no part of this change.

### 3. The program is a moon project of its own, on bun

The program lives in `site-address/`, the moon project `site-address`, its language TypeScript:

- `address.ts`: the declaration, the zone `boomdrive.dev`, the nine records, the repository `boomdrivedev/boomdrive` and the stage `boomdrive-dev`, as plain data, and `declaration(stage)`, which gives it for `boomdrive-dev` and throws for any other stage, naming both.
- `pages.ts`: the resource `GitHub.PagesDomain` and its provider (Decision 5).
- `alchemy.run.ts`: the stack `site-address`, with Cloudflare's providers and `pages.ts`'s, Alchemy's local state, and the stack's secrets from the process's environment alone. Its body declares the records, then the domain (Decision 4).
- `scripts/apply.sh`: the apply (Decision 6), with its cases in `apply-cases/`.
- `test/`: bun's tests of each of the spec's scenarios.
- `package.json`, `bun.lock` and `tsconfig.json`. The packages are `alchemy` and `@alchemy.run/cloudflare` at `2.0.0-beta.88`, `effect` and `@effect/platform-node` at `4.2.0`, `typescript` at `6.0.3` and `@types/bun` at `1.4.2`, each an exact version.

Its tasks: `install`, in no layer, as `site:install` does it from `BOOMDRIVE_SITE_ADDRESS_PACKAGES` (the site's `scripts/install.sh`, given the folder's variable); `format`, `biome format .`; `lint`, `biome lint .`; `typecheck`, `tsc --noEmit` from the project's `typescript`, after `install`; `test`, `bun test`, after `install`; and `apply`, in no layer, never cached, not in CI, interactive. Each declares its inputs, `/devenv.nix`, `/devenv.lock` and `/.prototools` among them. The devenv shell builds the packages with flume's `site/packages.nix` from `site-address/bun.lock` and `site-address/package.json`, and sets `ALCHEMY_TELEMETRY_DISABLED` to `1`, as the cloud's shell does. `treefmt.nix`'s Biome claims `site-address/**/*.ts` and `site-address/*.ts`, and `site-address/node_modules/` is in `.gitignore`, in treefmt's excludes and negated in `root:format`'s inputs.

Not taken:

- **The site's records in the cloud's program**, option 3 of the decision. The site is no part of the control plane.
- **A folder of the site's project.** The site's install, check and build would carry Alchemy's packages, and `each-part-is-a-moon-project` gives a part with its own tooling a project of its own.
- **pnpm and Node.js, as the cloud runs its program.** boomdrive pins bun, and installs a bun lock with no network through flume's function already. A pnpm lock would need a second way into the sandbox.

### 4. The records are one Cloudflare.DNS.Record each, DNS only

The body finds the zone's id once by the name `boomdrive.dev`, through `@alchemy.run/cloudflare`'s own zone lookup, for the account that Alchemy's profile signs in to. It declares nine `Cloudflare.DNS.Record`s in it: the four A and four AAAA records at the apex and the CNAME `www.boomdrive.dev` to `boomdrivedev.github.io`, each with `proxied: false` and the automatic TTL. The domain's resource takes the records' names as an input, so Alchemy applies it after them. No account id is in the tree (`no-private-text-or-real-host-name-in-the-repository`).

DNS only: GitHub checks that the records point at Pages and proves the domain to its certificate authority over HTTP. A record through Cloudflare's proxy answers with Cloudflare's addresses, and the check and the certificate fail.

Not taken:

- **`Cloudflare.DNS.Records` for the apex.** A set shares one content, and four sets at one name and type would each overwrite the others' records.
- **A `Cloudflare.Zone` resource.** The zone is the user's, made when they took the domain, and a destroy of the program would remove it.

### 5. The Pages domain is a resource of the program's own

`GitHub.PagesDomain`, in `pages.ts`, is shaped as the cloud's WorkOS resources are. Its props are the `owner`, the `repository`, the `domain` and the records' `names`, which only order it. Its attributes are the owner, the repository, the domain and whether HTTPS is enforced, and never the token.

- **reconcile** reads the site (`GET /repos/{owner}/{repo}/pages`). Where its `cname` is not the domain, it sends `PUT` with `cname`. Where `https_enforced` is not true, it reads the site every 30 seconds of Effect's clock until `https_certificate.state` is `approved`, for up to one hour, then sends `PUT` with `https_enforced` true. Past the hour it fails with words that say the domain is set, name the certificate's state, and say that a later apply enforces HTTPS.
- **read** reads the site, and gives the attributes where its `cname` is the domain, so a lost state is made again from GitHub.
- **delete** sends `PUT` with `cname` null only where the site's `cname` is the domain, and succeeds where it is another, none, or the site answers 404.

Each call sends `Authorization: Bearer <token>`, `Accept: application/vnd.github+json` and `X-GitHub-Api-Version: 2022-11-28`, and ends after 30 seconds of Effect's clock. The token is read from the stack's configuration as `GITHUB_TOKEN`, redacted, and is never logged or kept. A failure is a tagged error that names the method, the path, the status and GitHub's `message`, and holds no header. The provider takes `fetch` from its layer, so the tests give it a stub of GitHub's API and move Effect's test clock, and assert no bound on real time (`a-gate-test-asserts-no-real-time-bound`).

Not taken:

- **Setting the domain in the workflow `pages`.** Each publish would set it again, and nothing would declare the records beside it.
- **A second apply by hand to enforce HTTPS.** The apply would end with the domain half served. The wait ends within the hour, and a failed wait leaves the domain set for the next apply.

### 6. The apply is the user's, by their own logins, with its state outside every clone

`scripts/apply.sh`, run by `site-address:apply` in the devenv shell:

1. refuses `--yes` and `-y`, a `--stage` or an `ALCHEMY_STAGE` other than `boomdrive-dev`, and a shell where `ALCHEMY_TELEMETRY_DISABLED` is not `1`, each with exit 2 and words that name it, running nothing;
2. unsets `CLOUDFLARE_API_TOKEN`, `CLOUDFLARE_API_KEY`, `CLOUDFLARE_EMAIL`, `CLOUDFLARE_ACCOUNT_ID` and `CI`, so that Alchemy's own profile signs in to Cloudflare, `default` unless `ALCHEMY_PROFILE` names another;
3. reads the token from `gh auth token`, and where `gh` gives none, exits 1 naming `gh auth login`;
4. makes the state folder, `${XDG_STATE_HOME:-$HOME/.local/state}/boomdrive/site-address`, an empty `XDG_STATE_HOME` read as unset, and runs there `GITHUB_TOKEN=<token> <project>/node_modules/.bin/alchemy deploy --stage boomdrive-dev --config <project>/alchemy.run.ts`, with what follows `--`, with no command around it.

Each refusal is a file of `apply-cases/`, its first line the arguments as sh words and its rest the exit and the words, which one test reads as a table (`wrong-input-is-one-table-of-cases-for-each-input`). The tests run the script from a place of a scratch git repository, with a stub `alchemy` at the project's `node_modules/.bin/` and a stub `gh` first on `PATH`; each stub records its arguments, its working folder and its environment.

The state holds the records' ids and the domain's attributes, no secret, so the program seals none. It is kept outside every checkout, every place and the host's clone of boomdrive, whose common dir is that clone (`the-hosts-clones-hold-only-what-is-made-again`). A lost state costs one apply with `-- --adopt`, which finds the records and the domain again.

`gh` is pinned in `devenv.nix`, nixpkgs' build at the version `devenv.lock` gives, asserted as git is, and `check-toolchain.sh` checks it (`tools-at-their-pinned-versions`).

Not taken:

- **The state in the git common dir, as the cloud's program keeps its live stages'.** Here the common dir is the host's clone, which holds only what is made again from origin, Flume and the cloud. The cloud's choice is the cloud's, and that claim binds boomdrive alone.
- **A token the user makes and stores for the apply.** It would be one more secret to keep. The user's `gh` login already reaches the repository as its admin.
- **A lock on the state, as staging's apply takes.** One person applies this stage, rarely, and the program declares nine records and one domain.

### 7. The repository's words name boomdrive.dev

The root's `CLAUDE.md` and `site/CLAUDE.md`, `site/README.md`, `openspec/config.yaml`'s context and the comments of `site/astro.config.mjs`, `site/src/lib/url.ts`, `site/moon.yml` and `.github/workflows/pages.yml` name `https://boomdrive.dev` and the root, and `site/CLAUDE.md` cites `the-site-is-served-at-boomdrive-dev-and-links-through-url`. `site/docs/site-design.md`'s "Decisions" says the site is served by GitHub Pages at `boomdrive.dev`, its records in Cloudflare, and drops "The domain is still open"; "The Tools hub" names the hub at `boomdrive.dev/tools/`; and "Open questions" drops "The domain for Boomdrive?". The root's `CLAUDE.md` names the project `site-address` among the moon projects, and its apply.

### 8. The site's address releases nothing

`cliff.toml`'s `exclude_paths` adds `site-address/**`, so a commit that changes only the site's address is in no release's notes and bumps no version, as a commit that changes only the site is. `check-releases.sh` adds the spec's scenario "A change to the site's address alone".

## Risks / Trade-offs

- [The zone holds an A, AAAA or CNAME record at the apex or `www` that the program does not declare, such as a parking record] → GitHub's DNS check fails, and the certificate waits. Alchemy's plan shows the program's records, and the user removes the other record in Cloudflare before the apply, or adopts a matching one with `-- --adopt`.
- [Alchemy's profile was signed in with no right to edit the zone's DNS] → Alchemy's own error names the refusal at the plan, and its profile is signed in again with that right. Nothing is half made: the zone's lookup comes first.
- [The certificate takes longer than the hour] → the apply fails with the domain set and the records made. The next apply finds both, and enforces HTTPS.
- [A reader's link to `boomdrivedev.github.io/boomdrive/...`] → Pages leads it to the same path at `boomdrive.dev`, so the old links reach their pages.
- [Alchemy `2.0.0-beta.88` is a beta] → the cloud runs the same version, so the family moves both programs together.

## Migration Plan

The change lands through sluice, and the workflow `pages` publishes the site built for the root. Until the user applies, that site is served at `boomdrivedev.github.io/boomdrive/` with its links at the host's root, which do not reach their pages. The user applies from their Mac once the change lands, `devenv shell -- moon run site-address:apply`, and the site is served at `https://boomdrive.dev` once GitHub enforces HTTPS. The proof is the user's test of `https://boomdrive.dev`, `https://www.boomdrive.dev` and an old address under `boomdrivedev.github.io/boomdrive/` (`a-units-proof-is-its-gate-and-its-preview`).

To roll back, the user runs `alchemy destroy` for the stage from the state folder, which clears the Pages domain and removes the nine records, and a revert of the change builds the site under `/boomdrive/` again.
