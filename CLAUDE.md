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
else of it under `nix/`, gives Flume, sluice, timber and boom, with
boom's Claude Code plugin, pinned together, with herdr, its plugins,
Rex, Ghostty, worktrunk, millpond, headwater, with headwater's
Boomdrive plugin, Rollway and SecretSpec, and the set's marketplace of every
Claude Code plugin its tools ship, each tool's own module re-exported
beside the set's module, `services.boomdrive`, as nix-darwin and NixOS
modules. The set runs no runner (`a-host-has-no-runner`) and holds
nothing of crew's, no crew, none of its companions and no portless: a
host that runs crew takes crew's flake, `boomdrive-crew`
(`a-host-that-runs-crew-takes-the-boomdrive-crew-flake`). sluice's and
timber's command lines are the finished files of their releases on
GitHub, one input for each system, `sluice-<system>` and
`timber-<system>`, which the lock names by its hash and
`nix/packages/release-file.nix` makes the package of, and the flake
compiles neither; their modules and plugins come from their sources at the
same version, and `nix:test` fails a tool whose files and source name two,
so a move of either moves its source's tag, its three files' addresses and
the lock together
(`the-flakes-set-is-each-tool-at-a-release-tag`). The runner,
built from this tree, stays the flake's `boomdrive` for crew's flake to
take, and no module installs it
(`boomdrives-flake-builds-the-runner-for-crews-flake`); `default` is
Flume. `services.boomdrive.enable` is the set's switch, which runs no
runner: it turns on Flume's module, whose service runs `flume host`,
sluice's module with its daemon, `services.sluice.daemon.enable`, so
sluice's own module keeps `sluice daemon` running and Flume reads each
submission from it, and timber's module, each a host's own value
winning, and on NixOS makes `services.boomdrive.user` linger, so the
user units of `flume host` and of sluice's daemon start at boot
(`the-sets-switch-runs-flume-host-and-sluices-daemon-and-no-runner`;
`the-service-manager-starts-each-resident`). The set's switch also keeps
the server of each other tool that has one running, `timber serve` and,
where boom is on, `boom host --managed` from boom's first version with that
flag, and not before, by the one list in `nix/modules/servers.nix`, a host
turning one off by
`services.boomdrive.servers.<tool>.enable`; the change that moves
boom's pin to its first version with `boom host --managed`, or Rollway's to
its first with `rollway host`, writes that version there. Each tool is
turned on by a switch of its own, which the set's turns on, so a host without the
set's switch takes the ones it wants, with their herdr plugins, linked
as the set's user (`each-tool-of-the-set-has-a-switch-of-its-own`);
boom's, `services.boom.enable`, is the host's alone, with the set's
switch or without, and boom's own module loads its plugin on each
login's `CLAUDE_CODE_PLUGIN_DIRS`, which the set's marketplace does not
list, and where a host turns it on the modules give Flume's agents
`BOOM_DRIVE` in `services.flume.settings.agents.drive_variables`, so
each agent Flume starts reads and writes boom's records of its place's
drive, a host's own list winning whole
(`flumes-agents-take-booms-drive-variable-where-boom-is-on`). Wherever
the modules install Flume, with the set's switch or without, and
`services.boomdrive.version` holds the set's tag, which the flake that
pins the set fills with `lib.pinnedTag`, they give Flume's configuration
the set's version, that tag without its `v`, and each tool's version,
the tag the set's lock pins it at, or none, with a warning, where an input
of the tool holds another file than that lock names
(`nix/tool-version.nix`), from `nix/versions.nix`, which
`lib.versions` reads too, in `[set]`, by `services.flume.settings.set`,
for flume host to tell the cloud
(`the-set-gives-flume-its-versions-in-host-set`;
`flume-reads-the-sets-versions-from-its-managed-layers-set-table`). A host
that sets an option of the runner's, `accounts` or `settings` among
them, fails evaluation, since the set declares none.
Wherever sluice's module is on, the modules name to it, in
`services.sluice.settings.credentials.deny`, each folder in which a tool of
the set keeps its stores, keys and sockets, by the one list
`nix/tool-folders.nix`, a tool that is off among them, once the sluice at
the set's pin declares the key
(`a-check-never-reaches-a-credential-of-its-host`). The change that moves a
tool's pin moves its entry there, and a tool joins the set with one.
With the set's switch and sluice, the modules keep the host's check caches,
`services.boomdrive.caches.enable`, a host's `false` winning: two
compiler cache servers over one sccache folder under the set's user's
home, each a job of the service manager, the merge queue's, which reads
and writes it, and the places', which only reads it, and which a third
job starts again every five minutes once no compile runs through it, so
it lists the folder again; sluice's three
`[[caches]]` entries, the compiler cache's, moon's and Nix's, Nix's
folder `~/.cache/nix` with the nix daemon's socket, which every run
of sluice writes; and the login lines in `environment.extraInit`, which
give every login of the set's user both caches to read and neither to
write, rustc's wrapper holding the places' lock for each compile
(`a-places-checks-share-the-hosts-caches-with-the-merge-queue`).
Each job of the set's that the service manager starts on a timer, the
places' server's refresh and millpond's tick, ends a run once it passes
its bound, by systemd's own limit on NixOS, and on nix-darwin by lines
of macOS's `/bin/sh` held in its plist, which run no program from the
Nix store (`each-interval-job-of-the-set-ends-a-run-at-its-bound`).
With the set's switch, the modules install herdr, Rex, Ghostty,
worktrunk, timber, millpond, whose host configuration they write from
`services.boomdrive.millpond.settings` and whose tick of each drive
`services.boomdrive.millpond.drives` names the service manager runs
once a minute in the job `boomdrive-millpond-tick`, the system
profile's programs first on its `PATH`, or, from millpond 0.6.0 on,
keeps `millpond host` running in that job's place, never beside it
(`the-service-manager-ticks-millpond`), and where Flume is on give
Flume's managed configuration `[host] inbox = "millpond"` and
`[host] sources`, those drives, each a default a host's own wins, so
flume host records each standing follow of each as the drive's source
`headwater-follows`
(`a-drive-follows-releases-by-one-choice-and-one-yes`), headwater, by
`services.boomdrive.headwater.enable`, whose plugin's adapter they name
in millpond's declarations and whose plugin's kinds they give Flume as
the source `headwater`, locking no kind
(`the-set-gives-headwaters-plugin-to-millpond-and-flume-and-locks-no-kind`),
Rollway, by `services.boomdrive.rollway.enable`, which starts no
service and runs nothing at activation
(`rollway-runs-on-hosts-and-in-the-cloud-and-never-in-ci`), and whose
plugin's plan kind they give Flume as the source `rollway`, locking no
kind (`the-set-gives-rollways-plan-kind-to-flume-and-locks-no-kind`),
SecretSpec, by `services.boomdrive.secretspec.enable`, whose user-global
file, `~/.config/secretspec/config.toml` holding `[defaults]` with the
provider `services.boomdrive.secretspec.provider` names alone, they
write for the set's user and each agent user only where that user has
none, a provider holding a secret failing evaluation
(`secretspec-reads-each-key-a-host-holds-for-a-reader-or-an-mcp-server`;
`the-set-writes-secretspecs-provider-only-where-a-user-has-none`), and
the set's own Boomdrive launcher, a menu-bar app on macOS and a desktop
entry on Linux, with the one entry `Default stream`, that runs
`flume open`, a host making its own entries by the launcher's override,
write herdr's configuration, `[terminal] shell_mode = "login"`, as
the set's user only where their home has none, so a pane Flume opens
runs Flume's pane shell on Linux as on macOS
(`the-set-starts-herdrs-pane-shells-in-login-mode`), and link the set's
herdr plugins with herdr's own command. With the
set's switch and a
collector the host names in `services.boomdrive.claude-code.telemetry`,
they write Claude Code's managed telemetry document,
`10-boomdrive-telemetry.json` in Claude Code's `managed-settings.d`,
which every session on the host reads
(`the-set-sends-claude-codes-telemetry-only-to-the-hosts-collector`), and
turn Flume's and sluice's own telemetry on to that
collector, by `services.flume.settings.telemetry` and
`services.sluice.settings.telemetry`, each tool keeping which of its
signals it sends (`the-module-gives-each-tool-the-settings-the-set-knows`).
Wherever they install Flume, with the set's switch or without,
they write Claude Code's managed transcripts document,
`10-boomdrive-transcripts.json` beside it, holding
`services.boomdrive.claude-code.cleanupPeriodDays` alone, a year by
default, so every session on the host keeps its transcript that long
(`the-set-keeps-claude-codes-transcripts-a-year-wherever-it-installs-flume`).
With the set's switch and Flume, each activation installs the
set's marketplace and the Claude Code plugins of the tools it installs
into every Claude Code home of Flume's
accounts and the default home, by Claude Code's own `claude plugin`
commands alone, changing nothing else there
(`the-set-installs-its-plugins-into-claude-code-only-by-claude-codes-own-commands`).
The agents' two users are a setting,
`services.boomdrive.agentUsers.enable`, off by default with the set's
switch or without, so a person's own computer with no cloud runs its
agents as the person, which the cloud's setup turns on for a host that
nobody sits at
(`a-persons-own-mac-with-no-cloud-runs-agents-as-the-person`): with it
on, the modules make two system users,
`services.boomdrive.agentUsers.operation.name`, `boomdrive-operation`
by default, the operation phase's, and
`services.boomdrive.agentUsers.construction.name`,
`boomdrive-construction` by default, the inception and construction
phases' (`agents-run-as-two-users-of-their-own`), each in a group of its
own alone with a login shell and a home that only it reads, on
nix-darwin of the fixed ids 470 and 471 that a host may change, and one
sudo rule lets the set's user alone run any program as either, with no
password; they give Flume, sluice and timber nothing of the users
(`the-set-makes-the-agents-two-users-and-lets-only-the-sets-user-run-as-them`).
On macOS, wherever Flume's module declares its agent `flume-host`, the
module runs `flume host` from a copy at
`/Library/Application Support/Boomdrive/flume` that each activation
signs, before the agents load, with the host's own code-signing
identity, `Boomdrive runner` in its System keychain, so a grant of
macOS privacy access holds for every later build
(`on-macos-flume-hosts-service-runs-a-signed-copy`), and keeps
`flume.version` beside it, the bytes of the one beside the package's
flume, so the copy gives the version its package installed
(`a-tool-reads-its-version-from-the-package-that-installed-it`). On
a Linux machine whose system is somebody else's, `lib.userPart.<system>`
of the flake gives one user's part as one path, `nix/user-part.nix`: it
evaluates the NixOS module with a stand-in for each part of NixOS that
the set's modules set or read, so the change that moves a tool's pin to a
module that sets one more gives it a stand-in there, or a refusal. The
path's own `switch`, `nix/user-part.sh`, puts it in place as the user's
Nix profile `boomdrive` with no root, and an earlier generation's goes
back. `checks.aarch64-linux.user-part` runs both in a guest, and no
workflow or gate runs it. The
flake gives a shell, `devShells.<system>.default`, that starts herdr.
The
workflow `.github/workflows/cache.yml` builds every package of every
system the flake gives and pushes it to the family's cache, `boomdrive`
on Cachix, once for each release: it starts itself at the end of each run
of `timber.yml` that a push of `main` started and that passed, and builds
the release's tag at that head, or nothing where the publish named no
release, since a tag that a job's own token pushes starts no workflow. It
also runs by hand, and at no push
(`the-set-reaches-a-host-from-the-familys-cache`). It also boots a NixOS system with the module
on `aarch64-linux`, its guest emulated on GitHub's arm runner, the job
`boot (aarch64-linux)`, whose check no machine's deployer reads
(`the-persons-machines-take-beta-and-other-peoples-take-stable`). The
boot also starts one place with the set's Flume, its agent Flume's
stand-in for Claude Code under an account that names it as a host's
account names Claude Code, under zsh and NixOS's own startup files, and
passes only once its one stage ends delivered at its first start
(`the-boot-starts-a-place-before-a-set-reaches-a-box`).

