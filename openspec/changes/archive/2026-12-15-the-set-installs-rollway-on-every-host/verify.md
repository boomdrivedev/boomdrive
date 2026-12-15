# Verify: the-set-installs-rollway-on-every-host

Verified on `change/the-set-installs-rollway-on-every-host` at `5c8d5736`, against `bolt/a-newcomer-runs-the-family-end-to-end`, on 2026-12-15.

Outcome: the checks pass, every task is done, the change passes OpenSpec's strict check, and the work meets each requirement and scenario of its specs. The change is ready to archive.

## The checks

`sluice exec bolt/a-newcomer-runs-the-family-end-to-end`, run once with no command: **passed**, 31 tasks, 25 of them replayed from earlier results, and 6 results recorded under their keys for `5c8d573`. Among them: `nix:typecheck` ("every case holds"), `root:commits` ("no errors in 12 commits"), `root:format` (847 files, 0 changed), and each crate's format, lint and type check, `boomdrive:count`, `site:check` and `site-address:typecheck`.

The bolt's gate is `check-static`. It runs no test, so `nix:test` and `root:install` did not run in this stage. The work holds the scenarios those tests prove, as read below.

## OpenSpec

- `openspec instructions apply --change the-set-installs-rollway-on-every-host --json`: state `all_done`. All 13 tasks are done (1.1 to 8.1).
- `openspec validate the-set-installs-rollway-on-every-host --strict`: "Change 'the-set-installs-rollway-on-every-host' is valid".

## The specs against the work

### family-packages

- **Every system's packages.** `nix/tests/outputs.nix` and `nix/tests/typecheck.nix` name `rollway`. The flake gives 21 packages for each system: the twenty named, and `default`.
- **Every system's versions; The tree's versions.** `lib.versions.aarch64-darwin` and `lib.versionsJson` name the eleven tools, `rollway` among them. Rollway's `version` is `0.2.2` and its `requires` is `>=0.2.2, <0.3.0`, the range that `nix/tool-requirements.nix` names. `nix/tests/versions.nix`'s `tools` and `tagged` name `rollway`.
- **Rollway named by no release tag.** `flake.nix` names `github:boomdrivedev/rollway/v0.2.2`, and the lock locks `v0.2.2` at `62b3b95f`. v0.2.2 is the release that GitHub marks latest. `nix/tests/tags.nix` holds `rollway` to a release tag. `nix/tests/packages.nix` adds the case *Rollway named by no release tag*, which expects one failure naming `rollway` and `main`.
- **Rollway through its own flake.** `packagesOf` inherits `inputs.rollway.packages.${system}.rollway` unchanged, and the set keeps no hashes of its own for Rollway. The package's `meta.mainProgram` is `rollway`. Each of the 18 git packages in v0.2.2's `Cargo.lock` has its entry in Rollway's own `nix/packages/git-crates.nix`. The case *Rollway through its own flake* holds the `drvPath` and the program.

### service-modules

- **The modules install Rollway by its own switch.** `nix/modules/apps.nix` gives `services.boomdrive.rollway.enable` by `switch`, whose default is `services.boomdrive.enable`. It gives `services.boomdrive.rollway.package` by `installed`, whose default is the set's `rollway` and which may be `null`. `(installing "rollway")` puts the package in the system profile only where the switch is on and the package is not `null`. `nix/tests/apps.nix` adds the seven scenarios' cases on each platform, each as the delta names it. *Rollway without the set's switch* takes away nix-darwin's primary user and names no `services.boomdrive.user`.
- **The modules run nothing of Rollway's.** Rollway's only mentions under `nix/` are in `apps.nix`'s switch, `nix/boot.nix` and `nix/tool-requirements.nix`. No module writes a file of Rollway's, gives a setting of Rollway's or names it in a unit, agent or activation step. *No step of Rollway's* reads each step for the store path of the set's `rollway`.
- **Without the set's switch, only the tools turned on.** `everyTool` and the switches that *Every tool turned on without the runner* turns on both name `rollway`. *Nothing turned on* and *Only the tools turned on* read `setsPackages`, which now holds `rollway`.

### install

- **The set added; Rollway named in what it adds; No runner and no crew.** `install.sh` adds `$flake#rollway` after `$flake#herdr-plugins` in its one `nix profile add`. Before it asks, it says "flume, sluice, herdr with its plugins, Rollway, and git". `check-install.sh`'s `add` and *The set added* expect both. `--version v0.55.12` expects `$given#rollway` too.
- **This release's set.** `of_the_set` takes `packages.aarch64-darwin.rollway`. `install-cases/profiles/release.json` holds a `rollway` element of the same flake. The case expects `profile remove flume herdr herdr-plugins rollway sluice git`.
- **The set beside the person's own packages; A git that the install did not add; A remove that fails.** These are unchanged: `set.json` holds no Rollway, and the uninstall's other paths do not change.

### binary-cache

- **The runner is pushed with its tools.** `.github/workflows/cache.yml` is unchanged and builds the flake's packages by its list. `nix/tests/workflow.nix`'s `pushed` names `rollway` after `headwater-boomdrive-plugin`.

### booted-system

- **Each tool's answer; Rollway's answer is its revision; Every tool installed answers.** `nix/boot.nix`'s `tools` and `nix/tests/boot.nix`'s answers name `rollway` after `headwater`. Rollway's answer holds `package.src.rev`, which evaluates to `62b3b95fad0d36140b7497da0a0e790dd2c5946d`, the revision of Rollway's tag in the lock.

### The words

The README, `CLAUDE.md`, and `flake.nix`'s `description` and header name Rollway as task 7.1 says.

### What no task changes

The diff touches no crate, nothing under `.github/`, no file of `nix/modules/` other than `apps.nix`, no `nix/shell.nix` and nothing under `site/`.

## Claims

The change relies on the proposed version `the-one-install-is-a-script-that-adds-the-set-from-the-flake@cc8069611425`. That version names Rollway's command line among what the install adds, and the change names it. The accepted version, `dcf1dc4b6cf6`, does not name Rollway. The person accepts the new version in Boom. Archiving does not wait for that.

The change also cites `rollway-runs-on-hosts-and-in-the-cloud-and-never-in-ci@7616574a9089`, `rollway-is-released-as-millpond-is@0196bde8ebd9` and `a-tools-flake-takes-each-git-dependency-from-its-lock@39cf83003b1d`, and each of them is accepted.
