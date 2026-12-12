# Design

## Context

See proposal.md, Why. Flume's module writes Flume's managed file, `~/.config/flume/config.toml`, from `services.flume.settings`. `settings` is a table with some declared keys and any other key free-form, and each key the module does not declare passes to the file for Flume to judge. Flume `v0.51.4`, the set's, reads each top-level table of its file that it knows, refuses `[roles]`, and passes over any other (`crates/flume/src/host/config.rs` at `v0.51.4`), so a `[set]` that it does not read yet is passed over.

Flume's change `flume-host-tells-the-cloud-its-sets-and-tools-versions-on-each-connection` (Flume's commit `749f379d5`) reads the managed layer's `[set]`: `version`, the set's version, and `[set.tools]`, each tool by its name with its version, which the set writes through `services.flume.settings.set` (its design decision 3). A version is 1 to 64 characters, a digit first, then letters, digits, `.`, `+`, `_` and `-`, so `v0.55.4` is refused, and the cloud shows the set as `v0.55.4` from `0.55.4` (its decision 1). A tool's name is 1 to 64 lowercase letters, digits and `-`, a letter or a digit first, `[set.tools]` names at most 63 tools other than `flume`, and Flume passes over its own entry there, telling its build's version. A `[set]` that breaks a form is refused naming its key, which stops each reading of the configuration (its decision 5).

The flake's `lib.versions.<system>` gives each tool's version in the set and its least version, for the ten tools that `nix/least-versions.nix` names, `version` being `null` where the set holds no package of that name for the system (the `family-packages` spec). The set's own version is the workspace version of `Cargo.toml`, which `set-version.sh` writes into each release commit and which `main` holds at `0.0.0`. The runner's package already reads it from there. A release's tag is `v` and that version.

boomdrive-design's ruling of 2026-12-11, for this change and for Flume's change: the set gives flume host its versions through Flume's own managed configuration, never a file of its own that Flume reads; the set's module fills them from the set's own release version and the version of each tool package it carries, computed at build, not typed by hand; where the configuration holds none, flume host sends Flume's own version alone (outcome 4); each change tests its own side. On the shape: "flume owns its configuration's form, so build to that: this change sets services.flume.settings.set.version and services.flume.settings.set.tools from the set's own release and each tool package it carries."

The claims this design rests on:

- `each-machine-tells-the-cloud-its-sets-version-and-each-tools@66347c153638`: each machine tells the cloud the set's version and each tool's version, read with no network (outcome 1), and a machine with no set tells Flume's version alone (outcome 4).
- `flume-reads-the-sets-versions-from-its-managed-layers-set-table`: Flume reads the set's version and each tool's from its managed layer's `[set]`, which the set writes through Flume's own settings.
- `the-module-gives-each-tool-the-settings-the-set-knows`: the set knows its own version and its tools', so it gives them through Flume's module option, and a host writes them nowhere.
- `each-tools-module-writes-its-own-file-from-one-option-per-key` and `a-tools-file-is-written-only-by-its-own-module-by-hand-or-by-a-local-layer`: Flume's module writes `[set]` into Flume's file; the set writes no file of Flume's.
- `a-build-takes-its-version-from-its-tree`, `a-release-tags-a-release-commit-off-main` and `main-names-version-0-0-0`: the set's version comes from the tree alone, the release commit writes it, and `main` names `0.0.0`.
- `each-release-names-each-tools-least-version`: a tool's version is the version that the set's package of the tool reports, as `lib.versions` gives it.
- `the-flakes-set-is-each-tool-at-a-release-tag`: each package reports its tag's version, so the version the set gives is the one the tool reports.

## Goals / Non-Goals

**Goals:**

- On each host whose modules install Flume, Flume's managed file holds the set's version and each tool's version, so flume host reads them with no network.
- The versions are the tree's and the set's packages', with no second list to keep, in the forms that Flume's `[set]` takes.

**Non-Goals:**

