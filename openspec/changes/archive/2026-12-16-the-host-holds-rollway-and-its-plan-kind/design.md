# Design

## Context

See proposal.md, Why. The set pins Rollway at `github:boomdrivedev/rollway/v0.2.2` and installs its one package, `rollway`, by `services.boomdrive.rollway.enable` in `nix/modules/apps.nix`, which starts no service and runs nothing at activation (`rollway-runs-on-hosts-and-in-the-cloud-and-never-in-ci`, `each-tool-of-the-set-has-a-switch-of-its-own`). Rollway's tree at that tag holds its Boomdrive plugin, `plugins/boomdrive`, whose kinds folder holds `plan@1/kind.toml` and its prompts. Its `src/lib.rs` says that Flume reads the folder by the source `rollway`. Rollway's flake at the tag gives `rollway` alone, and no package of the plugin.

A planning run is the kind `rollway/plan`, whose command stages run `rollway planning walk {{params}}` and `rollway planning propose {{params}}` in the place (`rollway-the-familys-planning-tool`, `a-planning-runs-code-writes-each-act-and-a-clash-reaches-the-larger-model`). Its brief comes with the launch, and the run reads Rollway's store and Boom on its host (`a-planning-launch-reads-the-drive-only-through-its-brief`). The broker offers each launch to every host of the drive. A host that cannot take it declines it, naming the first thing it lacks, a source or a lock among them (`a-launch-is-offered-only-to-hosts-that-can-take-it`). A kind from a host's source runs only where a lock records it at its hash, and the lock is the act of trust (`nothing-from-outside-runs-unlocked`, `a-hosts-sources-declare-where-its-packages-lie-and-holding-one-runs-nothing`).

headwater's plugin already reaches Flume this way: `nix/packages/headwater-plugin.nix` copies `plugins/boomdrive` of headwater's tree at its tag, and `nix/modules/headwater.nix` gives Flume the source `headwater`, locking no kind (`the-set-gives-headwaters-plugin-to-millpond-and-flume-and-locks-no-kind`). Rollway's plugin takes the same path, with the one difference that Rollway's binary names no version.

Flume's own modules give `flume host`'s service a `PATH` that holds the system profile, `/run/current-system/sw/bin`, on nix-darwin and on NixOS (`flume-hosts-service-path-ends-with-the-users-local-bin`). The set's `rollway` lies in the system profile.

## Goals / Non-Goals

**Goals:**

- Every host whose configuration takes the set's modules with Rollway on holds Rollway's plan kind where Flume resolves it, at the version of the Rollway it installs.
- A host takes the cloud's planning launch with one step of a person: the lock of the kind.
- The set adds no service, no activation step and no file of Rollway's.

**Non-Goals:**

- Rollway's kind itself. The stages of `rollway/plan` are Rollway's. The kind at `v0.2.2` is `plan@1`, which climbs the ladder of code, a small model and a larger model. A Rollway release whose kind plans new work in one reasoning session (`a-planning-run-plans-new-work-by-reasoning-and-changed-work-by-cheap-packets`) reaches hosts when the set's pin of Rollway moves to it (`the-flakes-set-is-each-tool-at-a-release-tag`). No file of this change names the kind's version.
- The cloud's planning launcher and its brief. They are the cloud's and Rollway's.
- `install.sh`. It adds packages to a Mac's profile and writes no tool's file (`a-tools-file-is-written-only-by-its-own-module-by-hand-or-by-a-local-layer`). A host that it sets up declares Flume's source `rollway` by hand, as it declares any source.
- The boot, `nix/boot.nix`. It runs no planning launch, and it answers each tool's version as it does.
- A drive variable of Rollway's for Flume's agents. The planning commands take their drive from the brief alone (`a-planning-run-takes-booms-part-of-its-brief-from-its-launch`).

## Decisions

### Decision 1: The set copies Rollway's plugin from Rollway's tree at the pinned tag

`rollway-boomdrive-plugin` is `nix/packages/rollway-plugin.nix`: `plugins/boomdrive` of `inputs.rollway`, Rollway's tree at the tag `flake.nix` pins, copied whole, nothing in it rewritten, as `headwater-plugin.nix` copies headwater's. Its version is the tag the set's lock pins Rollway at, without its `v`, read with `nix/pinned-tag.nix`, which is the version `lib.versions.<system>.rollway` gives (`plugins-come-from-the-tools-flake`, `a-boomdrive-plugin-is-one-flake-across-the-tools`). Rollway's package names its revision and no version (`rollway-is-released-as-millpond-is`), so the plugin takes no version from it.

- Not taken: Flume's source names `${inputs.rollway}/plugins/boomdrive/kinds` with no package. The cache then pushes nothing of it, and a host's own plugin has no package to replace it with.
- Not taken: the plugin's version from `rollway.version`. A tool's version is the tag of its pin, never what its package names (`the-set-gives-flume-its-versions-in-host-set`).
- Where a later tag of Rollway's flake gives a package of the plugin, the set takes that package, unchanged, in the change that moves the pin.

