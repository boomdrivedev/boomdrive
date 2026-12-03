# Design

## Context

See `proposal.md` for why. The set today:

- **`flake.nix`'s `tools`** is `flume`, `sluice`, `crew` and `timber`. `modulesOf` imports each one's `<platform>Modules.<tool>` into the platform's `boomdrive` module, and gives each again beside `boomdrive` and `default`.
- **`nix/modules/tools.nix`** sets each of those tools' `package` to the set's by default, whether or not the runner is on. With the runner, it turns on Flume's, sluice's and timber's modules, a host's `false` winning. crew's switch is the host's.
- **The set's marketplace**, `boomdrive-claude-plugins`, lists eight plugins of the set's tools. The activation's Claude Code step, `activate.sh claude`, runs where the runner and Flume are on. It installs the plugins of the tools the host installs, and removes the marketplace's other plugins. Pending You's wake mod already reaches each session another way: lines in `environment.extraInit` put its folder on `CLAUDE_CODE_PLUGIN_DIRS`.
- **The shell**, `devShells.<system>.default`, holds the set's runner, Flume, sluice, crew, timber, herdr, Rex, portless, worktrunk and crew's companions.
- **Boom is not in the set.** No input, package, module or test names it.

boom's flake, at boom's `main` `0323ec1` (the change booms-flake-gives-a-host-module):

- **Its inputs** are `nixpkgs`, `rust-overlay` and `nix-darwin`, as timber's are.
- **Its packages**, for `aarch64-darwin`, `aarch64-linux` and `x86_64-linux`, are `boom`, also `default`, built from its tree at the workspace version of `Cargo.toml`, and `boom-claude-plugin`, its `plugins/claude-code` copied whole at the `boom` package's version.
- **Its modules** are `darwinModules.boom` and `nixosModules.boom`, each also `default`, each `{ _file; key = "github:boomdrivedev/boom#<platform>Modules.boom"; imports = [ (import ./nix/modules/boom.nix { inherit packages; }) ]; }`.
- **`services.boom`** has three options and the same behaviour on both platforms:
  - `enable`, off by default;
  - `package`, `nullOr package`, boom's flake's `boom` for the host's system by default;
  - `plugin`, `nullOr package`, boom's flake's `boom-claude-plugin` by default.
- **With `enable`**, the module puts `package` in the system profile, and links `plugin` there at `share/boom/claude-code`. Its lines in `environment.extraInit` put `/run/current-system/sw/share/boom/claude-code` on `CLAUDE_CODE_PLUGIN_DIRS`, ahead of the folders there, once. It asserts that the package and the plugin give one version. It has no `user`. It starts no service, runs nothing at activation, writes no file and runs no `claude`.

No release of boom carries the module yet. The newest tag is `v0.29.3`. The release run of boom's landing #78 stopped when GitHub gave its macOS job no runner, and the run published nothing.

This design relies on these claims:

- `boomdrive-is-the-familys-distribution`: the set holds each tool of the family at its release tag, and the modules that install it.
- `each-tool-of-the-set-has-a-switch-of-its-own`: boom is installed only where the host's configuration turns it on, by a switch of its own.
- `plugins-come-from-the-tools-flake`: boom's plugin comes from boom's flake, at boom's version.
- `a-boom-release-is-a-tag-on-a-release-commit-and-its-flake-gives-boom-and-its-plugin-at-one-version`: boom's flake gives boom, its plugin and `services.boom`, and a host that installs the plugin through the set gives `null` as the plugin.
- `the-flakes-set-is-each-tool-at-a-release-tag`: boom's packages are its own flake's derivations at a release tag.
- `each-tools-module-writes-its-own-file-from-one-option-per-key`: each tool is installed by its own module, its package the set's unless the host gives its own, and the Boomdrive module writes no file of boom's.
- `the-set-reaches-a-host-from-the-familys-cache`: the cache's workflow builds every package the set gives.
- `the-set-installs-its-plugins-into-claude-code-only-by-claude-codes-own-commands`, which this design departs from in Decision 4.
- `a-host-has-no-runner`, whose consequences retire `boomdrive run` and its service, read for Decision 3.
- `a-build-takes-its-version-from-its-tree` and `a-change-to-what-the-site-shows-is-content-work`, read for Decision 1 and the non-goals.

## Goals / Non-Goals

**Goals:**

- `services.boom` on every system that takes the set's modules is boom's own module, at the tag the lock names, declared once however the host imports it.
- A host turns Boom on by `services.boom.enable` alone, with the runner or without, and gets the set's boom and plugin, which the family's cache holds.
- Claude Code loads boom's plugin once in each session, from one installer.

