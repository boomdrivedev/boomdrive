# Tasks

Work through the tasks in order. A task is done once the check it names passes, run as it names it. The groups are headings for reading.

- **The checks.** Every evaluated case runs against no store, as `nix/check.sh` does. No case builds a package or reaches the network. A case named in a task is a key of a file under `nix/tests`, which `sluice exec main -- moon run nix:test` or `nix:typecheck` prints as `nix: <case>: <what>` where it fails, a case on each platform suffixed ` on nix-darwin` and ` on NixOS`. Each task leaves every case of the project's type check and test holding.
- **What no task changes.** The runner's code and its weir revision, `crates/`, the cache's workflow, the boot (`nix/boot.nix`, `nix/boot-stand-in.nix`), `nix/modules/tools.nix`, `nix/modules/apps.nix` and the site. Every `.nix` file written is nixfmt's, as treefmt formats it.
- **The claims.** The design's decision is proposed to Boom as `flumes-agents-take-booms-drive-variable-where-boom-is-on`, and no task changes it. A comment that relies on a choice of the design cites its Decision and the claim by name.

## 1. The set's Flume reads `drive_variables`

- [x] 1.1 `flake.nix`'s input `flume` names `github:boomdrivedev/flume/<tag>`, and `flake.lock` locks it by `devenv shell -- nix flake update flume`, nothing else of the lock moving (design Decision 5). `<tag>` is Flume's newest release tag whose `crates/flume-core/src/settings.rs` reads `drive_variables`, read with `gh release list -R boomdrivedev/flume` and `gh api -H 'Accept: application/vnd.github.raw' 'repos/boomdrivedev/flume/contents/crates/flume-core/src/settings.rs?ref=<tag>'`. Where no release reads it, stop short with `flume needs`, naming Flume's newest tag. For each Flume release after `v0.46.0` up to `<tag>` whose notes, `gh release view <release> -R boomdrivedev/flume`, ask a host's step or mark a breaking change, the commit carries a `Host-move:` footer naming the step, a reset of Flume's state naming its folders as the README's **Moving a host** gives them (`an-upgrade-of-flume-or-sluice-starts-with-no-state`). True when `sluice exec main -- moon run nix:typecheck` passes, proving "Every system's packages" and "Each tag is the lock's".
- [x] 1.2 `nix/least-versions.nix` raises `flume` to `<tag>`'s version without its `v`, and `boom` to `0.31.0`, the first boom release that reads `BOOM_DRIVE` (design Decisions 5 and 6; `each-release-names-each-tools-least-version`). True when `sluice exec main -- moon run nix:test` passes, proving "The tree's least versions" and "Every system's versions".
- [x] 1.3 `Cargo.toml`'s comment on the weir crates names `5d17713` as the revision of Flume `v0.46.0`, the runner's least Flume, whose `host.toml` the runner reads, and no longer as the revision of the set's Flume. No revision, crate or lock of the runner moves. True when `sluice exec main -- moon run root:format` passes.

## 2. `BOOM_DRIVE` for Flume's agents

- [x] 2.1 `nix/modules/drive-variables.nix` sets `services.flume.settings.agents.drive_variables = lib.mkDefault [ "BOOM_DRIVE" ]` where `config.services.boom.enable` is on, and nothing else. Its header says why and cites `the-module-gives-each-tool-the-settings-the-set-knows`, `boom-takes-its-drive-from-drive-boom-drive-or-local`, `an-agents-settings-give-it-its-places-drive` and `flumes-agents-take-booms-drive-variable-where-boom-is-on` (design Decisions 1, 2 and 4). `nix/modules/darwin.nix` and `nix/modules/nixos.nix` import it beside `./collector.nix`. A new `nix/tests/drive-variables.nix`, listed in `nix/tests/default.nix`, reads Flume's `settings.agents` with its `null` keys dropped, as `nix/tests/collector.nix` reads `settings.telemetry`, and gives the cases *boom's drive with the set's switch*, *boom's drive without the set's switch* and *No drive variable with the set's switch alone*. The commit carries the footer `Host-move: A host whose Flume account gives BOOM_DRIVE in its env drops it there, or sets services.flume.settings.agents.drive_variables = [ ]; Flume refuses each stage of such an account otherwise.` True when `sluice exec main -- moon run nix:test` passes, proving those three cases, each on nix-darwin and on NixOS.
- [x] 2.2 `nix/tests/drive-variables.nix` gives the cases *A host's own drive variables*, *A host that gives no drive variable* and *A host's other key of the agents table*, each as its scenario in the delta says (design Decision 3). True when `sluice exec main -- moon run nix:test` passes, proving those three cases, each on nix-darwin and on NixOS.
- [x] 2.3 Every `.nix` file that this change writes is nixfmt's and passes statix and deadnix. True when `sluice exec main -- moon run nix:format nix:lint` passes.

## 3. The words

- [x] 3.1 The README's **Installing with nix**, beside boom's switch, says what the delta's "The README names the agents' drive variable" asks: with boom on, the set names `BOOM_DRIVE` in `services.flume.settings.agents.drive_variables`, so each agent Flume starts reads and writes boom's records of its place's drive, `local` for a place of `local`; a host's own list replaces the set's whole, `[ ]` giving none; and Flume refuses a stage whose account's `env` gives `BOOM_DRIVE`. `CLAUDE.md`'s description of the flake says, beside boom's switch, and `openspec/config.yaml`'s `context` says, beside the tools each switch turns on, that where a host turns boom on the modules give Flume's agents `BOOM_DRIVE`, citing `flumes-agents-take-booms-drive-variable-where-boom-is-on`. True when `sluice exec main -- moon run root:format` passes.

## 4. The specs

- [x] 4.1 The change's delta passes OpenSpec's strict check and archives cleanly. True when `sluice exec main -- moon run root:changes` passes.

## Workflow follow-up

- Archive the change with `devenv shell -- openspec archive the-sets-agents-read-boom-from-their-places-drive --yes` once its tasks are done, and hold the archived specs to `sluice exec main -- moon run root:specs`.