sluice's Actions pool, `forge` in `.config/sluice.toml`, runs in
`.github/workflows/sluice.yml`, and a pull request's head in
`.github/workflows/sluice-pr.yml`. `sluice init actions --force` writes
both from `.config/sluice.toml`, and each job runs sluice only as one step
of its own action, at the commit that `[pools.forge]`'s `action` gives,
v2.0.0's with the sluice that finds moon's and proto's plugins at their
new address, so a new version of the action moves that key and the command
writes the steps
(`a-tool-runs-in-a-workflow-only-as-one-step-of-its-own-action@4eca4291451e`;
`sluice-runs-in-a-workflow-by-its-own-action@ac4acdec6758`).
`sluice.yml`'s one sign job signs a dispatched run and a pull request's
head alike, holds no secret and records nothing: the host that leads the
branch reads the signed result from the workflow run and records it
(`the-leading-host-records-a-pools-signed-result@493f8781b50e`).
`[place]` gives the pool five checks, on `linux-x64`: `root:release-install` and
`nix:release-versions`, which make `install.sh` and `versions.json`, the
flake's two outputs, `aws-codebuild:release-pool` and
`aws-codebuild:release-run-machine`, which copy the two outputs of the
component `aws-codebuild`, and `site:archive`, which makes the site's.
`.config/sluice.toml` requires all five of every branch, or none, and a
branch that requires none makes no version
(`a-version-holds-every-file-built-for-its-own-merge`). Its run
job then pushes the files it made to timber's store, where a publish takes
them. Its `setup` is `nix` and then
`proto`: `versions.json` reads the versions of ghostty, secretspec and
rex from the flake, and no pin of `.prototools` gives them
(`a-github-hosted-job-gets-nix-only-from-a-setup-its-policy-names`).
`[place]` keeps every other check on the hosts, so deneb, whose
`sessions` each branch's gate trusts beside `forge`, runs each on
`macos-arm64`.
boomdrive departs from `every-merge-and-each-deploy-runs-one-timber-workflow`
in three workflows beside `timber.yml`, `cache`, `pages` and `pool-images`: the family's
cache is no installation that timber applies yet, since each needs a
`nix` setup, which timber's action does not give, and to name its
machine, which timber's policy does not read
(`the-familys-nix-cache-is-installations-of-the-flake-that-timber-applies`),
`pages` publishes the site, whose versions no installation of
timber's deploys, and `pool-images` would push the images of a pool on AWS
CodeBuild, which no target of timber's puts into a public registry.
`pool-images` is off: it starts by hand alone, and its job is skipped until
a person sets the repository's variable `POOL_IMAGES_REGISTRY`. It needs
two things more, `templates/aws-codebuild/images/programs.json` and a step
that signs in to the registry. It departs from three claims more:
`a-workflow-runs-the-repositorys-tasks-with-the-tools-the-tree-pins`, since
its steps build and push the images themselves;
`a-tool-runs-in-a-workflow-only-as-one-step-of-its-own-action`, since
`images.ts` runs `timber verify --proof`, for which timber's action has no
step; and
`a-github-hosted-job-gets-nix-only-from-a-setup-its-policy-names`, since no
policy covers a job that is neither a pool's nor timber's, and a step
installs Nix for timber.

