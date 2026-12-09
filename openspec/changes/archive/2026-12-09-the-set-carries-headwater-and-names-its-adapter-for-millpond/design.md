# Design

## Context

See `proposal.md` for why. The set today:

- **millpond** comes through its own flake at `v0.1.0`. Its flake fetches its weir crates at evaluation (`cargoLock.allowBuiltinFetchGit`), which the gate's evaluation against no store cannot do, so `nix/packages/millpond.nix` replaces its `cargoDeps` with `importCargoLock` over the same `Cargo.lock`, its git crates fetched by the hashes `nix/packages/millpond-git-crates.nix` holds.
- **`nix/modules/millpond.nix`** gives millpond's switch, package and `settings`, renders millpond's host configuration with `declarations = []` by default, and declares the tick's job, `boomdrive-millpond-tick`, on each platform. The job's line runs `exec /bin/sh millpond-tick.sh <millpond> <inbox>...`. On nix-darwin, launchd runs it with launchd's own `PATH`, `/usr/bin:/bin:/usr/sbin:/sbin`; on NixOS, systemd runs it with the `PATH` NixOS gives a user service.
- **Flume's module** gives `services.flume.sources.<source>`, `kinds_dir` and `roles`, each source the file `~/.config/flume/sources/<source>.toml`, rendered at evaluation and linked by Flume's activation. No module of the set gives a source today. Flume writes no lock of its own accord: `flume kinds lock` records a kind at its hash in a repository's `.config/flume.lock`, or in the host's with `--host`.
- **headwater is not in the set.** No input, package, module or test names it.

headwater's tree, at its newest release `v0.2.1`:

- **Its flake** has the inputs `nixpkgs` and `rust-overlay`, and gives `headwater`, also `default`, for `aarch64-darwin`, `aarch64-linux` and `x86_64-linux`, built from its tree at the workspace version, `meta.mainProgram` `headwater`, with `allowBuiltinFetchGit` for its weir crates at `4b7bdae`. Its `--version` says its version beside its revision. Its Rust is `1.98.1`, the set's.
- **Its Boomdrive plugin**, `plugins/boomdrive`, holds `adapter.toml`, which declares the adapter `headwater` with `command = ["headwater", "capture"]`, `config = "config.schema.json"` and no secrets, and the schema beside it. It holds no kind yet. The change `headwaters-plugin-carries-the-bump-kind` in headwater adds the kind `headwater/bump` and the default rules to the plugin, and its release is the one the set pins.

millpond runs an adapter by its declaration's `command`, as `Command::new` finds it on millpond's own `PATH`, in the declaration's folder, with the schema read beside the declaration.

This design relies on these claims:

- `headwaters-plugin-carries-the-whole-update-path-as-one-package`: the plugin carries millpond's adapter, the kind `headwater/bump` and the default rules, and runs on a drive's host.
- `how-a-set-release-reaches-each-host`: each host's millpond runs headwater's adapter, and its rules launch `headwater/bump` through Flume.
- `the-flakes-set-is-each-tool-at-a-release-tag`: headwater is its own flake's derivation at a release tag, and a tool's plugin from its source at the same tag breaks nothing.
- `plugins-come-from-the-tools-flake` and `a-boomdrive-plugin-is-one-flake-across-the-tools`: the plugin comes from headwater's pin, at headwater's version, and the set takes it through the flake input.
- `each-tool-of-the-set-has-a-switch-of-its-own`: headwater has its own switch, and the set's plugin is the default only beside the set's own headwater.
- `the-module-gives-each-tool-the-settings-the-set-knows`: the plugin's store path is a fact the set knows, which it gives Flume through Flume's own option.
- `a-hosts-sources-declare-where-its-packages-lie-and-holding-one-runs-nothing` and `nothing-from-outside-runs-unlocked`: the source declares where the kinds lie, and only a lock lets one run.
- `a-repository-turns-a-plugin-on-in-one-chore`: the lock is a repository's chore, or a person's.
- `the-service-manager-ticks-millpond` and `each-interval-job-of-the-set-ends-a-run-at-its-bound`: the tick stays the service manager's job, with its bound.
- `the-set-reaches-a-host-from-the-familys-cache` and `each-release-names-each-tools-least-version`: the cache builds every package, and each release names each tool's version and least version.
- `the-set-gives-headwaters-plugin-to-millpond-and-flume-and-locks-no-kind`, proposed with this design (**Claims proposed**).