**Non-Goals:**

- **boom's settings and store.** boom makes its own store when it first runs, and a person writes its settings. The set knows no fact of either.
- **A user for boom.** boom's module installs system-wide and has no `user`. `nix/modules/nixos.nix` gives it none.
- **The site.** A change to the tools the site shows is content work (`a-change-to-what-the-site-shows-is-content-work`).
- **boom's release.** The release that carries the module is boom's to cut.

## Decisions

### Decision 1: boom through its own flake, at its release tag

`flake.nix` gains the input `boom`, `github:boomdrivedev/boom/v<x.y.z>`, with `nixpkgs`, `rust-overlay` and `nix-darwin` following the set's, as timber's do. The tag is boom's first release whose tree holds `nix/modules/boom.nix`. The lock locks it.

The set gives `boom = inputs.boom.packages.${system}.boom` and `boom-claude-plugin = inputs.boom.packages.${system}.boom-claude-plugin`, each unchanged. Because boom's module defaults to the same attributes of the same evaluation, its defaults and the set's packages are one derivation each. The cache's workflow lists `packages.<system>` by name, so it builds and pushes both with no change of its own.

The type check's `set` gains the two names, and `nix/tests/tags.nix` holds boom to a release tag beside the other tools.

Not taken:

- **A recipe of this flake's for boom.** boom publishes a flake, so a recipe here breaks `the-flakes-set-is-each-tool-at-a-release-tag`.
- **boom at a commit of `main`.** The set names each tool by its release tag. A commit of `main` reports `0.0.0` (`a-build-takes-its-version-from-its-tree`).
- **boom's own `nixpkgs`.** Its packages then differ from the paths the set's nixpkgs gives, and the cache holds them only if built twice.

### Decision 2: boom's module, imported and re-exported

`flake.nix`'s `tools` gains `boom`, after `timber`. So the platform's `boomdrive` module, and `default`, imports `inputs.boom.<platform>Modules.boom`, and `modulesOf` gives it again as `darwinModules.boom` and `nixosModules.boom`. boom's module carries its own key. So a host that imports boom's flake's module too, or imports `default` and `boomdrive`, declares `services.boom` once.

The comments of `flake.nix` that name the tools' modules name boom's.

### Decision 3: boom's switch is the host's, with the runner or without

`services.boom.enable` stays boom's module's own default, off. `nix/modules/tools.nix` does not turn it on with the runner, as it leaves crew's switch to the host.

Why: the newest version of `each-tool-of-the-set-has-a-switch-of-its-own` dropped the words "The runner's switch turns on its tools by default", and `a-host-has-no-runner` retires `boomdrive run` and its service. A new tool joins the set by its own switch alone. boom also needs nothing of the runner's: it reads its own store and no file of the runner's.

Not taken: the runner's switch turning on boom by default, as it turns on Flume's, sluice's and timber's modules. A host with the runner then gets boom and a plugin in each session without naming either, and the default grows a rule that the newest claim removed.

### Decision 4: boom's plugin comes by boom's module alone

boom's module links the plugin in the system profile and puts that folder on each login's `CLAUDE_CODE_PLUGIN_DIRS`. The set's marketplace does not list boom's plugin, and `activate.sh claude` is given no plugin of boom's to install or to remove. So one installer loads the plugin, and Claude Code loads it once in each session.

This departs from `the-set-installs-its-plugins-into-claude-code-only-by-claude-codes-own-commands`, which says that the marketplace lists each Claude Code plugin that a tool of the set ships, and that each home gets the plugins of the tools that the host installs. boom's plugin is the one plugin of the set's tools that the marketplace does not list. The reasons:

- The plugin reaches every session of every login, a person's own and each agent's that Flume starts, with the runner or without. The marketplace's step runs only where the runner and Flume are on.
- The folder in the system profile keeps its path across switches, and holds the plugin of the boom beside it. So a session never runs one release's hook against another release's boom.
- boom's module refuses a boom and a plugin of two versions. The marketplace's step has no such check across a home and the profile.

A new version of that claim names boom's plugin as the one that boom's own module loads, and is proposed to Boom with this change (its version is named in **Claims proposed**).

Not taken: boom's plugin in the set's marketplace, installed by `activate.sh claude`, with `services.boom.plugin` set to `null` by default. A host without the runner and Flume then gets boom with no plugin. boom's decision allows this way, but the step reaches only the homes that Flume's status gives, and only where the runner and Flume are on.

