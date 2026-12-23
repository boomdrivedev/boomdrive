# Design

## Context

See `proposal.md` for why. The set today holds no Rollway: no input, package, switch, test or line of `install.sh` names it.

Rollway's tree, at its newest release `v0.2.2`, the release GitHub marks latest:

- **Its flake** has the inputs `nixpkgs` and `rust-overlay`, and gives `rollway`, also `default`, for `aarch64-darwin`, `aarch64-linux` and `x86_64-linux`, the three systems of the set. Its `meta.mainProgram` is `rollway`, and its version is `0.2.2`, read from the tag's `Cargo.toml`. It gives no module and no plugin package.
- **Its git crates** are 18 packages of its `Cargo.lock`, LiveStore's 7 and weir's 11. Its flake fetches each one by the hash that its own `nix/packages/git-crates.nix` holds, through `cargoLock.outputHashes`, and fetches nothing while Nix evaluates (`a-tools-flake-takes-each-git-dependency-from-its-lock`). boom's flake does the same, and the set takes boom's package unchanged.
- **Its `--version`** prints `rollway revision <commit>, built by <rustc> for <target>`: the revision that it was built from, and no release (`rollway-is-released-as-millpond-is`), as millpond's and timber's do.
- **It starts no service.** It reads its drive from `--drive`, else `ROLLWAY_DRIVE`, else `local`, and keeps each drive's store under the person's home.

The set's modules install a command line that gives no module of its own, as Rex and worktrunk are installed, in `nix/modules/apps.nix`: a switch made by its `switch`, a package option made by its `installed`, and the install made by its `installing`. headwater has a file of its own, `nix/modules/headwater.nix`, because its switch also gives its plugin to millpond and to Flume.

This design relies on these claims:

- `rollway-runs-on-hosts-and-in-the-cloud-and-never-in-ci`: Rollway runs on each host as a command line, so every host that the set configures takes it.
- `rollway-is-released-as-millpond-is`: Rollway's flake gives `rollway` at each release tag, and its binary names its revision and never its version.
- `boomdrive-is-the-familys-distribution`, `the-flakes-set-is-each-tool-at-a-release-tag` and `the-gate-proves-the-flakes-set-with-its-own-binaries`: Rollway comes through its own flake at a release tag, and its tag moves only with the lock.
- `a-tools-flake-takes-each-git-dependency-from-its-lock`: Rollway's flake holds each git crate's hash, so the set evaluates it against no store as it stands.
- `each-tool-of-the-set-has-a-switch-of-its-own`: Rollway has its own switch.
- `the-set-reaches-a-host-from-the-familys-cache`: the cache builds and pushes every package of the flake.
- `the-set-gives-flume-its-versions-in-host-set` and the proposed `each-release-names-each-tools-version-range@d6e9b494e965`, which `nix/tool-requirements.nix` follows: Rollway's version and range reach Flume's `[set]` and each release's `versions.json`.
- `no-file-of-a-tree-carries-a-version`: Rollway's version is the tag that the lock pins, never what its package names.
- `the-one-install-is-a-script-that-adds-the-set-from-the-flake@dcf1dc4b6cf6`, which Decision 4 departs from, and its proposed version `@cc8069611425` (**Claims proposed**).
- `the-boot-starts-a-place-before-a-set-reaches-a-box`: the booted box takes Rollway with the set's switch, and answers for it.
- `plugins-come-from-the-tools-flake` and `a-change-to-what-the-site-shows-is-content-work`: the non-goals below.

## Goals / Non-Goals

**Goals:**

- Every host that the set configures has `rollway` on its `PATH`: a nix-darwin or NixOS host with the set's switch, a host without it that turns Rollway's switch on, and a Mac that the one install sets up.
- Rollway's version and range are in `lib.versions`, Flume's `[set]` and each release's `versions.json`.
- The set still evaluates against no store, and the cache holds Rollway's paths.

**Non-Goals:**

