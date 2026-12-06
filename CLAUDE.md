# Boomdrive

The thin runner on each host, one binary named `boomdrive`. It keeps the
clones and views of the repositories its configuration names, and turns
the control plane's work into `flume launch` calls, carrying their
results back. It reaches the control plane through one interface,
`crates/boomdrive-control`, and carries two implementations of it:
crew's, `crates/boomdrive-crew`, which reads and writes records in crew's
state repository, and a hosted control plane's, `crates/boomdrive-hosted`,
which keeps one outgoing WebSocket for each partition the host is
enrolled in, and holds the runner's protocol with it, one JSON Schema per
version under `protocol/`. The hosted table, `[control_plane.hosted]`,
names the control plane's `url` and its partitions, each a `label` and
the `repositories` it is served, and holds no token or key.
`boomdrive enroll <label>` enrolls a partition once: it reads the
one-time token from standard input, makes the partition's key on the
host and keeps it only in the host's credential store, the macOS
keychain or `systemd-creds`.
`boomdrive run` keeps the repositories its configuration names: a bare
clone of each in its data directory, fetched on a timer, and a view of
each under the repository root. Where the configuration names a control
plane, it makes control passes on a timer of their own: it takes each
launch offered under a lease while its Flume stream has room, carries
out each act and command once, and carries Flume's, sluice's and the
inbox's records back as the tools gave them. Where the configuration's
`[forge]` names the Boomdrive App's key, `boomdrive forge-token` gives
each tool a short-lived token for a served repository in git's
credential-helper protocol, and the runner's own fetches take one the
same way.

The flake at the root, `flake.nix` and `flake.lock`, with everything
else of it under `nix/`, gives the runner, Flume, sluice, crew, timber
and boom, with boom's Claude Code plugin, pinned together, with herdr,
its plugins, Rex, Ghostty, portless and worktrunk, and crew's companions, Pending You, Plannotator and
plannotator-tui, with their herdr plugins and the set's marketplace of
every Claude Code plugin its tools and companions ship,
each tool's own module re-exported beside the runner's service, `services.boomdrive`,
as nix-darwin and NixOS modules, whose `accounts` and `settings` are
the runner's file, each drive's stream given to Flume's module, and,
with crew on, crew's source of kinds. Each tool is turned
on by a switch of its own, which the runner's turns on, so a host
without the runner takes the ones it wants, with their herdr plugins,
linked as the set's user (`each-tool-of-the-set-has-a-switch-of-its-own`);
boom's, `services.boom.enable`, is the host's alone, with the runner or
without, and boom's own module loads its plugin on each login's
`CLAUDE_CODE_PLUGIN_DIRS`, which the set's marketplace does not list.
With the runner,
the modules turn on sluice's daemon, `services.sluice.daemon.enable`, a
host's own value winning, so sluice's own module keeps `sluice daemon`
running and Flume reads each submission from it
(`the-service-manager-starts-each-resident`); `boomdrive setup` loads
the same daemon as a launchd agent of the login, before the runner's.
With the runner and sluice, the modules keep the host's check caches,
`services.boomdrive.caches.enable`, a host's `false` winning: two
compiler cache servers over one sccache folder under the set's user's
home, each a job of the service manager, the merge queue's, which reads
and writes it, and the places', which only reads it, and which a third
job starts again every five minutes once no compile runs through it, so
it lists the folder again; sluice's two
`[[caches]]` entries, the compiler cache's and moon's, which every run
of sluice writes; and the login lines in `environment.extraInit`, which
give every login of the set's user both caches to read and neither to
write, rustc's wrapper holding the places' lock for each compile
(`a-places-checks-share-the-hosts-caches-with-the-merge-queue`).
With the runner,
the modules install herdr, Rex, Ghostty, portless, worktrunk, timber,
millpond, whose host configuration and the runner's `inboxes` they write
from `services.boomdrive.millpond.settings`, and
the Boomdrive launcher, a menu-bar app on macOS and a desktop entry on
Linux, with an entry for each drive, that runs `flume open`, and link
the set's herdr plugins with herdr's own command. With the runner and crew, they
install the companions and `pendingyou-signin`, link the companions'
herdr plugins, and write Pending You's folder. With the runner and a
collector the host names in `services.boomdrive.claude-code.telemetry`,
they write Claude Code's managed telemetry document,
`10-boomdrive-telemetry.json` in Claude Code's `managed-settings.d`,
which every session on the host reads
(`the-set-sends-claude-codes-telemetry-only-to-the-hosts-collector`), and
turn Flume's and sluice's own telemetry on to that
collector, by `services.flume.settings.telemetry` and
`services.sluice.settings.telemetry`, each tool keeping which of its
signals it sends (`the-module-gives-each-tool-the-settings-the-set-knows`).
Wherever they install Flume, with the runner or without,
they write Claude Code's managed transcripts document,
`10-boomdrive-transcripts.json` beside it, holding
`services.boomdrive.claude-code.cleanupPeriodDays` alone, a year by
default, so every session on the host keeps its transcript that long
(`the-set-keeps-claude-codes-transcripts-a-year-wherever-it-installs-flume`).
With the runner and Flume, each activation installs the
set's marketplace and the Claude Code plugins of the tools it installs,
with Pending You's MCP server, into every Claude Code home of Flume's
accounts and the default home, by Claude Code's own `claude plugin` and
`claude mcp add-json` commands alone, changing nothing else there; and
where Pending You's folder is written, the login environment puts its
wake mod on `CLAUDE_CODE_PLUGIN_DIRS`
(`the-set-installs-its-plugins-into-claude-code-only-by-claude-codes-own-commands`).
On
macOS the module runs the runner from a copy at
`/Library/Application Support/Boomdrive/boomdrive` that each activation
signs, before the agents load, with the host's own code-signing
identity, `Boomdrive runner` in its System keychain, so a grant of
macOS privacy access holds for every later build. The
flake gives a shell, `devShells.<system>.default`, that starts herdr.
The
workflow `.github/workflows/cache.yml` builds every package of every
system the flake gives and pushes it to the family's cache, `boomdrive`
on Cachix, once for each release, at its tag `v*`, which `release`
runs it at, and at no push of a branch
(`the-set-reaches-a-host-from-the-familys-cache`). It also boots a NixOS system with the module
on `aarch64-linux`, its guest emulated on GitHub's arm runner, the job
`boot (aarch64-linux)`, whose check is the one a box's pin reads. The
boot also starts one place with the set's Flume, its agent Flume's
stand-in for Claude Code under an account that names it as a host's
account names Claude Code, under zsh and NixOS's own startup files, and
passes only once its one stage ends delivered at its first start
(`the-boot-starts-a-place-before-a-set-reaches-a-box`).