## Goals / Non-Goals

**Goals:**

- One switch gives a host headwater, its adapter in millpond's declarations and its kinds as Flume's source `headwater`, each of one release.
- The tick starts the adapter's program on every host that installs it.
- The set still evaluates against no store, and the cache holds every new path.

**Non-Goals:**

- **The lock of `headwater/bump`.** The set makes no act of trust (Decision 5).
- **millpond's rules and the adapter's settings.** The default rules, which host runs the adapter and its configuration are the drive's, in millpond's inbox settings, not the host's configuration.
- **The kind's script and the plugin's layout.** Both are headwater's, in its own change.
- **headwater in the shell.** The shell holds the tools a person runs in a checkout, as millpond is not in it.
- **The site.** A change to the tools the site shows is content work (`a-change-to-what-the-site-shows-is-content-work`).

## Decisions

### Decision 1: headwater through its own flake, at its release tag, its git crates by hash

`flake.nix` gains the input `headwater`, `github:boomdrivedev/headwater/v<x.y.z>`, its `nixpkgs` and `rust-overlay` following the set's. The tag is headwater's first release whose tree holds the kind `bump` in `plugins/boomdrive`. The lock locks it.

The set's `headwater` is `inputs.headwater.packages.${system}.headwater` with its `cargoDeps` replaced by `importCargoLock` over the tag's `Cargo.lock`, its git crates by the hashes `nix/packages/headwater-git-crates.nix` holds, each with the revision it was taken at. millpond's recipe, `nix/packages/millpond.nix`, becomes one recipe for both, `nix/packages/with-git-crates.nix`, which takes the package, its source and its hashes. Its tests hold each revision to the tag's `Cargo.lock`, as millpond's do.

`nix/tests/tags.nix` holds headwater to a release tag beside the other tools.

Not taken:

- **headwater's flake's package unchanged.** Its evaluation fetches git at evaluation, which the gate cannot.
- **headwater at a commit of `main`.** The set names each tool by its release tag, and a commit of `main` reports `0.0.0` (`a-build-takes-its-version-from-its-tree`).
- **A recipe of millpond's and one of headwater's.** The two would be the same lines twice.

### Decision 2: The plugin at headwater's tag, at headwater's version

The set gives `headwater-boomdrive-plugin`. Where the tag's flake gives a package of the plugin, the set takes it unchanged, as it takes `boom-claude-plugin`. Where it gives none, `nix/packages/headwater-plugin.nix` copies `plugins/boomdrive` of the set's headwater's source whole, at headwater's version, nothing in it rewritten, as `nix/packages/herdr-plugin.nix` copies a tool's herdr plugin. A test holds the plugin's version to the set's headwater's.

The plugin's kinds folder is the folder of the plugin that holds `bump@<version>/`, `kinds/` at the plugin's top, as Flume lays out a source. `nix/modules/headwater.nix` names it in one place, and a test holds that folder to hold the kind `bump` at the tag.

Not taken: the declaration rewritten with headwater's store path in its `command`. It changes a file of headwater's plugin, and the plugin is then no longer headwater's tree at its tag.

### Decision 3: headwater's switch, package and plugin

A new module, `nix/modules/headwater.nix`, imported by `darwin.nix` and `nixos.nix` beside `millpond.nix`, gives:

- `services.boomdrive.headwater.enable`, on by default where `services.boomdrive.enable` is, a host's own value winning;
- `services.boomdrive.headwater.package`, `nullOr package`, the set's `headwater` by default;
- `services.boomdrive.headwater.plugin`, `nullOr package`, the set's `headwater-boomdrive-plugin` by default where `package` is the set's `headwater`, and `null` where it is not.

Where the switch is on, `package` goes in the system profile. Where the switch is on and `plugin` is not `null`, the module gives millpond and Flume the plugin (Decision 4). The switch off, or `package = null`, installs nothing and gives nothing of headwater's.

headwater needs no user: it starts no service and runs nothing at activation, so `nixos.nix`'s `needing` does not change.

Not taken: headwater's switch tied to millpond's. A host takes headwater for its command line alone, as a person runs `headwater` by hand.

### Decision 4: The plugin's adapter to millpond, its kinds to Flume

Where headwater's switch is on with a plugin, `nix/modules/headwater.nix` sets, each by `lib.mkDefault`:

- `services.boomdrive.millpond.settings.declarations` to `[ "${plugin}/adapter.toml" ]`. A host's own list replaces it whole, as a host's own herdr plugins do. millpond's configuration then declares the adapter `headwater`, and millpond reads its schema beside it.
- `services.flume.sources.headwater.kinds_dir` to the plugin's kinds folder. The source names no `roles`. Flume's module writes and links `~/.config/flume/sources/headwater.toml`, so Flume resolves `headwater/bump@<version>`, the source's name being the kind's first part.

The Boomdrive module writes no file of millpond's or Flume's for this: millpond's file is the one `millpond.nix` already renders, and Flume's is Flume's module's (`a-tools-file-is-written-only-by-its-own-module-by-hand-or-by-a-local-layer`).

Not taken: the operator writing the declaration and the source by hand. Each host would name a store path that changes with each release (`the-module-gives-each-tool-the-settings-the-set-knows`).

### Decision 5: The set locks no kind

No module of the set writes a lock or runs `flume kinds lock`. A lock is the act of trust, since a kind's prompts drive agents with the host's accounts (`nothing-from-outside-runs-unlocked`). A repository records `headwater/bump@<version>` in its `.config/flume.lock` in one chore (`a-repository-turns-a-plugin-on-in-one-chore`), or a person records it in the host's lock with `flume kinds lock --host`. A test holds the activation to name no `flume kinds lock` and no `flume.lock`.

Not taken: the activation locking each kind of the plugin in the host's lock. The set would trust every kind for every repository and every person on the host.

### Decision 6: The tick runs with the system profile's programs on its PATH

The adapter's declaration names `headwater` alone, so millpond finds it on its own `PATH`. The tick's job puts the system profile's programs, `/run/current-system/sw/bin`, first on that `PATH`, on both platforms, whatever adapters the configuration declares:

- on nix-darwin, the agent's `EnvironmentVariables.PATH` is `/run/current-system/sw/bin:/usr/bin:/bin:/usr/sbin:/sbin`, launchd's own after the profile's;
- on NixOS, the service's `path` is `[ "/run/current-system/sw" ]`, which NixOS puts first in the service's `PATH`.

The bound's lines on nix-darwin name each program by its full path, so the `PATH` changes none of them (`each-interval-job-of-the-set-ends-a-run-at-its-bound`). The job's line and `millpond-tick.sh` do not change.

Not taken:

- **headwater's own `bin` alone on the tick's `PATH`.** It ties millpond's job to one adapter, and a host's own adapter of its own declarations finds nothing.
- **The `PATH` set in the job's line.** The line would hold an unquoted `$PATH`, and the service manager already gives each job its environment.

### Decision 7: headwater's version and least version

`nix/least-versions.nix` names `headwater` at the pinned tag's version, since the set relies on the kind that release adds. `lib.versions` names headwater with no change of `flake.nix`'s own, as it reads the least versions' names, and `nix/tests/versions.nix` lists it among the tools.

### Decision 8: The boot

