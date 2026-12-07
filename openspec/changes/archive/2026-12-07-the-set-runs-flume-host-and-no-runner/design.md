# Design

## Context

See proposal.md, Why. Today `services.boomdrive.enable` is the runner's switch: it runs `boomdrive run` as a launchd agent or a systemd user unit, writes the runner's file from `services.boomdrive.accounts` and `settings`, signs the runner's copy on nix-darwin, and turns each tool of the set on by default. `flume host` already runs as Flume's own module's service, `flume-host`, and sluice's daemon as sluice's own module's service. crew, its companions and portless come in through the same module, by crew's flake input and this flake's recipes. crew's flake, at its pin of this flake (`v0.42.3`), imports the set's module as `boomdrive-crew` and sets `services.boomdrive.enable`, `accounts`, `settings.repository_root`, `pendingyou.enable` and `portless.enable`.

The claims this design rests on:

- `a-host-has-no-runner`: `flume host` holds the host's socket, and no runner runs.
- `a-host-that-runs-crew-takes-the-boomdrive-crew-flake`: crew, recutils, the runner, crit, portless, Pending You and crew's services come from `boomdrive-crew`.
- `boomdrive-is-the-familys-distribution`: the repository holds the flake set, the host modules, the marketplace and `install.sh`.
- `each-tool-of-the-set-has-a-switch-of-its-own`, `each-tools-module-writes-its-own-file-from-one-option-per-key` and `a-tools-file-is-written-only-by-its-own-module-by-hand-or-by-a-local-layer`.
- `the-service-manager-starts-each-resident`: where the set runs, the service manager starts `flume host` and sluice's daemon.
- `on-macos-flume-hosts-service-runs-a-signed-copy`: `flume host`'s agent runs a copy that the host's identity signs.
- `the-service-manager-ticks-millpond`: the service manager ticks each named inbox on a timer.
- `the-set-reaches-a-host-from-the-familys-cache` and `the-flakes-set-is-each-tool-at-a-release-tag`.
- `the-one-install-is-a-script-that-adds-the-set-from-the-flake`, which this design changes (Decision 8).
- `the-boot-starts-a-place-before-a-set-reaches-a-box`.
- `a-release-that-changes-a-kept-field-names-the-hosts-move-in-its-notes`.

## Goals / Non-Goals

**Goals:**

- A host that imports the set's module and turns its switch on runs `flume host` and sluice's daemon as services, and no runner, with every other tool of the set it turns on.
- Nothing of crew's reaches a host through the set.
- Each accepted rule that the runner carried for the set, the signed copy and millpond's tick, holds with no runner.

**Non-Goals:**

- The runner's crates, `protocol/`, and the runner's own specs stay in this tree. They leave in a later change, once crew needs no runner.
- crew's flake is crew's own. This change does not write `boomdrive-crew`'s runner, companions or portless.
- Flume's module is Flume's own. This change asks no change of it.

## Decisions

### 1. `services.boomdrive.enable` stays, as the set's switch

The option keeps its name. With it on, the modules turn on by default Flume's, sluice's and timber's modules, sluice's daemon, the check caches, and each switch of the Boomdrive module's own: herdr, Ghostty, Rex, worktrunk, millpond and the launcher. Each tool keeps its own switch, and a host's own value wins (`each-tool-of-the-set-has-a-switch-of-its-own`). Every condition "with the runner" in the modules reads the same switch, so the caches, the telemetry, Claude Code's documents and the plugins' install keep their conditions.

Before: the switch ran the runner and turned the tools on. Now: it turns the tools on and runs no runner.

Not taken:

- No umbrella switch, each tool by its own switch alone. Each host writes about ten lines to get what one line gives today, and every host's configuration fails evaluation at the switch.
- A new option name, such as `services.boomdrive.set.enable`. It renames for nothing, and every host moves by hand.

The decision is proposed to Boom as `the-sets-switch-runs-flume-host-and-sluices-daemon-and-no-runner`.

### 2. The runner's options go, and no removed-option module holds their names