Boomdrive's versions come from its Conventional Commits
(`boomdrives-version-is-git-cliffs-from-its-conventional-commits`):
on each landing of `main`, the workflow `timber`,
`.github/workflows/timber.yml`, publishes. `timber init actions` writes
it, but for the line `registry`, and its one job is one step, timber's
action, which on a push runs timber's publish. The publish names and
tags each version of the set, `v<version>`, on the commit of `main` that
landed (`a-versions-tag-names-the-commit-that-main-landed`), and renders
its notes under `cliff.toml`, which names no output and holds no
`[bump]` (`a-versions-notes-are-rendered-by-the-version-rules-tool`;
`a-release-commit-is-an-option-that-writes-only-git-cliffs-outputs`),
and the action then follows each version it named
(`mains-ci-job-runs-timber-follow-after-its-publish`;
`every-merge-and-each-deploy-runs-one-timber-workflow`). The cloud's
dispatch starts the same job for each deploy, the GitHub release among
them.
timber's policy, `.config/timber.toml`, declares three components, the
flake, `flake`, the site, `site`, and the pool's template,
`aws-codebuild`. The flake's paths are every path of
the tree but the site's, `site/`, `site-address/` and
`.github/workflows/pages.yml`, the policy library's, `policies/`, and the
template's, `templates/` and `.github/workflows/pool-images.yml`,
the ones `cliff.toml`'s `exclude_paths` holds, so a landing that changes
only those makes no version of the flake and is in none of its notes.
The component `site`'s are `site/`, `.prototools` and `devenv.lock`, and
its versions are tagged `site-v<version>`. No installation follows them,
so timber deploys none. The library, `policies/`, holds the recommended policy,
`policies/recommended.toml`, and the policy format, one JSON Schema for
each version under `policies/format/`, documented in
`policies/README.md`. boomdrive publishes no version of it
(`the-policy-library-is-the-core-plugin-boomdrive-in-a-repository-of-its-own`),
and the tags `policies-v*` stay, whose newest `policies:lint` holds each
released format to
(`a-policy-names-its-format-and-every-released-format-stays-readable`).
`root:component` holds each tracked file to exactly one of the flake's
paths and `exclude_paths`. The flake has
the two outputs `install.sh` and `versions.json`, each a file that its
moon task makes, `root:release-install` and `nix:release-versions`,
which a branch's gate requires with the other files' tasks or not at all, and
sluice's pool runs, so timber's publish
takes both files from its store and builds none,
and the GitHub release that follows `stable` attaches both
(`each-release-carries-install-sh-and-versions-json-as-the-flakes-outputs`).
Its `[version]` holds the bump, a breaking change bumping the minor
version while the major is 0, and a version counts only with a provenance that
`main`, the workflow identity of `timber.yml` on `main`, signed, and a
verdict of each of the five tasks that `forge`, the pool's, signed
(`timber-signs-in-a-ci-job-by-its-workflow-identity`). Each release
of the flake reaches the family's cache through the workflow `cache`,
which starts once the run of `timber.yml` that published and followed it
passed. Every branch's gate runs
`root:commits`, which holds every commit since the newest release tag
to the convention, by git-cliff under `cliff.toml`'s
`require_conventional`. No file of the tree names a version, and no
workflow line makes a commit, a tag or a release
(`no-file-of-a-tree-carries-a-version`). The runner names its root
tree and its build, never a version or a commit
(`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`).
A flake that pins the set fills `services.boomdrive.version` with
`lib.pinnedTag` of its own lock, and the modules give Flume's `[set]`
that tag's version and each tool's, the tag the set's lock pins it at,
or no `[set]` without it
(`the-set-gives-flume-its-versions-in-host-set`). A version's notes
name, after git-cliff's groups, each step that a host takes by hand to
move to it, from the commits' footer `Host-move: <the step>`, which
keeps a commit in the notes whatever its type, a change that moves
sluice or Flume to a breaking release naming the reset that release
asks (`an-upgrade-of-flume-or-sluice-starts-with-no-state`), each folder
of that state by name as the README gives them, and end with one line
that names `versions.json`, beside `install.sh`, which holds each tool
of the set, its version and the SemVer range of its versions that the
set runs with (`each-release-names-each-tools-version-range`). The
install, `install.sh` at the root, adds the set at the tag of the
release that GitHub marks latest, or at the tag `--version` names,
flume, sluice, herdr with its plugins, Rollway and git, with no runner
and no crew, to a Mac's Nix profile, installing Nix at the person's asking,
then runs `flume host attach --cloud <address> <code>` with the
profile's own flume from its flags `--cloud` and `--code`, or, given
neither, names `flume host attach` and crew's flake,
`github:boomdrivedev/crew`, for a host that runs crew; it finds a host
whose Nix sets up the set by flume's file linked into the store, and the
set already installed by the profile's elements.
`install.sh --uninstall` takes out of the profile only the elements
that this release's install or an earlier one adds, an earlier release's
runner and crew among them, and boots out the launch agents that an
earlier release's `boomdrive setup` loaded, asking first, and keeps
Nix, the cache's lines, each tool's data and settings, and the
repositories
(`the-one-install-is-a-script-that-adds-the-set-from-the-flake`).
`root:install` tests its choices, the command line's refusals as one
table of cases in `install-cases/usage/`.
`devenv shell -- release-preview` shows the notes since the newest tag,
headed `Unreleased`, since timber's publish names the version.

