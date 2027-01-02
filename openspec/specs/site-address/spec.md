# site-address Specification

## Purpose
The Alchemy program of boomdrive's own that declares where Boomdrive's site is served: `boomdrive.dev`'s records in Cloudflare and the custom domain of the Pages site of `boomdrivedev/boomdrive`, its moon project, and its apply, which only the user runs (`boomdrive-dev-serves-the-site-at-its-apex-and-each-live-stage-at-a-name-under-it`).

## Requirements

### Requirement: The site's address is a moon project of its own

`.moon/workspace.yml` SHALL list the project `site-address` at `site-address/`, its language TypeScript. Its checks SHALL be one task each: `format`, `lint` and `typecheck`, tagged `check-static`, and `test`, tagged `check-unit` and `check-subcutaneous`. Its `install` and `apply` SHALL be in no layer. Each task SHALL declare its inputs, `/devenv.nix`, `/devenv.lock` and `/.prototools` among them (`each-part-is-a-moon-project`, `one-task-per-check`).

#### Scenario: The project's type check

- **WHEN** `moon run site-address:typecheck` runs from the repository's root
- **THEN** moon finds the project `site-address` at `site-address/`, and TypeScript's check reports no error in the program, its resource, its tests or its scripts

#### Scenario: The project's static tasks

- **WHEN** the rules test `the_static_checks_are_each_projects_format_lint_and_type_check` reads the `moon.yml` of each project
- **THEN** `site-address:format`, `site-address:lint` and `site-address:typecheck` are tagged `check-static`, and `site-address:test` is tagged `check-unit` and `check-subcutaneous`

### Requirement: The program's packages are installed with no network

`site-address:install` SHALL install every package `site-address/bun.lock` locks from the packages the devenv shell fetched outside the gate's sandbox, given by `BOOMDRIVE_SITE_ADDRESS_PACKAGES`, and SHALL reach no registry. The shell SHALL build those packages with flume's `site/packages.nix`, at the tag of flume the flake's lock names, from `site-address/bun.lock` and `site-address/package.json`, as it builds the site's.

#### Scenario: Installed in the gate's sandbox

- **WHEN** `site-address:install` runs in the gate's sandbox, which reaches nothing past the host
- **THEN** it installs every package `site-address/bun.lock` locks, and `site-address:typecheck`, which follows it, finds each

### Requirement: The project's files are the tree's formatters'

Biome SHALL format the project's TypeScript through `treefmt.nix`, as it formats the site's, and jsonfmt its JSON. The project's packages, `site-address/node_modules/`, SHALL be ignored by git and left out of `root:format`'s inputs and treefmt's files (`each-tracked-file-has-a-formatter`).

#### Scenario: The tree's format

- **WHEN** `moon run root:format` runs
- **THEN** treefmt claims every tracked file of `site-address/` and reports nothing to change

### Requirement: The program declares the apex's and www's records

The program's one stage, `boomdrive-dev`, SHALL declare in the Cloudflare zone `boomdrive.dev` the records GitHub's Pages documentation gives: at the apex an A record for each of `185.199.108.153`, `185.199.109.153`, `185.199.110.153` and `185.199.111.153` and an AAAA record for each of `2606:50c0:8000::153`, `2606:50c0:8001::153`, `2606:50c0:8002::153` and `2606:50c0:8003::153`, and a CNAME record `www.boomdrive.dev` to `boomdrivedev.github.io`.

#### Scenario: The records

- **WHEN** `site-address:test` reads the program's declaration of the stage `boomdrive-dev`
- **THEN** it holds exactly those nine records in the zone `boomdrive.dev`, each DNS only, none through Cloudflare's proxy, and no other record

#### Scenario: A stage the program does not know

- **WHEN** `site-address:test` asks the program's declaration for any stage but `boomdrive-dev`
- **THEN** it stops with words that name the stage and `boomdrive-dev`, and declares nothing

### Requirement: The program sets the Pages site's custom domain

The stage SHALL declare `boomdrive.dev` as the custom domain of the Pages site of `boomdrivedev/boomdrive`, by a resource of the program's own over GitHub's Pages API, which takes the records as an input, so that the apply sets the domain only after the records stand. Its reconcile SHALL set the domain where the site holds another or none, and write nothing where the site already holds it.

#### Scenario: The domain waits on the records

- **WHEN** `site-address:test` reads the program's declaration of the stage `boomdrive-dev`
- **THEN** the custom domain's resource names `boomdrivedev/boomdrive` and `boomdrive.dev`, and takes the records' names as an input

#### Scenario: A site with no custom domain

- **WHEN** the resource's reconcile runs against a stub of GitHub's API whose Pages site holds no `cname`
- **THEN** it sends `PUT /repos/boomdrivedev/boomdrive/pages` with `cname` `boomdrive.dev`

#### Scenario: A site that already holds the domain

- **WHEN** the resource's reconcile runs against a stub whose Pages site holds `cname` `boomdrive.dev` and `https_enforced` true
- **THEN** it sends no write, and its attributes give the domain and HTTPS enforced

### Requirement: HTTPS is enforced once GitHub's certificate is approved

The resource SHALL send `https_enforced` true only once the Pages site's `https_certificate` is `approved` for the domain. Until then it SHALL read the site again every 30 seconds of the program's clock, for up to one hour. Past the hour, the apply SHALL fail with words that say the domain is set, name the certificate's state, and say that a later apply enforces HTTPS.

#### Scenario: The certificate is approved after a wait

- **WHEN** the resource's reconcile runs against a stub whose certificate is `authorization_pending` for its first two reads and `approved` after, with the program's clock moved on by the test
- **THEN** it sends `https_enforced` true once, after the read that finds the certificate `approved`, and sends no `https_enforced` before it