Boomdrive's versions are git-cliff's, from its Conventional Commits
(`cliff.toml`;
`boomdrives-version-is-git-cliffs-from-its-conventional-commits`). At each push to `main`, the
workflow `.github/workflows/release.yml` asks `release.sh` for the next
version since the newest tag `v*` by version, and where it is new tags
its release commit, cut from the commit of `main` that was pushed,
which writes the version into the tree (`set-version.sh`), so a build
from the tag reports it. It pushes that tag alone and publishes its
GitHub release with git-cliff's notes and the release commit's
`install.sh`, building nothing, then runs `cache` at the tag. A
release's notes name, after git-cliff's groups, each step that a host
takes by hand to move to it, from the commits' footer
`Host-move: <the step>`, which keeps a commit in the release whatever
its type, a change that moves sluice or Flume to a breaking release
naming the reset that release asks
(`an-upgrade-of-flume-or-sluice-starts-with-no-state`), each folder of
that state by name as the README gives them, and each tool of the set, its version and its least version,
from the flake's `lib.versions` and `nix/least-versions.nix`
(`each-release-names-each-tools-least-version`). The
install, `install.sh` at the root, adds the set, crew among it, at its
release's tag to a Mac's Nix profile, installing Nix at the person's
asking, then runs `flume host attach --cloud <address> <code>` from its
flags `--cloud` and `--code`, or, given neither, names `boomdrive setup`
for a drive of crew's; `install.sh --uninstall` takes out of the
profile only the elements that the install adds, and boots out the
launch agents that `boomdrive setup` loaded, asking first, and keeps
Nix, the cache's lines, each tool's data and settings, and the
repositories
(`the-one-install-is-a-script-that-adds-the-set-from-the-flake`).
`root:install` tests its choices, the command line's refusals as one
table of cases in `install-cases/usage/`. `main`'s tree names `0.0.0`, which `root:versions`
holds it to. `devenv shell -- release-preview` shows what it would
release.

Boomdrive's site is `site/`: the Method, its field notes and the
fleet's measurements, an Astro site on bun, the moon project `site`,
served at `https://boomdrive.dev` and published from `main` by the
workflow `.github/workflows/pages.yml` at each push that changes it. Its
rules are claims in Boom, as boomdrive's are, and its working rules are
`site/CLAUDE.md`. Its address is `site-address/`, the moon project
`site-address`: an Alchemy program that declares `boomdrive.dev`'s
records in Cloudflare and the Pages site's custom domain on GitHub
(`boomdrive-dev-serves-the-site-at-its-apex-and-each-live-stage-at-a-name-under-it`).
Its apply, `devenv shell -- moon run site-address:apply`, is the user's
alone, from their Mac, signed in by their own logins: no agent, gate or
workflow runs it. A commit that changes only the site or its address is
in no release's notes and bumps no version.