The template of a pool on AWS CodeBuild is `templates/aws-codebuild/`, the
moon project `aws-codebuild`, in TypeScript on bun: `pool.yaml`, a whole
pool, and `run-machine.yaml`, one more run machine, two CloudFormation
templates by which a team makes a pool in its own AWS account
(`one-public-template-makes-a-codebuild-pool-of-three-sorts-of-project`).
Its names, folders, variables and commands are a contract with sluice and
timber, so a change to one is a change to three repositories. Its tests ask
the templates' policies by a reader of their own, `test/pool.ts` and
`test/policy.ts`, and no check of it calls AWS. `aws-codebuild:size` fails a
template over 50,000 bytes, since CloudFormation takes 51,200 in a call, so a
reason goes to its `README.md` and not to a comment. `prove.ts` shows the pool in
a real account: operations runs each of its twelve points once in an
account before a pool's first use there, and no check runs it. `images.ts`, also the task
`aws-codebuild:images`, makes the pool's two images for both processors from
the recipe `images/Dockerfile`: it takes sluice and timber at the versions and
SHA-256s of a file, `images/programs.json`, which is not there yet, or a
team's own by `--programs`, and builds nothing until `timber verify --proof`
counted each release's proof under `images/trust/`
(`an-install-runs-a-release-only-once-its-provenance-is-verified`).
`aws-codebuild:images-try` builds the real recipe with made-up archives and
runs what came out. Both need a container daemon, so no gate runs either:
run `images-try` after a change of the recipe or of `images.ts`. No file of it
names a repository, a team or an account but `111122223333`. It is the
component `aws-codebuild`, tagged `aws-codebuild-v<version>`, whose outputs
are the two templates as the tree has them. A version's notes hold
git-cliff's groups alone, and a landing that changes only the template makes
no version of the flake.

