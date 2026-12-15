# Tasks

Work through the tasks in order. A task is done once the check it names passes, run as it names it. The groups are headings for reading.

- **The checks.** Every evaluated case runs against no store, as `nix/check.sh` does. No case builds a package or reaches the network. A case named in a task is a key of a file under `nix/tests`, which `sluice exec main -- moon run nix:test` or `nix:typecheck` prints as `nix: <case>: <what>` where it fails, a case on each platform suffixed ` on nix-darwin` and ` on NixOS`. A scenario of `install.sh` is a line of `check-install.sh`, which `sluice exec main -- moon run root:install` prints as a pass or a fail.
- **What no task changes.** The runner's code, Rollway's tree, `.github/workflows/cache.yml`, `nix/modules/tools.nix`, `nix/modules/headwater.nix`, `nix/modules/drive-variables.nix`, `nix/modules/set-versions.nix`, `nix/shell.nix` and the site. Every `.nix` file written is nixfmt's, as treefmt formats it.
- **The claim.** `the-one-install-is-a-script-that-adds-the-set-from-the-flake@cc8069611425` is proposed. No task changes it. A comment that relies on a choice of the design cites its Decision, and each claim by its name.

## 1. Rollway in the set

- [x] 1.1 `flake.nix` gains the input `rollway`, `github:boomdrivedev/rollway/<tag>`, its `nixpkgs` and `rust-overlay` following the set's, with a comment that says what the set takes from it and cites `the-flakes-set-is-each-tool-at-a-release-tag` and `rollway-is-released-as-millpond-is` (design Decision 1). `<tag>` is the release GitHub marks latest, read with `gh release list -R boomdrivedev/rollway`: `v0.2.2` when the design was written. Before pinning it, read the tag's `Cargo.lock` and `nix/packages/git-crates.nix` with `gh api 'repos/boomdrivedev/rollway/contents/<path>?ref=<tag>' --jq .content | base64 -d`; where a git package of the lock has no entry of the same `<name>-<version>`, stop short with `flume needs`, naming the tag and the package. `devenv shell -- nix flake lock` locks the input and changes no other node of `flake.lock`. `nix/tests/tags.nix` holds `rollway` to a release tag beside the other tools, and its header names Rollway. True when `sluice exec main -- moon run nix:typecheck` passes, proving "Each tag is the lock's".
- [x] 1.2 `packagesOf` in `flake.nix` gives `rollway`, `inputs.rollway.packages.${system}.rollway`, unchanged, beside `boom`, with a comment that says its git crates come by the hashes Rollway's own flake holds and cites `a-tools-flake-takes-each-git-dependency-from-its-lock` (design Decision 1). `nix/tests/typecheck.nix`'s `set` gains `rollway`. True when `sluice exec main -- moon run nix:typecheck` passes, proving "Every system's packages".
- [x] 1.3 `nix/tests/outputs.nix`'s packages gain `rollway`, and `nix/tests/packages.nix` gains the case *Rollway through its own flake*, which holds each system's `rollway` to `inputs.rollway.packages.${system}.rollway` by its `drvPath` and its `meta.mainProgram` to `rollway`, as *boom through its own flake* does, and the case *Rollway named by no release tag*, made as *boom named by no release tag* is, which expects one failure naming `rollway` and `main`. True when `sluice exec main -- moon run nix:test` passes, proving "Every system's packages", "Rollway through its own flake", "Rollway named by no release tag" and "A tool's package names no version but its pin's".

## 2. Rollway's version and range

- [x] 2.1 `nix/tool-requirements.nix` names `rollway` with the range from the version 1.1 pins to below the next breaking release, `">=0.2.2, <0.3.0"` for `v0.2.2` (design Decision 3). `nix/tests/versions.nix`'s `tools` and `tagged` gain `rollway`. True when `sluice exec main -- moon run nix:test` passes, proving "Every system's versions", "The tree's ranges", "versions.json gives each system's versions", "Each tool's version is the set's" and "The set's versions in Flume's forms", and boomdrive-versions names no finding of the tree's `versions.json`.

## 3. Rollway's switch