## The family

**The family.** This tool works with the others of the Boomdrive family:
sluice (the merge queue), Flume (places and their agents), crew (teams),
Boomdrive (the runner), Boomdrive Cloud (the control plane), timber,
weir and boom. Each tool's claims are in Boom:
`boom query --repository <tool>`. Before designing or fixing a behavior
here, look at how the related tools do the same thing, in their code and
their claims: readiness, configuration, credentials, retries, what a
place is. Where two tools do one thing, reconcile them into one design
with one owner the others call or cite, and say so in the design. Never
fix one tool alone when the cause is that the tools differ.

**Specs.** `openspec/specs/` changes only through an OpenSpec change: a
proposal, a delta spec, and tasks, validated with `openspec validate
--strict` and archived with `openspec archive`, so the spec reconciles.
This holds for a fix or a chore too. Where the work changes a
requirement, it carries that change in the same branch. Never edit a
spec file directly.

## Rules and decisions

**Rules and decisions.** boomdrive's rules and decisions are claims in
Boom, and this repository keeps none of its own. Before you change a
file, read the claims that bind it: `boom query --path boomdrive:<file>`.
`boom query --repository boomdrive` gives every claim that stands for
boomdrive, and `boom search <words>` finds a claim by its words. Only an
accepted version binds work. A design or a commit that relies on a claim
names it. One that departs from a claim names it and says why. Where a
claim and any other document disagree, the claim wins.

A new rule or decision is proposed to Boom as a claim, with
`boom propose` and its provenance. A change to one is a new version of
the claim that covers it. A claim cites another claim by its name, never
by a number. The claim stays proposed until the person accepts it in
Boom. No one writes a rule or a decision as a file.

## Checks

Every tool runs through the shell, one command at a time:
`devenv shell -- <command>`. moon runs the checks, tagged by layer
(`.moon/workspace.yml`); `.config/sluice.toml` says which layers each
branch requires. No test, and no cargo, nix or site build, runs in any
gate (the user, 2026-12-03): every branch requires `check-static` alone,
for the projects a candidate affects, and `check-fast` is for agents and
people to run by hand.

| layer | what | who requires it |
|---|---|---|
| `check-static` | each crate's format (rustfmt), lint (clippy -D warnings) and type check (cargo check); the flake's format (nixfmt), lint (statix, deadnix, actionlint) and type check, evaluated and never built; the root's format (treefmt) and its workflow's lint (actionlint); the site's type check (astro check) and its workflow's lint (actionlint); the site's address's format (biome), lint (biome) and type check (tsc); the models' check (allium) | main, `bolt/*` |
| `check-fast` | the crate's format (rustfmt), lint (clippy -D warnings), type check and tests; the flake's format (nixfmt), lint (statix, deadnix, actionlint), type check and tests, evaluated and never built, and its Mac scripts read by macOS's /bin/sh (bash 3.2.57); the root's format (treefmt), toolchain, specs, open changes, the commits since the newest release (convco), the release's tests and its workflow's lint (actionlint); the site's type check (astro check), build, tests and its workflow's lint (actionlint); the site's address's format (biome), lint (biome), type check (tsc) and tests | none: run by hand |

Run suites through sluice, so the agents on this host take turns under
its bound. Run only the tasks of each project you changed, with
`sluice exec main -- moon run <project>:<task>`, then submit. The merge
queue runs the gate, `#check-static`, one time. Do not run
`sluice exec main` alone before you submit. The projects are those `.moon/workspace.yml` lists:
`boomdrive` (`crates/boomdrive`), `boomdrive-control`
(`crates/boomdrive-control`), `boomdrive-crew` (`crates/boomdrive-crew`),
`boomdrive-hosted` (`crates/boomdrive-hosted`), `nix` (`nix/`, which
owns the flake and `.github/workflows/cache.yml`), `site` (`site/`,
which owns `.github/workflows/pages.yml`), `site-address`
(`site-address/`) and `root`. A quick, narrow call,
`cargo check` or one unit test, is fine to run directly. A project's
`test` always runs its whole suite and takes no argument after `--`; a
run narrowed to some tests is its project's `test-files`, which is never
cached, as `moon run boomdrive:test-files -- --test rules`.
`devenv shell -- moon run :#check-static` runs the gate's layer, and
`devenv shell -- moon run :#check-fast` the fast layer.

## Commits

Stage by pathspec and commit the paths you wrote: `git add <paths>`, then
`git commit -m "<subject>" -- <paths>`. Never `-a`, never `add .`.
Conventional Commits subjects, scope the part of the tree touched.
