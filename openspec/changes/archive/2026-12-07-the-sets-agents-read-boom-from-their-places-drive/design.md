# Design

## Context

See proposal.md, Why. Flume resolves an agent's settings at its start from eight layers, the host's among them, and takes `drive_variables`, a list of the names of variables, whole from the first of the host's layers that gives it, none by default. At the start it sets each name in the agent's environment to the id of the place's drive. A repository's settings, a kind's declaration and a launch that give `drive_variables` are refused, and so is a stage whose account's `env` gives one of the names. Flume's module writes its file from `services.flume.settings`, whose `agents` is the host's table for every agent on the host, `[agents]`, free-form TOML that Flume judges at each start. Flume's main carries `drive_variables`, and no Flume release did when this change was written. The set holds Flume `v0.46.0`.

boom reads `BOOM_DRIVE` from release `0.31.0`. The set holds a newer boom, and `nix/least-versions.nix` names `0.30.0` as boom's least version. boom's switch, `services.boom.enable`, is the host's alone, with the set's switch or without.

The claims this design rests on:

- `boom-takes-its-drive-from-drive-boom-drive-or-local`: boom takes its drive from `--drive`, else `BOOM_DRIVE`, else `local`.
- `a-places-drive-is-the-one-its-launch-names`: a place's drive is the one its launch names, `local` where it names none of `host.toml`.
- `an-agents-settings-give-it-its-places-drive`: a host's agent settings name `drive_variables`, which Flume sets to the place's drive; Flume names no tool. This claim is proposed and not yet accepted. Flume's main carries it, and this design relies on it as Flume's main and its release give it.
- `the-module-gives-each-tool-the-settings-the-set-knows`: the set knows that boom reads `BOOM_DRIVE`, so the set gives it through Flume's module option, and a host writes it nowhere.
- `each-tools-module-writes-its-own-file-from-one-option-per-key` and `a-tools-file-is-written-only-by-its-own-module-by-hand-or-by-a-local-layer`: Flume's module writes `[agents]` of Flume's file; the set writes no file of Flume's.
- `each-tool-of-the-set-has-a-switch-of-its-own`: boom joins by its own switch, so its drive variable follows that switch.
- `the-flakes-set-is-each-tool-at-a-release-tag` and `each-release-names-each-tools-least-version`: Flume moves to a release tag, and the least versions move with what the set relies on.
- `an-upgrade-of-flume-or-sluice-starts-with-no-state` and `a-release-that-changes-a-kept-field-names-the-hosts-move-in-its-notes`: a host's move by hand is named in a `Host-move` footer.

## Goals / Non-Goals

**Goals:**

- On a host with boom on, each agent that Flume starts runs boom, and boom's plugin's hooks, against the store of its place's drive.
- A host keeps the last word on the list, whole.

**Non-Goals:**

- Other tools' drive variables. A tool of the set that reads its drive from a variable joins the list in a change of its own, once its release reads it.
- Checking the names, or an account's `env`, at evaluation. Flume owns that judgment and refuses at the start, naming the variable, the account and the layer.
- Flume's own module and Flume's file. This change asks nothing new of Flume's module.

## Decisions

### 1. The set names `BOOM_DRIVE` in Flume's `[agents]` table

The modules set `services.flume.settings.agents.drive_variables = lib.mkDefault [ "BOOM_DRIVE" ]`. `[agents]` is the host's layer for every agent on the host, so every agent Flume starts, in every stream, kind and repository, takes it, unless a more specific host layer gives its own list.

Not taken:

- A kind's or a stream's table. The drive is a fact of every place, so the table for every agent is the one that holds it.
- An account's `env`. One account serves the places of several drives, and Flume refuses a stage whose account gives a drive variable.
- boom's own module setting Flume's option. boom's module would name Flume, and the set is where the tools' settings meet.

### 2. It follows boom's switch, with the set's switch or without

