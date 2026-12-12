# Design

## Context

See proposal.md, Why. Flume's module writes Flume's managed file, `~/.config/flume/config.toml`, from `services.flume.settings`. Its `host` is a table with some declared keys and any other key free-form, and each key the module does not declare passes to the file for Flume to judge. Flume `v0.51.4`, the set's, reads `[host]` key by key, `agents`, `multiplexer`, `view`, `terminal_app`, `pool`, `ends_expire` and its readers, and refuses no other key of it (`crates/flume/src/host/config.rs` at `v0.51.4`), so a `[host.set]` that it does not read yet is passed over.

The flake's `lib.versions.<system>` gives each tool's version in the set and its least version, for the ten tools that `nix/least-versions.nix` names, `version` being `null` where the set holds no package of that name for the system (the `family-packages` spec). The set's own version is the workspace version of `Cargo.toml`, which `set-version.sh` writes into each release commit and which `main` holds at `0.0.0`. The runner's package already reads it from there. A release's tag is `v` and that version.

boomdrive-design's ruling of 2026-12-11, answering this change's question, for this change and for Flume's change `flume-host-tells-the-cloud-its-sets-and-tools-versions-on-each-connection`:

> The set gives flume host its versions through flume's own managed configuration, as it gives the clone root, never a file of its own that flume reads. The shape: flume's configuration holds [host.set] with version, the set's release tag such as "v0.55.9", and [host.set.tools], one key per tool the set carries, each that tool's version string, such as boom = "0.39.0". flume's change: its module takes these as options and writes them into the managed layer; flume host reads them at each connection and sends them by the new socket version. Where the configuration holds no [host.set], flume host sends flume's own version alone (outcome 4). This change: the set's module fills those options from the set's own release version and the version of each tool package it carries, computed at build, not typed by hand. Each change tests its own side against this shape.

The claims this design rests on:

- `each-machine-tells-the-cloud-its-sets-version-and-each-tools@66347c153638`: each machine tells the cloud the set's version and each tool's version, read with no network (outcome 1), and a machine with no set tells flume's version alone (outcome 4).
- `the-module-gives-each-tool-the-settings-the-set-knows`: the set knows its own version and its tools', so it gives them through Flume's module option, and a host writes them nowhere.
- `each-tools-module-writes-its-own-file-from-one-option-per-key` and `a-tools-file-is-written-only-by-its-own-module-by-hand-or-by-a-local-layer`: Flume's module writes `[host.set]` into Flume's file; the set writes no file of Flume's.
- `a-build-takes-its-version-from-its-tree`, `a-release-tags-a-release-commit-off-main` and `main-names-version-0-0-0`: the set's version comes from the tree alone, the release commit writes it, and `main` names `0.0.0`.
- `each-release-names-each-tools-least-version`: a tool's version is the version that the set's package of the tool reports, as `lib.versions` gives it.
- `the-flakes-set-is-each-tool-at-a-release-tag`: each package reports its tag's version, so the version the set gives is the one the tool reports.

## Goals / Non-Goals

**Goals:**

- On each host whose modules install Flume, Flume's managed file holds the set's version and each tool's version, so flume host reads them with no network.
- The versions are the tree's and the set's packages', with no second list to keep.

**Non-Goals:**

- Flume reading `[host.set]` and sending it to the cloud. That is Flume's change, under the same ruling.
- Moving the set's Flume. The set keeps `v0.51.4`, which passes over `[host.set]`; a later change of the set takes the Flume release that reads it, as its own tag move.
- A Mac that `install.sh` set up with no module. It has no managed layer of Flume's, so it holds no `[host.set]`, and its flume host tells flume's version alone, as outcome 4 of the decision says.
- A host's own package in place of a tool's. `[host.set.tools]` names the versions of the set's packages, which the set carries, as the ruling says.

## Decisions

### 1. The modules set `services.flume.settings.host.set` wherever Flume is on

`nix/modules/host-set.nix` sets `services.flume.settings.host.set = { version = …; tools = …; }` where `config.services.flume.enable` is on, and nothing else. Flume's module renders it into `[host.set]` and `[host.set.tools]` of its file.

Not taken:

- The set's switch. A host that turns Flume on without the set's switch still runs the set's Flume and the set's tools, so its machine runs a set, and the cloud should see which.
- Every system, Flume on or off. Where Flume is off, Flume's module writes no file, and a `host` table given there would show a setting that reaches nothing; the case *No set's versions without Flume* holds that the modules give none.

### 2. The set's version is `v` and the tree's workspace version