- **Rollway's plugins.** Rollway's flake at `v0.2.2` gives no package of its Claude Code plugin or of its Boomdrive plugin, which holds the kind `rollway/plan`. A tool's plugins come from its own flake (`plugins-come-from-the-tools-flake`), so each one joins the set by a change of its own, from a release of Rollway's flake that gives it.
- **`ROLLWAY_DRIVE` for Flume's agents.** The set names `BOOM_DRIVE` in Flume's `drive_variables` by the claim `flumes-agents-take-booms-drive-variable-where-boom-is-on`, which names boom alone. Rollway's drive variable for Flume's agents is a decision of its own, with its claim, as boom's was a change after boom joined the set. Without it, an agent's `rollway` reads the drive that `--drive` or the agent's own environment names, else `local`.
- **A service of Rollway's.** Rollway's store syncs as each tool's store does. The set starts no process of Rollway's and writes no file of its settings.
- **Rollway in the shell.** `devShells.<system>.default` holds the tools a person runs in a checkout, and millpond and headwater are not in it either.
- **The site.** A change to the tools that the site shows is content work (`a-change-to-what-the-site-shows-is-content-work`).

## Decisions

### Decision 1: Rollway through its own flake at its release tag, its package unchanged

`flake.nix` gains the input `rollway`, `github:boomdrivedev/rollway/<tag>`, its `nixpkgs` and `rust-overlay` following the set's. `<tag>` is the release that GitHub marks latest, `v0.2.2` at this design. The lock locks it, and `nix/tests/tags.nix` holds Rollway to a release tag beside the other tools.

The set's `rollway` is `inputs.rollway.packages.${system}.rollway`, unchanged, as the set's `boom` is boom's. The flake fetches each of Rollway's git crates by the hash that Rollway's tree holds, so the set's evaluation against no store computes every path and fetches nothing. A case holds the set's `rollway` to Rollway's flake's own package by its `drvPath`, and its program to `rollway`.

Not taken:

- **`nix/packages/with-git-crates.nix` with a hashes file of the set's own,** as millpond and headwater are made. That recipe exists for a flake that fetches its git crates while Nix evaluates. Rollway's does not, and a second copy of its hashes would only drift from Rollway's own.
- **Rollway's release binaries.** A package of the set is a derivation of the source that the lock names (`the-flakes-set-is-each-tool-at-a-release-tag`).
- **The oldest release.** The set takes the newest release, which is what a host runs.

### Decision 2: Rollway's switch is in apps.nix, beside Rex's and worktrunk's

`nix/modules/apps.nix` gives `services.boomdrive.rollway.enable`, by its `switch`, on by default where `services.boomdrive.enable` is, a host's own value winning; and `services.boomdrive.rollway.package`, by its `installed`, the set's `rollway` by default, `nullOr package`. Its `installing "rollway"` puts the package in the system profile wherever the switch is on and the package is not `null`, with the set's switch or without. The header of `apps.nix` names Rollway with the tools it installs.

Rollway's switch is on with the set's switch by default, because Rollway runs on each host (`rollway-runs-on-hosts-and-in-the-cloud-and-never-in-ci`). It is not left to the host alone, as boom's switch is.

Not taken:

- **A module file of Rollway's own,** as `headwater.nix` is. That file exists because headwater's switch gives its plugin to millpond and Flume. Rollway's switch gives no other tool anything, and `apps.nix` already holds the three helpers it needs.
- **`nix/modules/tools.nix`.** It sets the options of the tools whose own flakes give a module. Rollway's gives none.

### Decision 3: Rollway's version and range join the one list

`nix/tool-requirements.nix` names `rollway = ">=<version>, <0.<minor + 1>.0"`, from the version that Decision 1 pins up to below the next breaking release, as Cargo counts it while the major is 0: `">=0.2.2, <0.3.0"` for `v0.2.2`. `nix/versions.nix` reads that file, so `lib.versions` gives Rollway the version of the tag that the lock pins, `lib.versionsJson` names it, and the modules' `set-versions.nix` gives it to Flume's `[set]` with no change of theirs.

`nix/tests/versions.nix` names Rollway among its `tools` and its `tagged`, and `nix/tests/typecheck.nix`'s `set` and `nix/tests/outputs.nix`'s packages gain `rollway`, as that file's header asks of a tool that joins the set.

Not taken: an older lower bound. No release of Rollway before the pinned one has run with the set.

### Decision 4: The one install adds Rollway with the set