- Flume reading `[set]` and sending it to the cloud. That is Flume's change.
- Moving the set's Flume. The set keeps `v0.51.4`, which passes over `[set]`; a later change of the set takes the Flume release that reads it, as its own tag move.
- A Mac that `install.sh` set up with no module. It has no managed layer of Flume's, so it holds no `[set]`, and its flume host tells Flume's version alone, as outcome 4 of the decision says.
- A host's own package in place of a tool's. `[set.tools]` names the versions of the set's packages, which the set carries, as the ruling says.

## Decisions

### 1. The modules set `services.flume.settings.set` wherever Flume is on

`nix/modules/set-versions.nix` sets `services.flume.settings.set = { version = …; tools = …; }` where `config.services.flume.enable` is on, and nothing else. Flume's module renders it into `[set]` and `[set.tools]` of its file.

Not taken:

- The set's switch. A host that turns Flume on without the set's switch still runs the set's Flume and the set's tools, so its machine runs a set, and the cloud should see which.
- Every system, Flume on or off. Where Flume is off, Flume's module writes no file, and a `set` given there would show a setting that reaches nothing; the case *No set's versions without Flume* holds that the modules give none.

### 2. The set's version is the tree's workspace version, in Flume's form

`version` is `(builtins.fromTOML (builtins.readFile ../../Cargo.toml)).workspace.package.version`, as `nix/packages/boomdrive.nix` reads the runner's version. On a release's tag this is that release's version, whose tag is `v` and it, since the release commit's `set-version.sh` writes the release's version there. On `main` it is `0.0.0`. No new file carries Boomdrive's version, so `set-version.sh`, `check-versions.sh` and `root:versions` do not change.

Not taken:

- The release tag with its `v`, such as `v0.55.9`. Flume's `[set]` refuses a version that does not start with a digit, naming `set.version`, and a refused key stops each reading of Flume's configuration; the cloud shows the set's version with its `v` (Flume's design decision 1).
- A version written into a new file by `set-version.sh`. The tree already carries it in `Cargo.toml`, and one more file is one more place for the release commit to write.

### 3. Each tool's version comes from the expression `lib.versions` uses

A new `nix/versions.nix` holds the one expression: given the flake's packages and a system, each tool that `nix/least-versions.nix` names, with `version`, the set's package's version or `null`, and `least`. `flake.nix`'s `lib.versions` calls it for each system, as it computes it now. `set-versions.nix` calls it for the host's system and keeps each tool whose `version` is not `null`, mapped to that version. The two cannot differ, and a tool that joins the set joins `[set.tools]` in the same change that joins it to `lib.versions` and its least versions. `flume` is among the tools: the set lists each of its tools alike, and Flume passes its own entry over.

Not taken:

- The module reading `lib.versions` from the flake's outputs. The modules take only `packages` from `flake.nix`, and passing a second value through `modulesOf`, `darwin.nix` and `nixos.nix` changes three signatures for what one shared file gives.
- Each tool's configured package, such as `services.flume.package`. Not every tool has such an option, a host may install only some tools, and the ruling names the version of each tool package the set carries.
- The runner among the tools. The set runs no runner (`a-host-has-no-runner`), and a release's version is the runner's own.

### 4. The versions are given at the normal priority

`set` is given at the modules' normal priority. A host's own `set.version` or tool's version that differs fails evaluation with Nix's own conflict, naming both definitions, and a host's `lib.mkForce` wins (`the-module-gives-each-tool-the-settings-the-set-knows`: a host writes such a value nowhere, and its `lib.mkForce` overrides the set on purpose). Read at evaluation against Flume's free-form settings: a second definition that differs fails, and `lib.mkForce` wins.

Not taken: `lib.mkDefault`, as `drive_variables` has. A host's list of drive variables is its own choice; a host's set version is a misstatement of what the machine runs, which should fail rather than win.

### 5. The test holds the versions to Flume's forms