- [x] 3.1 `nix/modules/apps.nix` gives `services.boomdrive.rollway.enable`, by its `switch`, and `services.boomdrive.rollway.package`, by its `installed`, the set's `rollway` by default, each described as Rex's and worktrunk's are, and its `config` gains `(installing "rollway")` (design Decision 2). Its header names Rollway among the tools it installs, says Rollway gives no module of its own, starts no service and runs nothing at activation, and cites `rollway-runs-on-hosts-and-in-the-cloud-and-never-in-ci` and `each-tool-of-the-set-has-a-switch-of-its-own`. True when `sluice exec main -- moon run nix:typecheck` passes, proving "The nix-darwin module" and "The NixOS module".
- [x] 3.2 `nix/tests/apps.nix` gains, beside Rex's cases and by its own helpers, the cases *Rollway with the set's switch*, *A host's own Rollway*, *No Rollway of the set's*, *Rollway's switch off with the set's*, *No Rollway without the set's switch*, *Rollway without the set's switch* and *No step of Rollway's*, each on nix-darwin and on NixOS, as the service-modules delta's scenarios of the same names say. *Rollway without the set's switch* turns on `services.boomdrive.rollway.enable` alone, with `system.primaryUser = lib.mkForce null` on nix-darwin and no `services.boomdrive.user` on NixOS, and expects the set's `rollway` and no other package of the set's. *No step of Rollway's* reads each step of the system, as *No Rex server of the modules'* does, for the set's `rollway`'s store path. Its `everyTool` gains `rollway`, and *Every tool turned on without the runner* turns on `rollway` with the other switches of the Boomdrive module's. True when `sluice exec main -- moon run nix:test` passes, proving those cases and "Every tool turned on without the runner", "Nothing turned on" and "Only the tools turned on", each on nix-darwin and on NixOS.

## 4. The cache and the boot

- [x] 4.1 `nix/tests/workflow.nix`'s `pushed` gains `rollway` after `headwater-boomdrive-plugin` (design Decision 5). True when `sluice exec main -- moon run nix:test` passes, proving "The runner is pushed with its tools".
- [x] 4.2 `nix/boot.nix`'s `tools` gains `rollway` after `headwater`, and its answer's version is `package.src.rev` for Rollway, as for millpond and timber, its comment saying that Rollway's `--version` names the revision it was built from and its build, and no release (design Decision 5). `nix/tests/boot.nix`'s answers gain `rollway` after `headwater`. True when `sluice exec main -- moon run nix:test` passes, proving "Each tool's answer" and "Every tool installed answers".

## 5. The one install

- [ ] 5.1 `install.sh` adds `$flake#rollway` after `$flake#herdr-plugins` in its one `nix profile add`, says "flume, sluice, herdr with its plugins, Rollway, and git" where it says what it adds, and `of_the_set` takes `packages.aarch64-darwin.rollway`; its header names Rollway in the set it adds and cites `the-one-install-is-a-script-that-adds-the-set-from-the-flake` (design Decision 4). `install-cases/profiles/release.json` gains a `rollway` element of the same `originalUrl` and `url` as its other elements, its `attrPath` `packages.aarch64-darwin.rollway`, and `check-install.sh`'s header calls it the five elements this release's install adds. In `check-install.sh`, `add` gains `$flake#rollway` after `$flake#herdr-plugins`; *The set added* expects the words "flume, sluice, herdr with its plugins, Rollway, and git" and names Rollway in its pass; and *This release's set* expects `profile remove flume herdr herdr-plugins rollway sluice git`. True when `sluice exec main -- moon run root:install` passes, proving "The set added", "No runner and no crew", "This release's set", "The set beside the person's own packages" and "This release's set in the profile", under the devenv shell's sh and macOS's /bin/sh.

## 6. Format and lint

- [ ] 6.1 Every `.nix` file of `flake.nix` and `nix/` that this change writes is nixfmt's. True when `sluice exec main -- moon run nix:format` passes.
- [ ] 6.2 Every `.nix` file of `flake.nix` and `nix/` that this change writes passes statix and deadnix. True when `sluice exec main -- moon run nix:lint` passes.

## 7. The words

- [ ] 7.1 The README's **Installing with nix** names Rollway in the set's list, through its own flake at its release tag, and `github:boomdrivedev/boomdrive#rollway`, and names `services.boomdrive.rollway.enable` and `services.boomdrive.rollway.package` where it names Rex's and worktrunk's switches and packages; **Installing on a Mac in one command** names Rollway among what `install.sh` adds; `CLAUDE.md`'s description of the flake names Rollway with the tools the set's switch installs, and its description of the install names Rollway among what it adds; and `flake.nix`'s `description` and header comment name Rollway (design Decision 6). True when `sluice exec main -- moon run root:format` passes.

## 8. The specs

- [ ] 8.1 The change's delta passes OpenSpec's strict check and archives cleanly. True when `sluice exec main -- moon run root:changes` passes.

## Workflow follow-up

- The verify stage runs the repository's whole checks once, after every task is done.
- Archive the change with `devenv shell -- openspec archive the-set-installs-rollway-on-every-host --yes` once its tasks are done, and hold the archived specs to `sluice exec main -- moon run root:specs`.
