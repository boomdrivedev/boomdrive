# Tasks

Work through the tasks in order. A task is done once the check it names passes, run as it names it. The groups are headings for reading.

- **The checks.** Every evaluated case runs against no store, as `nix/check.sh` does. No case builds a package or reaches the network. A case named in a task is a key of a file under `nix/tests`, which `sluice exec main -- moon run nix:test` or `nix:typecheck` prints as `nix: <case>: <what>` where it fails, a case on each platform suffixed ` on nix-darwin` and ` on NixOS`. Each task leaves every case of the project's type check and test holding.
- **What no task changes.** The runner's code, `crates/`, `Cargo.toml`, `set-version.sh`, `install.sh`, `flake.lock` and the flake's inputs, `nix/least-versions.nix`, `nix/modules/tools.nix`, the cache's workflow, the boot (`nix/boot.nix`, `nix/boot-stand-in.nix`) and the site. Every `.nix` file written is nixfmt's, as treefmt formats it.
- **The claims.** The design's decision is proposed to Boom as `the-set-gives-flume-its-versions-in-host-set`, and no task changes it. A comment that relies on a choice of the design cites its Decision and the claim by name.

## 1. One expression for each tool's version

- [x] 1.1 A new `nix/versions.nix` holds the expression that `flake.nix`'s `lib.versions` computes today: given the flake's packages and a system, each tool that `nix/least-versions.nix` names, with `version`, the version of the set's package of that name for the system or `null`, and `least`. Its header says why it is one file and cites `each-release-names-each-tools-least-version` and design Decision 3. `flake.nix`'s `lib.versions` calls it for each system, and gives the same value as before. True when `sluice exec main -- moon run nix:test` passes, proving "Every system's versions", "The tree's least versions" and "The tree's versions on every system".

## 2. The set's versions in Flume's configuration

- [ ] 2.1 A new `nix/modules/host-set.nix`, taking `{ packages }`, sets `services.flume.settings.host.set` where `config.services.flume.enable` is on, at the modules' normal priority, and nothing else: `version`, `v` and the workspace version of the tree's `Cargo.toml`, and `tools`, each tool of `nix/versions.nix` for the host's system whose `version` is not `null`, mapped to that version (design Decisions 1 to 4). Its header says why and cites `each-machine-tells-the-cloud-its-sets-version-and-each-tools`, `the-module-gives-each-tool-the-settings-the-set-knows` and `the-set-gives-flume-its-versions-in-host-set`. `nix/modules/darwin.nix` and `nix/modules/nixos.nix` import it beside `./drive-variables.nix`, and their headers name it. A new `nix/tests/host-set.nix`, listed in `nix/tests/default.nix`, reads Flume's `settings.host` with its `null` keys dropped, as `nix/tests/drive-variables.nix` reads `settings.agents`, takes the expected version from the tree's `Cargo.toml` and the expected tools from `outputs.lib.versions` of each platform's system, and gives the cases *The set's versions with the set's switch*, *The set's versions without the set's switch*, *The set's version is the tree's* and *Each tool's version is the set's*. True when `sluice exec main -- moon run nix:test` passes, proving those four cases, each on nix-darwin and on NixOS.
- [ ] 2.2 `nix/tests/host-set.nix` gives the cases *No set's versions without Flume*, *A host's other key of the host table*, *A host's own set version* and *A host's forced set version*, each as its scenario in the delta says (design Decisions 1 and 4). *A host's own set version* holds where evaluating Flume's `settings.host` fails. True when `sluice exec main -- moon run nix:test` passes, proving those four cases, each on nix-darwin and on NixOS.
- [ ] 2.3 Every `.nix` file that this change writes is nixfmt's and passes statix and deadnix. True when `sluice exec main -- moon run nix:format nix:lint` passes.

## 3. The words

- [ ] 3.1 The README's **Installing with nix**, beside boom's drive variable, says what the delta's "The README names the set's versions" asks: wherever the set installs Flume, the set gives Flume's configuration `[host.set]` by `services.flume.settings.host.set`, the set's release tag and each tool's version that the set carries, which flume host tells the cloud; a host does not give them, and its `lib.mkForce` alone overrides them; a Mac set up by the install alone gives none, so its flume host tells flume's version alone. `CLAUDE.md`'s description of the flake says, and `openspec/config.yaml`'s `context` says, beside boom's drive variable, that wherever the modules install Flume they give Flume's configuration the set's version and each tool's version in `[host.set]`, citing `the-set-gives-flume-its-versions-in-host-set`. True when `sluice exec main -- moon run root:format` passes.

## 4. The specs

- [ ] 4.1 The change's delta passes OpenSpec's strict check and archives cleanly. True when `sluice exec main -- moon run root:changes` passes.

## Workflow follow-up

- Archive the change with `devenv shell -- openspec archive the-set-tells-flume-host-its-version-and-each-tools --yes` once its tasks are done, and hold the archived specs to `sluice exec main -- moon run root:specs`.