`version` is `"v" + (builtins.fromTOML (builtins.readFile ../../Cargo.toml)).workspace.package.version`, as `nix/packages/boomdrive.nix` reads the runner's version. On a release's tag this is that tag, since the release commit's `set-version.sh` writes the release's version there. On `main` it is `v0.0.0`. No new file carries Boomdrive's version, so `set-version.sh`, `check-versions.sh` and `root:versions` do not change.

Not taken:

- The version without its `v`. The ruling names the release tag, such as `v0.55.9`, which Machines shows as it is.
- A version written into a new file by `set-version.sh`. The tree already carries it in `Cargo.toml`, and one more file is one more place for the release commit to write.

### 3. Each tool's version comes from the expression `lib.versions` uses

A new `nix/versions.nix` holds the one expression: given the flake's packages and a system, each tool that `nix/least-versions.nix` names, with `version`, the set's package's version or `null`, and `least`. `flake.nix`'s `lib.versions` calls it for each system, as it computes it now. `host-set.nix` calls it for the host's system and keeps each tool whose `version` is not `null`, mapped to that version. The two cannot differ, and a tool that joins the set joins `[host.set.tools]` in the same change that joins it to `lib.versions` and its least versions.

Not taken:

- The module reading `lib.versions` from the flake's outputs. The modules take only `packages` from `flake.nix`, and passing a second value through `modulesOf`, `darwin.nix` and `nixos.nix` changes three signatures for what one shared file gives.
- Each tool's configured package, such as `services.flume.package`. Not every tool has such an option, a host may install only some tools, and the ruling names the version of each tool package the set carries.
- The runner among the tools. The set runs no runner (`a-host-has-no-runner`), and a release's version is the runner's own.

### 4. The versions are given at the normal priority

`set` is given at the modules' normal priority. A host's other keys of `[host]` merge beside it, as each key of a TOML table does. A host's own `set.version` or tool's version that differs fails evaluation with Nix's own conflict, naming both definitions, and a host's `lib.mkForce` wins (`the-module-gives-each-tool-the-settings-the-set-knows`: a host writes such a value nowhere, and its `lib.mkForce` overrides the set on purpose). Read at evaluation against Flume's free-form type: a second definition that differs fails, `lib.mkForce` wins, and `host.agents` stays beside `set`.

Not taken: `lib.mkDefault`, as `drive_variables` has. A host's list of drive variables is its own choice; a host's set version is a misstatement of what the machine runs, which should fail rather than win.

### 5. One module file and one test file

`nix/modules/host-set.nix` takes `{ packages }`, as `tools.nix` does, reads the host's system's packages through `set.nix`, and has a header that cites `each-machine-tells-the-cloud-its-sets-version-and-each-tools`, `the-module-gives-each-tool-the-settings-the-set-knows` and `the-set-gives-flume-its-versions-in-host-set`. `nix/modules/darwin.nix` and `nix/modules/nixos.nix` import it beside `./drive-variables.nix`, and their headers name it.

The cases are in a new `nix/tests/host-set.nix`, listed in `nix/tests/default.nix`, each named as its scenario in the delta and run on nix-darwin and on NixOS, reading Flume's `settings.host` with its `null` keys dropped, as `nix/tests/drive-variables.nix` reads `settings.agents`. The expected version reads the tree's `Cargo.toml`, and the expected tools read `outputs.lib.versions.<system>`, each system's own for each platform's system.

### 6. The decision is proposed to Boom

The ruling is proposed to Boom as the decision `the-set-gives-flume-its-versions-in-host-set`, binding boomdrive and flume: wherever the set installs Flume, its modules give Flume's configuration `[host.set]`, the set's release tag and each tool's version it carries, computed from the tree, and flume host reads it, telling flume's version alone where the configuration holds none. Its source is `each-machine-tells-the-cloud-its-sets-version-and-each-tools@66347c153638`, and its provenance is boomdrive-design's ruling quoted above.

## Risks / Trade-offs

- [Flume's change names the keys otherwise] → both changes build to the ruling's shape, `[host.set]` with `version` and `[host.set.tools]`, each tests its own side against it, and the decision in Boom names the shape for both repositories.
- [A Flume release refuses an unknown key of `[host]`] → Flume `v0.51.4` does not, and Flume's change makes `set` a key it reads. The set moves Flume only in a change that the gate passes.
- [Machines shows `v0.0.0` for a host on `main`] → it is the version that `main` names (`main-names-version-0-0-0`), and a host takes the set at a release's tag.
- [A Mac set up by `install.sh` alone shows flume's version, not the set's] → outcome 4 of the decision, as the ruling keeps it. The README says so.

## Migration Plan

A host takes the release that holds this change by its usual switch. Flume's managed file then holds `[host.set]`, which the set's Flume `v0.51.4` passes over. Once the set takes Flume's release that reads it, flume host tells the cloud the versions at each connection. Rollback is the earlier release, whose file holds no `[host.set]`.