### Decision 5: boom's package and plugin are the set's unless the host gives its own

`nix/modules/tools.nix` sets `services.boom.package` and `services.boom.plugin` to the set's `boom` and `boom-claude-plugin` by `lib.mkDefault`, whether or not the runner is on, as it sets the other tools' packages. With Decision 1 these are the same derivations as boom's module's defaults. The line still matters where a host imports boom's flake at another tag: the set's value then wins over that module's default, and the set's boom stays the one the cache holds. A host's own value wins over both, and `null` installs none, as boom's module gives.

### Decision 6: boom on the shell's PATH

`nix/shell.nix` puts the set's `boom` on the shell's `PATH`, after `timber`, since a person and the agents run `boom` in a checkout, as they run `timber`. The shell links no plugin, so a Claude Code session in the shell loads boom's plugin only where boom's module is on.

### Decision 7: The tests

Every case runs against no store, as `nix/check.sh` does.

- **`nix/tests/typecheck.nix`**: *Every system's packages* lists `boom` and `boom-claude-plugin`.
- **`nix/tests/tags.nix`**: `boom` joins the tools that a release tag names. `nix/tests/packages.nix` gains *boom named by no release tag*.
- **`nix/tests/packages.nix`**: *boom through its own flake* holds the set's `boom` to boom's flake's own by `drvPath`, its program `boom` and its version the lock's tag without the `v`.
- **`nix/tests/boom.nix`**, new, imported by `nix/tests/default.nix`, as `nix/tests/timber.nix` holds timber's plugins: *boom's plugin from boom's pin* holds `boom-claude-plugin` to boom's flake's own by `drvPath`, at the set's boom's version. *A plugin other than its boom* runs the same version check on a plugin of `0.29.3` and a boom of `0.30.0`, two `runCommand`s, and expects its one failure.
- **`nix/tests/tools.nix`**: `tools` gains `boom`. *The tools' modules re-exported* expects `boom` too, and *boom's own module beside the set's* is added, on each platform.
- **`nix/tests/apps.nix`**: the cases of the new requirement *The modules install boom by its own switch, replaceable or dropped*, on each platform. *Every tool turned on without the runner* turns on boom's module and expects the set's `boom`.
- **`nix/tests/sessions.nix`**: *boom turned on with the runner and crew* expects the step's lists unchanged.
- **`nix/tests/way-in.nix`**: *Every system's shell* expects `boom`.

A host's own boom in *A host's own boom* is two `runCommand`s of one version, so boom's module's assertion holds.

### Decision 8: The words

The README's **Installing with nix** names boom among the set's tools, through its own flake at its release tag with its Claude Code plugin from the same tag. It names `services.boom` among the tools' own modules, re-exported. It says that `services.boom.enable` is the host's to turn on, with the runner or without, and that boom's module puts the plugin on each login's `CLAUDE_CODE_PLUGIN_DIRS`, so the set's marketplace does not list it. It names boom in the shell's `PATH`. `CLAUDE.md`'s description of the flake names boom beside timber, and the `description` of `flake.nix` names Boom. No check reads these words.

## Risks / Trade-offs

- [No release of boom carries the module] → The lock names a release tag, never a commit (Decision 1). The build waits until boom releases its landing #78. The task that pins boom names the check that the tag's tree holds `nix/modules/boom.nix`.
- [A home that installed boom's plugin from another marketplace loads it twice] → That install is the person's own, and the person removes it. The set's step removes only the marketplace's own plugins, as `the-set-installs-its-plugins-into-claude-code-only-by-claude-codes-own-commands` says of any plugin from another marketplace.
- [boom's Rust and the set's `rust-overlay`] → boom builds with `pkgs.rust-bin.stable.<.prototools' rust>`. Following the set's `rust-overlay` needs that version in the set's lock. Both trees pin `1.98.1` today. Where a later boom pins a newer Rust, the lock moves `rust-overlay` in the same change.
- [Two lines on `CLAUDE_CODE_PLUGIN_DIRS`] → Pending You's and boom's lines each put one folder ahead, once, and keep the rest. Their order does not matter to Claude Code.

## Claims proposed

- `the-set-installs-its-plugins-into-claude-code-only-by-claude-codes-own-commands@3606a9370223`, proposed in entry 2912 and amending `c432d04833cd`: boom's plugin is the one that boom's own module loads, and the marketplace does not list it (Decision 4). Its cause is `a-boom-release-is-a-tag-on-a-release-commit-and-its-flake-gives-boom-and-its-plugin-at-one-version`.