Boomdrive's site is `site/`: the Method, its field notes and the
fleet's measurements, an Astro site on bun, the moon project `site`,
served at `https://boomdrive.dev` and published from `main` by the
workflow `.github/workflows/pages.yml` at each push that changes it. Its
rules are claims in Boom, as boomdrive's are, and its working rules are
`site/CLAUDE.md`. `site:archive` builds it into `boomdrive-site.tar.gz` in
the pool, with crew's setup skill at the revision `devenv.lock` pins, and
timber publishes each version. The site's Worker, `boomdrive-site`
(`site/wrangler.jsonc`), holds no address and nothing deploys it. Its
address is `site-address/`, the moon project `site-address`: an Alchemy
program that declares `boomdrive.dev`'s records in Cloudflare and the
Pages site's custom domain on GitHub
(`boomdrive-dev-serves-the-site-at-its-apex-and-each-live-stage-at-a-name-under-it`).
Its apply, `devenv shell -- moon run site-address:apply`, is the user's
alone, from their Mac, signed in by their own logins: no agent, gate or
workflow runs it. A commit that changes only the site or its address is
in no notes of the flake's.

Boomdrive is licensed MIT OR Apache-2.0, of which each user takes one,
`LICENSE-MIT` and `LICENSE-APACHE`, and its copyright line names MadSwan
LLC; a contribution comes in under the same licenses with a Developer
Certificate of Origin sign-off on each commit, as `CONTRIBUTING.md`
says (`each-tool-is-licensed-mit-or-apache-2-0`,
`each-tools-copyright-line-names-madswan-llc`,
`a-contribution-comes-in-with-a-dco-sign-off`). `root:licenses` reads
the license of each crate the workspace's build resolves with cargo-deny
against `deny.toml`, and fails a crate with none or with one off its
list (`a-tools-dependencies-leave-its-license-free`).