The setting is given wherever `services.boom.enable` is on. Where boom is off, the modules give no key of Flume's `agents`, so a host with no boom has no variable for a tool it does not run, and its account's `env` is never refused for a name the set chose.

Not taken:

- The set's switch. A host turns boom on with the set's switch or without, and the set's switch alone installs no boom.
- Wherever Flume is installed. The set would name a variable of a tool the host did not turn on.

### 3. The set's list is a default, and a host's list replaces it whole

The list is given at the modules' default priority, `lib.mkDefault`, so any list a host gives, `[ ]` among them, replaces it whole, as Flume takes `drive_variables` whole from the first layer that gives it. Every other key of the host's `agents` table merges beside it, as each key of a TOML table does.

Not taken: the set's list at the normal priority, which Nix concatenates with a host's. A host that names `BOOM_DRIVE` too would list it twice, which Flume refuses, and a host could drop it only by `lib.mkForce`.

### 4. One module file gives it, `nix/modules/drive-variables.nix`

The new file holds the one setting and a header that cites `the-module-gives-each-tool-the-settings-the-set-knows`, `boom-takes-its-drive-from-drive-boom-drive-or-local`, `an-agents-settings-give-it-its-places-drive` and this design's decision. `nix/modules/darwin.nix` and `nix/modules/nixos.nix` import it beside `./collector.nix`. `nix/modules/tools.nix` gives no key of a tool's `settings`, and `nix/modules/apps.nix` gives Flume what herdr and Ghostty need, so neither holds it.

The cases are in a new `nix/tests/drive-variables.nix`, listed in `nix/tests/default.nix`, each named as its scenario in the delta and run on nix-darwin and on NixOS, reading Flume's `settings.agents` with its `null` keys dropped, as `nix/tests/collector.nix` reads `settings.telemetry`.

### 5. The set takes Flume's first release that reads `drive_variables`

`flake.nix` names Flume's newest release tag whose `crates/flume-core/src/settings.rs` reads `drive_variables`, and the lock moves its `flume` node alone. `nix/least-versions.nix` raises Flume's least version to that release, since a Flume before it does not read `drive_variables`. Where no Flume release reads it, the work stops short and names Flume's newest tag: the setting has no effect without it.

### 6. boom's least version is `0.31.0`

`nix/least-versions.nix` raises boom's least version from `0.30.0` to `0.31.0`, the first boom release that reads `BOOM_DRIVE`, since the set now relies on it. The set's boom does not move.

### 7. The decision is proposed to Boom

The decision is proposed to Boom as `flumes-agents-take-booms-drive-variable-where-boom-is-on`: where a host turns boom on, the set names `BOOM_DRIVE` in Flume's `drive_variables` for every agent on the host, a host's own list winning whole. Its sources are `boom-takes-its-drive-from-drive-boom-drive-or-local`, `an-agents-settings-give-it-its-places-drive` and `the-module-gives-each-tool-the-settings-the-set-knows`.

## Risks / Trade-offs

- [A host's Flume account gives `BOOM_DRIVE` in its `env`] → Flume refuses each stage of that account, naming the variable, the account and the layer. The commit that adds the setting carries a `Host-move` footer: such a host drops `BOOM_DRIVE` from the account's `env`, or sets `services.flume.settings.agents.drive_variables = [ ]`.
- [A host's kind or stream table gives its own `drive_variables`] → Flume takes that list whole for those agents, without `BOOM_DRIVE` unless it names it. This is Flume's rule, and the README says that a host's list replaces the set's.
- [Flume's release between `v0.46.0` and the new tag asks a host's move] → the commit that moves Flume's tag carries a `Host-move` footer for each step that those releases' notes name.
- [No Flume release reads `drive_variables` when the work starts] → the first task stops short with `flume needs`, naming Flume's newest tag.

## Migration Plan

A host takes the release that holds this change by its usual switch. With boom on, each agent Flume starts after the switch has `BOOM_DRIVE` set to its place's drive. An agent already running keeps the environment it started with. Rollback is the earlier release, or a host's `drive_variables = [ ]`.