A case holds each version the set gives to Flume's form of a version, each tool's name to Flume's form of a name, and the tools to at most 63 other than `flume`. Each tool's name is a key of `nix/least-versions.nix` and each version its package's, so the set's ten tools take the forms today; a tool that joins the set with a version Flume would refuse fails the test before the set gives it.

Not taken: Flume's module typing each version at evaluation alone. The set's Flume, `v0.51.4`, declares no `set`, and the module of Flume's change leaves each tool's name untyped.

### 6. One module file and one test file

`nix/modules/set-versions.nix` takes `{ packages }`, as `tools.nix` does, reads the host's system's packages through `../versions.nix`, which reads them through `set.nix`, and has a header that cites `each-machine-tells-the-cloud-its-sets-version-and-each-tools`, `the-module-gives-each-tool-the-settings-the-set-knows` and `flume-reads-the-sets-versions-from-its-managed-layers-set-table`. `nix/modules/darwin.nix` and `nix/modules/nixos.nix` import it beside `./drive-variables.nix`, and their headers name it.

The cases are in a new `nix/tests/set-versions.nix`, listed in `nix/tests/default.nix`, each named as its scenario in the delta and run on nix-darwin and on NixOS, reading Flume's `settings.set`. The expected version reads the tree's `Cargo.toml`, and the expected tools read `outputs.lib.versions.<system>`, each system's own for each platform's system. `nix/tests/lib.nix`'s systems of the tools' own modules give Flume the same `set`, as they give it the terminal and window of `apps.nix`, so the cases that hold the set's activation to the tools' own read one Flume file.

### 7. The set's side is Flume's decision

`flume-reads-the-sets-versions-from-its-managed-layers-set-table`, proposed with Flume's change, binds boomdrive and Flume, and says that the set writes `[set]` through `services.flume.settings.set`. Flume owns its configuration's form, so the one claim covers both sides, and this change proposes no claim of its own; its code and its words cite that claim.

### 8. A run asked for still runs when the crew is dropped

A partition's thread of crew's command (`the-crew-control-plane-runs-crews-command-after-a-report`) ends at the crew's drop only once no run is asked for, or once the runner's halt is set. `boomdrive run --once` reports and drops its parts with no halt, and its drop could set the crew's end before the thread woke to the run that the report asked for, so the run was lost on a loaded host, and `boomdrive:test`'s `one_control_pass` failed this change's whole checks. The drop already waits for the run in hand, so it now waits for the asked run too, which is bounded as each run is. A real stop sets the halt before it drops the parts, so it begins no run, as before.

Not taken:

- A wait for the runs at the end of `--once`, through a new call on the control plane's interface. It holds `--once` alone, adds a call that each implementation must give, and leaves a report's run lost wherever else a crew is dropped.
- A test that waits or retries. The run is lost in the runner, not in the test, so the test would hide it.

## Risks / Trade-offs

- [Flume's change names the keys or forms otherwise] → both changes build to Flume's shape, `[set]` with `version` and `[set.tools]`, and the forms of its design decisions 1 and 5; each tests its own side against them, and the decision in Boom names the shape for both repositories.
- [A Flume release refuses an unknown top-level table] → Flume `v0.51.4` refuses only `[roles]`, and Flume's change makes `set` a table it reads. The set moves Flume only in a change that the gate passes.
- [Machines shows `v0.0.0` for a host on `main`] → it is the version that `main` names (`main-names-version-0-0-0`), and a host takes the set at a release's tag.
- [A Mac set up by `install.sh` alone shows Flume's version, not the set's] → outcome 4 of the decision, as the ruling keeps it. The README says so.

## Migration Plan

A host takes the release that holds this change by its usual switch. Flume's managed file then holds `[set]`, which the set's Flume `v0.51.4` passes over. Once the set takes Flume's release that reads it, flume host tells the cloud the versions at each connection. Rollback is the earlier release, whose file holds no `[set]`.