## Structure

The drawing of the structure, in C4, is `structure/`: this repository's part is `structure/boomdrive.c4`, and `structure/shared/` is what every repository's drawing takes.
A box or an arrow changes in the commit that changes its code, and `root:lint-structure` checks the drawing.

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

**Specs.** A fix or a chore that changes what a spec under
`openspec/specs/` states edits that spec's text in the same commit as
the fix. It writes no OpenSpec change: no proposal, no design, no tasks
and no archive. An OpenSpec change stays the way a change, new
behaviour designed as one, alters the specs: a proposal, a delta spec,
and tasks, validated with `openspec validate --strict` and archived
with `openspec archive`, so the spec reconciles, in the same branch as
the work. The person, 2026-12-18: "It just seems ridiculous to write an
OpenSpec change for what amounts to one tiny config version fix".

## Rules and decisions

**Rules and decisions.** boomdrive's rules and decisions are claims in
Boom, and this repository keeps none of its own. Before you change a
file, read the claims that bind it: `boom query --path boomdrive:<file>`.
`boom query --repository boomdrive` gives every claim that stands for
boomdrive, and `boom search <words>` finds a claim by its words. Only an
accepted version binds work. A design or a commit that relies on a claim
names it. One that departs from a claim names it and says why. Where a
claim and any other document disagree, the claim wins.

A new rule or decision that guides other work in its scope (the whole
system, a context or this repository) is proposed to Boom as a claim,
with `boom propose` and its provenance; what one change builds stays in
its OpenSpec change
(`boom-holds-an-invariant-or-a-decision-only-where-it-guides-other-work`).
A change to one is a new version of the claim that covers it. A claim
cites another claim by its name, never by a number. The claim stays
proposed until the person accepts it in Boom. No one writes a rule or a
decision as a file.

## Builds are the scarce thing

An edit runs only the checks of its own part. That is a goal of this
repository, as much as a passing gate.

- Moon reuses a result when no input of the task changed, and every
  worktree of a clone shares those results. So a task names as inputs
  only the files that it reads, and a slow test or lint that names
  nearly every crate is a fault to mend, not a fact to live with. Here
  `boomdrive:lint` and `boomdrive:test` name four of the seven crates.