`nix/boot.nix`'s `tools` gains `headwater`, after `millpond`. Its answer is `headwater --version`, which holds the set's headwater's version. `nix/tests/boot.nix` lists it in the answers, so *Every tool installed answers* holds with headwater in the boot's profile.

### Decision 9: The tests

Every case runs against no store, as `nix/check.sh` does.

- **`nix/tests/typecheck.nix`** and **`nix/tests/outputs.nix`**: *Every system's packages* lists `headwater` and `headwater-boomdrive-plugin`.
- **`nix/tests/tags.nix`**: `headwater` joins the tools a release tag names, and `nix/tests/packages.nix` gains *headwater named by no release tag*.
- **`nix/tests/headwater.nix`**, new, imported by `nix/tests/default.nix`: *headwater through its own flake*, *A git crate held at another revision*, *The plugin at headwater's tag*, *A plugin other than its headwater*, and the module's cases of the requirements in `specs/service-modules`, each on nix-darwin and on NixOS.
- **`nix/tests/millpond.nix`**: *millpond's host configuration* expects the set's adapter in `declarations` with the set's switch, and *The tick's PATH* is added on each platform.
- **`nix/tests/apps.nix`**: *Every tool turned on without the runner* turns on headwater's switch and expects the set's `headwater`.
- **`nix/tests/versions.nix`**, **`nix/tests/workflow.nix`** and **`nix/tests/boot.nix`**: headwater, and the plugin in `pushed`.

### Decision 10: The words

The README's **Installing with nix** names headwater among the set's tools, through its own flake at its release tag with its Boomdrive plugin, `headwater-boomdrive-plugin`, from the same tag. It names `services.boomdrive.headwater.enable`, `package` and `plugin`; says that the plugin's adapter is in millpond's declarations and its kinds are Flume's source `headwater`; says that the tick runs with the system profile's programs on its `PATH`; and says that a repository or a person locks `headwater/bump`, which the set does not. The profile line may add `github:boomdrivedev/boomdrive#headwater`. `CLAUDE.md`'s description of the flake names headwater beside millpond, and `flake.nix`'s `description` names headwater.

## Risks / Trade-offs

- [No release of headwater carries the kind yet] → The lock names a release tag, never a commit (Decision 1). The build waits on headwater's release of `headwaters-plugin-carries-the-bump-kind`. The task that pins headwater checks the tag's tree for the kind, and stops short with `flume needs` where no release holds it.
- [headwater's release puts the kinds elsewhere in the plugin] → The module names the kinds folder in one place, and a test holds it to the folder that holds `bump@<version>/` at the tag (Decision 2).
- [headwater's capture needs more than `headwater` on the tick's host: git, a sign-in] → The tick's `PATH` holds the system profile's programs, as a login's does. A run that cannot start or fails is millpond's `not_run` or its incomplete report, in millpond's status, and stops no tick (`A tick refused stops no other tick`).
- [Each headwater release moves the plugin's store path and the kind's hash] → millpond's configuration and Flume's source follow the store path at each switch. A kind whose content changed needs a new lock, which the repository's chore records again (Decision 5).
- [headwater's weir revision is not millpond's] → Each tool keeps its own hashes file, each held to its own `Cargo.lock`.
- [headwater's Rust and the set's `rust-overlay`] → Both pin `1.98.1`. Where a later headwater pins a newer Rust, the lock moves `rust-overlay` in the same change.

## Claims proposed

- `the-set-gives-headwaters-plugin-to-millpond-and-flume-and-locks-no-kind@51746c3ca1bb`, a decision binding boomdrive, proposed in entry 3518, its cause `headwaters-plugin-carries-the-whole-update-path-as-one-package@6690337226c3`: the set gives the plugin to millpond as an adapter's declaration and to Flume as the source `headwater`, beside the set's headwater, runs the tick with the system profile's programs on its `PATH`, and locks no kind (Decisions 3 to 6).