`services.boomdrive.package`, `accounts`, `settings`, `logFile`, `dataDir` and `cloneDirs` are no longer declared. A host that sets one fails evaluation with Nix's own words, which name the option. The modules declare no `mkRemovedOptionModule` for them, so crew's flake can declare the same paths in the runner's module that it carries, and a crew host's configuration keeps its names. The companions' and portless's switches go the same way.

Not taken: a removed-option module with a message that names crew's flake. Its words are clearer, but it holds the option paths, so crew's flake must invent new names for each of them.

### 3. The runner's package stays an output of the flake, outside the set

The flake keeps `packages.<system>.boomdrive`, the runner built from this tree. No module installs it, the install adds none, and `lib.versions` names none. crew's flake takes it from this flake's input. `default` becomes `flume`, the set's resident.

The runner's source, its recipe and its git crates' hashes are this tree's, and only this tree's lock moves them. The family's cache, which only this repository's workflow pushes (`the-set-reaches-a-host-from-the-familys-cache`), then holds the runner for crew's hosts.

This reads "the set carries none of them" in `a-host-that-runs-crew-takes-the-boomdrive-crew-flake` as what the set's modules and its install put on a host. A host the cloud plans for still gets no runner, which is that claim's point. Proposed to Boom as `boomdrives-flake-builds-the-runner-for-crews-flake`.

Not taken: crew's flake builds the runner from this tree by a recipe of its own. Each crew host compiles the runner, and the git crates' hashes live in crew's tree, apart from the lock they follow.

### 4. crew's companions and portless leave with crew

Pending You, Plannotator and plannotator-tui, with their herdr plugins, Pending You's folder, `pendingyou-signin`, its MCP server and its wake mod, and portless all leave the flake and its lock. The claim names Pending You and portless. Plannotator and plannotator-tui leave too: the modules install them only with crew's module on, and they are crew's companions, as this tree's own words call them. Their recipes, `nix/packages/{pendingyou,pendingyou-herdr-plugin,plannotator-herdr-plugin,portless}.nix` and `pendingyou-skill.md`, leave this tree. crew's flake writes its own.

### 5. Flume's agent runs the signed copy, by the step that signed the runner's

The nix-darwin module gives Flume's agent `flume-host` its `ProgramArguments`, at `lib.mkForce`, so it runs the signed copy where the copy is of the agent's own package:

```sh
/bin/wait4path /nix/store && if [ "$(/bin/cat '/Library/Application Support/Boomdrive/flume.source' 2>/dev/null)" = '<flume>/bin/flume' ]; then exec '/Library/Application Support/Boomdrive/flume' host; else exec '<flume>/bin/flume' host; fi
```

Every other key of the agent stays Flume's module's. `activate.sh sign` names the copy, its `.source` file and its identifier after the program's base name, so it signs `<flume>/bin/flume` into `/Library/Application Support/Boomdrive/flume` under the identifier `flume`. The step runs wherever Flume's module declares its agent, that is with Flume on and its package given.

The identity keeps its name, `Boomdrive runner`, so a host that holds one makes no second one. The runner's old copy, `/Library/Application Support/Boomdrive/boomdrive`, stays where it is, as the claim allows for a host that turns the module off.

Not taken:

- A new identity name. Each host would keep the old identity and make a second one.
- Signing in Flume's own module. The claim binds boomdrive, and Flume's module would need the host's identity. One tool signs, the set.

### 6. On NixOS, the set's user lingers with the set's switch

With the switch on, the NixOS module sets `users.users.<services.boomdrive.user>.linger = true`. The user manager then starts at boot, and with it `flume-host` and sluice's daemon. sluice's own module lingers its user wherever its daemon is on. The set's linger keeps `flume host` up where a host turns sluice's daemon off.

### 7. The service manager ticks millpond once a minute