### Decision 2: Rollway gets a module of its own

`nix/modules/rollway.nix` holds Rollway's switch and package, moved unchanged from `apps.nix`, and its plugin and Flume's source. `darwin.nix` and `nixos.nix` import it beside `headwater.nix`. `apps.nix` installs the apps that give no other tool a setting. Rollway now gives Flume one, as headwater gives millpond and Flume theirs.

- Not taken: the plugin and the source in `apps.nix`. Its header and helpers are for packages alone.

### Decision 3: The plugin is the set's only beside the set's Rollway

`services.boomdrive.rollway.plugin`, `nullOr package`, is the set's `rollway-boomdrive-plugin` by default where `package` is the set's `rollway`, compared by `outPath`, and `null` where it is not. A host's own plugin replaces it, and `null` gives none. So the kind that Flume reads and the `rollway` that the kind's commands run are of one release (`plugins-come-from-the-tools-flake`).

### Decision 4: Flume's source `rollway` names the plugin's kinds folder

Where Rollway's switch is on and neither `package` nor `plugin` is `null`, the module sets `services.flume.sources.rollway.kinds_dir` to `"${plugin}/kinds"` by `lib.mkDefault`, and sets no `roles`. The kinds folder is named in one place of the module. The source's name is `rollway`, the name that Rollway's plugin names, so the kind's identity is `rollway/plan@<version>`, as Rollway's narrative and the cloud's launch name it. The module gives the source whether Flume's module is on or off, and Flume's module renders and links it only where it is on, as with headwater (`the-module-gives-each-tool-the-settings-the-set-knows`). This is the one setting of Rollway's that the modules give any tool.

### Decision 5: The set locks no kind of Rollway's

The modules write no lock and run no `flume kinds lock`. A person records the kind in the host's lock, `flume kinds lock --host rollway/plan@1` for the kind at `v0.2.2`, or a repository's lock records it. From then on the host takes the cloud's planning launch. Until then, Flume declines the offer and names the missing lock, by its own rule (`a-launch-is-offered-only-to-hosts-that-can-take-it`). The commit that gives the source carries the footer `Host-move: Run flume kinds lock --host rollway/plan@1 on each host that takes the cloud's planning launch.`, so the release's notes name the step (`an-update-lands-with-no-agent-only-where-no-release-asks-a-step-by-hand`).

- Not taken: the activation locks `rollway/plan`. A lock is the act of trust, since a kind's prompts drive agents with the host's accounts, and the set would make that act for every person on the host. The reason that decided headwater's case holds for Rollway's (`the-set-gives-headwaters-plugin-to-millpond-and-flume-and-locks-no-kind`).

This decision is proposed to Boom as `the-set-gives-rollways-plan-kind-to-flume-and-locks-no-kind`.

### Decision 6: The kind's commands find `rollway` on Flume's own PATH

The set adds no `PATH` of its own. Flume's module puts the system profile on `flume host`'s `PATH`, and the set's `rollway` lies there, so `rollway planning walk` and `rollway planning propose` run the set's Rollway. A case of the set holds both facts, so a change to Flume's module that drops the system profile fails the set's test.

- Not taken: the kind names `rollway` by its store path. The set rewrites nothing in a tool's plugin.

### Decision 7: The cases

`nix/tests/rollway.nix`, new, holds the plugin's cases, the module's cases of the plugin and the source, the lock's case and the `PATH`'s cases, each on nix-darwin and on NixOS. The plugin's version check is one function, run on the set's plugin and on two packages of no build, as headwater's is. The cases of Rollway's switch stay in `nix/tests/apps.nix`, unchanged, since the options keep their names and defaults. `outputs.nix`, `typecheck.nix` and `workflow.nix` name the plugin with the set's other packages.

## Risks / Trade-offs

- [A Rollway release changes `rollway/plan`'s content] → The host's lock no longer matches, and Flume declines the launch, naming the lock. The change that moves the pin carries a `Host-move:` footer that names the new lock.
- [The cloud launches a kind version that the pinned Rollway does not hold] → Flume declines the offer, naming the kind. The set's pin of Rollway moves to the release that holds it.
- [A host that `install.sh` set up holds no source `rollway`] → It declines every planning launch, naming the source. Its person declares the source by hand, or moves the host to the set's modules.
- [Flume's module changes `flume host`'s `PATH`] → The case of Decision 6 fails in `nix:test`.

## Migration Plan

A host takes the release by its usual switch. With Rollway on, its Flume reads the source `rollway` from the next activation on. A person who wants the host to take planning launches runs `flume kinds lock --host rollway/plan@1` once, as the release's notes say. A host that turns Rollway off, or sets `services.boomdrive.rollway.plugin = null`, loses the source at its next activation, and Flume declines planning launches. Its lock entry stays, and runs nothing without the source.