- Before you add a crate, a dependency between crates, or an input: ask
  which slow checks each later edit will then run. Put logic where few
  others depend on it.
- See what an edit costs: `sluice exec main -- moon run <project>:<task>
  --summary`. A check of more than 30 seconds that ran though your edit
  can't change its answer goes into your report, with its input that is
  too wide.
- Run a build in the background and go on working.

When to run tests:

- Not after each edit. Finish a piece that can work, then test it once.
- Commit the piece, then run `sluice exec <branch>`, the branch your
  work lands on, and change nothing until it ends. It asks Moon for what
  your change affects, saves each pass, and the merge reuses it. A
  `moon run` by hand saves nothing, and the merge runs it again.
- After a failure, run the failed test alone until it passes.
- Then submit.
- Start tests through Moon, not `cargo test`: a run past Moon reuses
  nothing and saves nothing. One test while you debug is the exception.

## Checks

Every tool runs through the shell, one command at a time:
`devenv shell -- <command>`, but a build, a check or a test, which runs as
`sluice exec main -- <command>`. moon runs the checks, tagged by layer
(`.moon/workspace.yml`); `.config/sluice.toml` says which layers and tasks each
branch requires, as the preset Prototype asks, which `.config/policy.toml`
extends (`a-preset-is-a-policy-that-a-repository-extends`). `bolt/*` requires
`check-static`, and `main` requires `check-static`, `check-unit` and
`check-subcutaneous`, each for the projects a candidate affects. No merge
requires `check-contract` or `check-e2e`. A test's layer is what it touches
(`logic-is-tested-as-units-and-few-tests-run-the-binary`), and a task whose suite
holds tests of several layers carries the tag of each. `nix:set-lists`, in
`check-static`, evaluates the flake, writes each system's list of its store paths
to `dist/set-<system>` and builds nothing. Beside them every
branch requires all five tasks that make a version's files in sluice's pool, or
none of them: `site:archive`, which makes the site's file, and
`root:release-install`, `nix:release-versions`, `aws-codebuild:release-pool` and
`aws-codebuild:release-run-machine`, which make the files of the flake and of the
pool's template. `boomdrive:count`, the
count of a crew part's passes on a paused clock,
`crates/boomdrive/tests/parts.rs`, is in `check-subcutaneous`, so each landing on
`main` runs it (`a-host-fetches-only-for-an-act-even-under-load`).

