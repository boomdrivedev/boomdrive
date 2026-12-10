# Tasks

Work through the tasks in order. A task is done once the check it names passes, run as it names it.

- **The checks.** Every evaluated case runs against no store, as `nix/check.sh` does. A case named in a task is a key of a file under `nix/tests`, which `sluice exec main -- moon run nix:test` or `nix:typecheck` prints as `nix: <case>: <what>` where it fails.
- **What no task changes.** The runner's code, the cache's workflow, `nix/modules/interval-bound.sh`, `nix/modules/activate.sh` and the site.
- **The claim.** `the-service-manager-ticks-millpond@86b51d9868a6` is proposed: it names each drive the host names in place of each named inbox. A comment that relies on it cites it by name.

## 1. The pins

- [x] 1.1 `flake.nix` names boom at `v0.39.0`, timber at `v0.12.0` and millpond at `v0.2.0`, and `devenv shell -- nix flake update boom timber millpond` moves those three nodes of `flake.lock` alone. `nix/packages/millpond-git-crates.nix` holds each git package of millpond's `Cargo.lock` at the tag, weir's at 7660469906bc and LiveStore's at fc59ceea4843, with the hashes timber's flake and sluice's `nix/git-crates.nix` hold for the same revisions. True when `sluice exec main -- moon run nix:test` passes, proving "millpond through its own flake", and `devenv shell -- nix build .#millpond .#boom .#timber` builds.
- [x] 1.2 `nix/least-versions.nix` names boom `0.38.0`, timber `0.12.0` and millpond `0.2.0`. True when `sluice exec main -- moon run nix:test` passes, proving "The tree's least versions".

## 2. millpond's drives

- [x] 2.1 `nix/modules/millpond.nix` drops the option `settings.inbox` and gives `services.boomdrive.millpond.drives`, a list of drive ids of weir's form, empty by default. The configuration is rendered and linked, and the tick declared, where a drive is named. A drive named twice, and a `settings.inbox`, fail evaluation, the latter naming `services.boomdrive.millpond.drives` (design Decisions 1 to 3). `nix/tests/millpond.nix` names the drives `home` and `work` and expects a rendered configuration with no inbox, and gains the cases *A drive named twice* and *An inbox in millpond's settings*; `nix/tests/headwater.nix` and `nix/tests/interval.nix` name the drive `home`. True when `sluice exec main -- moon run nix:test` passes, proving those cases and every case of millpond's and headwater's that held before.
- [x] 2.2 `nix/modules/millpond-tick.sh` runs `<millpond> tick --drive <drive>` for each drive, in order, and says a refused tick in one line naming the drive (design Decision 4). `nix/tests/millpond-tick.sh` expects `millpond tick --drive home;millpond tick --drive work` and lines naming the drive. True when `sluice exec main -- moon run nix:test` passes, proving the tick's cases.

## 3. The boot

- [x] 3.1 `nix/boot.nix` and `nix/tests/boot.nix` hold timber's answer, as millpond's, to the revision of its tag, `set.timber.src.rev`, since timber v0.12.0's `--version` names its revision and its build and no release. True when `sluice exec main -- moon run nix:test` passes, proving "Each tool's answer".

## 4. Format and lint

- [x] 4.1 Every file this change writes is nixfmt's and treefmt's, and passes statix, deadnix and shellcheck. True when `sluice exec main -- moon run nix:format nix:lint root:format` passes.

## 5. The words

- [x] 5.1 `README.md`'s **Installing with nix** and `CLAUDE.md` say the service manager ticks each drive `services.boomdrive.millpond.drives` names. True when `sluice exec main -- moon run root:format` passes.