One job of the set's user, `boomdrive-millpond-tick`, runs a new script, `nix/modules/millpond-tick.sh`, with the installed millpond and each inbox name of `services.boomdrive.millpond.settings.inbox`, in order. For each inbox, it runs `millpond tick --inbox <name> --json`. It says one line for each tick that exits other than 0 or gives no answer, and goes on. It exits 0. On nix-darwin the job is a launchd user agent with `StartInterval = 60`, neither kept alive nor run at load, whose line waits for `/nix/store`. On NixOS it is a oneshot user service with a user timer every 60 seconds, as the caches' refresh is. The job exists only where millpond's switch is on, its package is given and an inbox is named. The runner's `inboxes` key goes with the runner's file.

60 seconds is the runner's own default control pass, so an inbox is ticked as often as before. It is cheap to change.

### 8. The install adds the set alone, and finds what is installed by the profile

`install.sh` adds `flume`, `sluice`, `herdr` and `herdr-plugins` of its tag, and `nixpkgs#git`. With no runner, two checks change:

- A host that Nix sets up is one whose `~/.config/flume/config.toml` links into `/nix/store`, since Flume's module links it.
- The set already installed is read from `nix profile list --json`, with the reader the uninstall already uses. An element of this release's flake means the set is there, and an element of another release's stops the install, naming `install.sh --uninstall`.

The attach runs the profile's own `flume`. Given no attach command, the install names `flume host attach` and crew's flake, `github:boomdrivedev/crew`, for a host that runs crew. The uninstall still takes out `boomdrive` and `crew` where an earlier release's install added them, and still boots out setup's agents, so a host moves off an older install with one command.

This changes `the-one-install-is-a-script-that-adds-the-set-from-the-flake`, whose outcome adds the runner and crew and names `boomdrive setup`. Its new version is proposed to Boom with this design's switch decision as its cause.

### 9. The launcher is the set's own

No drive is left in the set to make an entry for, so the modules install the set's own `boomdrive-launcher`, with the one entry `Default stream`. A host makes its entries by the launcher's override and gives that package as `services.boomdrive.launcher.package`.

### 10. `herdr-plugins` takes the tree's version

`herdr-plugins` took the runner's package for its version and homepage. It takes the version of the tree's `Cargo.toml`, the release's, and names its homepage itself, so it needs no runner's package.

### 11. The tests and fixtures of what leaves go with it

The nix cases of the runner's file, its accounts, drives, data and clone folders, crew's drives, kept repositories and source, and the companions go with their code. So do `nix/tests/files/{empty,crew,hosted,cloud}.toml`, `nix/tests/data-dirs.json`, `nix/tests/clone-dirs.json` and `nix/tests/view-dirs.json`, and the runner's crate test that reads them, `crates/boomdrive/tests/module_files.rs`, since no module renders the runner's file. `nix/tests/files/setup.toml` stays, since `crates/boomdrive/tests/setup.rs` reads it.

## Risks / Trade-offs

- [A crew host that moves its Boomdrive input past this release loses the runner and crew] → crew's flake pins Boomdrive's release, and the commit names each host's move in `Host-move:` footers: a crew host takes `boomdrive-crew`, which keeps its pin until crew's own change carries the runner, its companions and portless.
- [crew's flake must write recipes for Pending You, Plannotator and portless, and the family's cache no longer holds them] → Their builds are small: an npm tarball, numtide's flake and a Node build. The runner, the costly build, stays in the cache (Decision 3).
- [`services.boomdrive.enable` changes its meaning with no evaluation error] → A host that set only the switch runs the set with no runner. A host that set the runner's options fails evaluation at those options. The `Host-move:` footers name both.
- [Flume's module changes its agent's keys] → The set sets only `ProgramArguments`. A nix test holds the agent's line, and fails where Flume's agent is not declared.

## Migration Plan

- The change lands as one release. Its commit that removes the runner names each host's move in `Host-move:` footers: a host that set `services.boomdrive.accounts`, `settings` or crew's options takes crew's flake, `boomdrive-crew`, at a crew release that pins a Boomdrive release with the runner; a host that set the switch alone keeps it and runs no runner; a profile install runs `install.sh --uninstall` from an earlier release or this one before it installs this one.
- On nix-darwin, the first switch signs Flume's copy, and macOS asks once for what `flume host` reads.
- Rollback is the earlier release's tag in the host's flake input.