#### Scenario: The certificate is not approved within the hour

- **WHEN** the resource's reconcile runs against a stub whose certificate stays `authorization_pending`, with the program's clock moved past one hour by the test
- **THEN** it fails with words that say `boomdrive.dev` is set, name `authorization_pending`, and say that a later apply enforces HTTPS, and it sends no `https_enforced`

### Requirement: The resource finds its domain again and removes it

The resource's read SHALL find the domain from the Pages site alone, so a state that is lost is made again from GitHub. Its delete SHALL clear the site's custom domain only where the site holds the resource's domain, and SHALL succeed where the site holds another domain, none, or no Pages site at all.

#### Scenario: A lost state

- **WHEN** the resource's read runs with no attributes against a stub whose Pages site holds `cname` `boomdrive.dev`
- **THEN** it gives the domain and whether HTTPS is enforced, as GitHub holds them

#### Scenario: A removal

- **WHEN** the resource's delete runs against a stub whose Pages site holds `cname` `boomdrive.dev`
- **THEN** it sends `PUT /repos/boomdrivedev/boomdrive/pages` with `cname` null

#### Scenario: A removal with nothing to remove

- **WHEN** the resource's delete runs against a stub whose Pages site holds another `cname`, none, or answers 404
- **THEN** it succeeds and sends no write

### Requirement: GitHub's refusals name the call and never the token

Each call to GitHub's API SHALL end after 30 seconds of the program's clock. A call that fails or ends SHALL fail the apply with words that name the call's method and path, GitHub's status, and GitHub's message where its answer gives one, and SHALL hold no token. The resource's attributes, which the program's state keeps, SHALL hold no token.

#### Scenario: A refusal

- **WHEN** the resource's reconcile runs against a stub that answers `403` with a message, given the token `ghs_test`
- **THEN** it fails with words that name `PUT /repos/boomdrivedev/boomdrive/pages`, `403` and the message, and none holds `ghs_test`

#### Scenario: A call that never answers

- **WHEN** the resource's reconcile runs against a stub that never answers, with the program's clock moved past 30 seconds by the test
- **THEN** it fails with words that name `GET /repos/boomdrivedev/boomdrive/pages` and say it was not answered in 30 seconds

#### Scenario: The state holds no token

- **WHEN** the resource's reconcile ends against a stub, given the token `ghs_test`
- **THEN** its attributes hold the domain and whether HTTPS is enforced, and no value of them holds `ghs_test`

### Requirement: The apply is the user's alone

`site-address:apply` SHALL be in no layer, never cached and never run in CI. It SHALL run the project's `alchemy deploy --stage boomdrive-dev` on the project's `alchemy.run.ts`, with no command around it, and pass on what follows `--`. It SHALL refuse `--yes`, so that Alchemy shows its plan and asks, refuse any stage but `boomdrive-dev`, and refuse to run unless `ALCHEMY_TELEMETRY_DISABLED` is `1`.

#### Scenario: The apply's refusals

- **WHEN** `site-address:test` runs the apply's script with a stub `alchemy` and a stub `gh` for each case of `site-address/apply-cases/`, one case for each kind of refusal
- **THEN** each run answers with its case's exit and words, compared as they are, and runs no `alchemy`

#### Scenario: An apply that runs

- **WHEN** `site-address:test` runs the apply's script with `-- --dry-run`, a stub `alchemy` and a stub `gh` that gives a token
- **THEN** the stub `alchemy` is run once, as `alchemy deploy --stage boomdrive-dev --config <project>/alchemy.run.ts --dry-run`, where `<project>` is the checkout's `site-address/`

### Requirement: The apply signs in by the user's own logins

The apply SHALL unset every Cloudflare credential variable and `CI` from its caller's environment, so that Alchemy's own profile alone signs in to Cloudflare. It SHALL give Alchemy's process `GITHUB_TOKEN` from the user's `gh auth token`, and write the token nowhere. Where `gh` gives no token, it SHALL refuse, naming `gh auth login`, and run no `alchemy`.

#### Scenario: The user's logins

- **WHEN** `site-address:test` runs the apply's script with `CLOUDFLARE_API_TOKEN`, `CLOUDFLARE_ACCOUNT_ID` and `CI` set, and a stub `gh` that gives the token `ghs_test`
- **THEN** the stub `alchemy` sees none of those three variables and sees `GITHUB_TOKEN` `ghs_test`, and no file the run leaves holds `ghs_test`

#### Scenario: No GitHub login

- **WHEN** `site-address:test` runs the apply's script with a stub `gh` that gives no token
- **THEN** it exits 1 with words that name `gh auth login`, and runs no `alchemy`

### Requirement: The program's state is outside every tree and clone

The apply SHALL run Alchemy from the folder `boomdrive/site-address` under `XDG_STATE_HOME`, or under `~/.local/state` where `XDG_STATE_HOME` is unset or empty, making it where it is missing, so that Alchemy keeps the stage's state there, outside every checkout, every place and every clone of the host (`the-hosts-clones-hold-only-what-is-made-again`). The state holds no secret, and the program seals none.

#### Scenario: The state's folder

- **WHEN** `site-address:test` runs the apply's script from a place of a scratch git repository, with `XDG_STATE_HOME` set to a scratch folder
- **THEN** the stub `alchemy` runs in `<scratch>/boomdrive/site-address`, which the run made, and not in the place or under the repository's git common dir

#### Scenario: No XDG_STATE_HOME

- **WHEN** `site-address:test` runs the apply's script with `XDG_STATE_HOME` unset and `HOME` set to a scratch folder
- **THEN** the stub `alchemy` runs in `<home>/.local/state/boomdrive/site-address`