`install.sh` adds `$flake#rollway` to its one `nix profile add`, after `$flake#herdr-plugins`, and what it says it adds names Rollway: "flume, sluice, herdr with its plugins, Rollway, and git". `of_the_set` takes `packages.aarch64-darwin.rollway`, so the install finds Rollway as one of the set's elements, and the uninstall takes it out with the set's other elements. The header of `install.sh` names Rollway in the set that it adds.

`check-install.sh`'s `add` line and the uninstall's names gain `rollway`, and `install-cases/profiles/release.json`, the elements that this release's install adds, gains a `rollway` element of the same flake.

This departs from item 3 of the accepted `the-one-install-is-a-script-that-adds-the-set-from-the-flake@dcf1dc4b6cf6`, which names flume, sluice, herdr with its plugins, and git as what the script adds. The claim's statement, that the script adds the set, holds: Rollway is of the set now, and it runs on each host (`rollway-runs-on-hosts-and-in-the-cloud-and-never-in-ci`). The proposed version `@cc8069611425` names Rollway in item 3, and changes nothing else of what the script does.

A Mac that an earlier release's install set up holds another release's elements, so the new install stops and names `install.sh --uninstall`, as it does for every move between releases. Rollway adds no step to that move.

### Decision 5: The cache and the boot take Rollway as they take each tool

The cache's workflow lists each system's packages by `nix eval .#packages.$SYSTEM --apply builtins.attrNames`, so it builds and pushes `rollway` with no change to `.github/workflows/cache.yml`. `nix/tests/workflow.nix`'s `pushed` gains `rollway`.

`nix/boot.nix`'s `tools` gains `rollway`, after `headwater`. Its answer is `rollway --version`, by its `meta.mainProgram`, and holds `package.src.rev`, the revision of Rollway's tag, beside millpond's and timber's. `nix/tests/boot.nix`'s answers gain it. The boot's box turns on the set's switch, so it installs Rollway by Decision 2.

### Decision 6: The words

The README's **Installing with nix** names Rollway in the set, `github:boomdrivedev/boomdrive#rollway`, and its switch, `services.boomdrive.rollway.enable` and `.package`, where it names Rex's and worktrunk's. Its install section names Rollway among what `install.sh` adds. `CLAUDE.md`'s description of the flake and of the install names Rollway, and `flake.nix`'s `description` and header comment name Rollway with the tools at a release tag.

## Claims proposed

- `the-one-install-is-a-script-that-adds-the-set-from-the-flake@cc8069611425`, amending `@dcf1dc4b6cf6`, caused by `rollway-runs-on-hosts-and-in-the-cloud-and-never-in-ci@7616574a9089`: item 3 names Rollway's command line among what the script adds, the context names Rollway on each host, and its Before and now says what this version changes. No task changes it, and a comment that relies on Decision 4 cites the claim by name.

## Risks / Trade-offs

- [The release that GitHub marks latest is newer than `v0.2.2` when the change is built, and its flake fetches a git crate while Nix evaluates] → The type check's *Every system's packages* fails against no store. Task 1.1 reads the tag's `nix/packages/git-crates.nix` against its `Cargo.lock` before it pins the tag, and stops short where a git package has no hash.
- [A newer tag's package names no version, as Rollway's main does] → `lib.versions` takes the tag that the lock pins, never the package's version, and *A package that names no version* passes. The boot reads the revision, not a version.
- [Rollway's build needs libclang on Linux, for SQLite's bindings] → Rollway's own package gives it by `bindgenHook`. The gate builds nothing; the cache's job for each Linux system builds it, and a failed build pushes nothing for that system.
- [The range's lower bound is the pinned version] → A host runs that release or a later one before the next breaking one. A change that moves Rollway's tag sets the range in the same change, as the file's header says.
- [Every host with the set's switch takes a new program on its `PATH`] → `rollway` starts nothing and writes nothing until a person or an agent runs it. A host turns it off with `services.boomdrive.rollway.enable = false`.

## Migration Plan

A nix-darwin or NixOS host takes Rollway at its next switch onto a set that holds it, and a host that turns it off keeps none. A Mac that the one install set up moves to the release by `install.sh --uninstall` and the install again, as it moves to every release. No host takes a step by hand that this change adds, so no commit carries a `Host-move:` footer. Rolling back is a switch onto the release before.