| layer | what | who requires it |
|---|---|---|
| `check-static` | each crate's format (rustfmt) and lint (clippy -D warnings), which is its type check too (`one-task-per-check`); the policy library's format (taplo), lint (each released format unchanged) and type check (each policy against its format's schema); the example's format (shfmt), lint (shellcheck) and type check (macOS's /bin/sh); the flake's format (nixfmt), lint (statix, deadnix, actionlint) and type check, evaluated and never built; the root's format (treefmt), its workflow's lint (actionlint), the license of each crate the workspace's build resolves (cargo-deny) and the commits since the newest release tag (git-cliff); the site's type check (astro check) and its workflow's lint (actionlint); the site's address's format (biome), lint (biome) and type check (tsc); the pool's template's format (biome), lint (biome), type check (tsc), two checkers of its templates (cfn-lint, cfn-nag), their size (`size.ts`) and its images' workflow's lint (actionlint, `aws-codebuild:workflow`); the models' check (allium); the drawing's check and format (LikeC4, `root:lint-structure`); the specs and each open change, validated as it would archive (`root:openspec`, plugin-openspec's program `check-openspec`, pinned in `devenv.yaml`, tagged `check-openspec` too); each system's list of the flake's store paths, `dist/set-<system>`, evaluated and never built (`nix:set-lists`); the flake's Mac scripts read by macOS's /bin/sh, bash 3.2.57 (`nix:mac-sh`); the component's paths (`root:component`); the site's build (`site:build`) | main, `bolt/*` |
| `check-unit` | the tests of `boomdrive`, `boomdrive-control`, `boomdrive-crew`, `boomdrive-hosted`, `boomdrive-versions`, `boomdrive-answers`, `site-address` and `aws-codebuild` | main |
| `check-subcutaneous` | the tests of `boomdrive`, `boomdrive-crew`, `boomdrive-hosted`, `site-address` and `aws-codebuild`, over stand-ins; the count of a crew part's passes (`boomdrive:count`); the flake's tests, evaluated and never built, with its scripts run on stubs (`nix:test`); the policy library's tests (`policies:test`) | main |
| `check-contract` | the tests of `boomdrive` and `boomdrive-answers`, which run the set's own programs or readers; of `boomdrive-crew`, which run git and recfix; of `boomdrive-control` and `boomdrive-hosted`, which run the shared cases of the control plane; the notes that git-cliff renders (`root:releases`) | no gate |
| `check-e2e` | the tests of `boomdrive`, `boomdrive-program` and `boomdrive-versions`, which start the built program; the install's scenarios (`root:install`); the example's script run on stubs that sign nothing (`examples:test`); the built site's links, its archive and its Worker's answers (`site:test`) | no gate |
| none: `nix:tree`, run by its name | the runner built by nix at two commits with one tree, one path for both, its `--version` naming git's tree | no gate |
| none: `root:release-install` and `nix:release-versions`, by their names | the two files of each version of the flake, `dist/install.sh`, the tree's own, and `dist/versions.json`, by nix's evaluation of the flake, on GitHub in the pool `forge` alone | main, `bolt/*` |
| none: `aws-codebuild:release-pool` and `aws-codebuild:release-run-machine`, by their names | the two files of each version of the template, `dist/pool.yaml` and `dist/run-machine.yaml`, the tree's own, on GitHub in the pool `forge` alone | main, `bolt/*` |
| none: `aws-codebuild:images-try`, run by its name | the recipe of the pool's two images, built for both processors with made-up archives by a container daemon, and what each image runs | no gate |
| none: `site:archive`, by its name | the site's file of each version, `dist/boomdrive-site.tar.gz`, built with bun alone and held to every page, every diagram, `404.html` and crew's skill, on GitHub in the pool `forge` alone | main, `bolt/*` |

Run suites through sluice, so the agents on this host take turns under
its bound. The merge queue runs the gate one time: `#check-static`, on
`main` `#check-unit` and `#check-subcutaneous` too, and, in the pool where a
branch requires them, `site:archive` and the four tasks of the flake's and the
template's files. The projects are those `.moon/workspace.yml` lists:
`boomdrive` (`crates/boomdrive`), `boomdrive-control`
(`crates/boomdrive-control`), `boomdrive-crew` (`crates/boomdrive-crew`),
`boomdrive-hosted` (`crates/boomdrive-hosted`), `boomdrive-program`
(`crates/boomdrive-program`, the program, which alone holds its tree id),
`boomdrive-versions`
(`crates/boomdrive-versions`, the reader of a release's `versions.json`,
which `nix:test` runs), `boomdrive-answers`
(`crates/boomdrive-answers`, the check that each tool of the set reads what
the others print, whose `README.md` holds the recipe and the list of who
reads what), `nix` (`nix/`, which
owns the flake, `.github/workflows/cache.yml` and
`.github/workflows/timber.yml`), `policies` (`policies/`, the policy
library), `examples` (`examples/`, the family's example, one script from
a claim to `main` that a person runs by hand, with its `format`, `lint`,
`typecheck` and `test`), `site` (`site/`,
which owns `.github/workflows/pages.yml`), `site-address`
(`site-address/`), `aws-codebuild` (`templates/aws-codebuild/`, the
templates of a pool on AWS CodeBuild, which owns
`.github/workflows/pool-images.yml`) and `root`, which owns sluice's pool's two workflows,
`.github/workflows/sluice.yml` and `.github/workflows/sluice-pr.yml`.

Every build, check or test you run, a quick, narrow one such as
`cargo check`, a `cargo test` of one crate or one unit test among them,
runs as `sluice exec main -- <command>`, so sluice counts it in the
host's one count of cores and memory, and it waits for room
(`every-build-and-test-of-an-agent-counts-in-its-hosts-room`). When
`sluice exec` misbehaves, find the cause and fix it or report it; don't
route around it. A project's
`test` always runs its whole suite and takes no argument after `--`; a
run narrowed to some tests is its project's `test-files`, which is never
cached, as
`sluice exec main -- moon run boomdrive:test-files -- --test rules`.
`sluice exec main -- moon run :#check-static` runs a bolt's gate, and
`sluice exec main -- moon run :#check-static :#check-unit :#check-subcutaneous`
`main`'s.
`sluice exec main -- check-openspec` checks the specs and each open change.

## Commits

Stage by pathspec and commit the paths you wrote: `git add <paths>`, then
`git commit -m "<subject>" -- <paths>`. Never `-a`, never `add .`.
Conventional Commits subjects, scope the part of the tree touched.
