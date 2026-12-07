# Verify: the-set-runs-flume-host-and-no-runner

The work on `change/the-set-runs-flume-host-and-no-runner` at `7f38ab28`,
cut from `bolt/boomdrives-set-leaves-crew-to-crews-flake` (`e897144d`),
falls short. The whole checks pass, and OpenSpec finds every task done
and the change valid. The code contradicts no scenario of the six
delta specs. But two scenarios have no case that runs and proves them,
and the README still says the set's module does what it no longer does.
The change is not archived. It goes back to its code stage with the
three findings below.

## Findings

1. **The case of "The set's launcher" in the binary-cache spec never
   runs.** `nix/tests/cache.nix:158` and `nix/tests/apps.nix:1387` both
   make the cases `The set's launcher on nix-darwin` and
   `The set's launcher on NixOS`. `nix/tests/default.nix` merges
   `apps.nix` after `cache.nix` with `//`, so the keys of `apps.nix` win
   and `cache.nix`'s `setsLauncher` is dropped before it is evaluated.
   The collision came in with `16ab55c0`, where `cache.nix`'s
   "A host's drives in the launcher" took the name of the binary-cache
   delta's scenario, which is the same as the service-modules delta's.
   So no running case checks what only that case checks: with the
   host's overlay in place, the launcher has `drives == [ ]`, and on
   nix-darwin its menu is the flake's own
   (`binary-cache`, "The set's launcher is the flake's own", scenario
   "The set's launcher"). A case of `cache.nix` named for its own
   subject, as its predecessor was, fixes it.

2. **"A host's own Flume" of the package requirement has no case.** The
   service-modules delta's ADDED requirement "Each tool's package is the
   set's unless the host gives one of its own" says: WHEN
   `services.flume.package` is a package of the host's own THEN the
   system profile holds it and not the set's Flume, and Flume's
   activation links the same file it links with the set's. The code
   does it (`nix/modules/tools.nix:51`, `lib.mkDefault`). No case checks
   it. The scenario replaces "A host's own crew", whose case, `ownCrew`
   in `nix/tests/tools.nix`, left with crew, and no case for Flume took
   its place. `apps.nix`'s "A host's own Flume" is the herdr-plugins
   requirement's scenario of that name and checks only
   `services.boomdrive.herdr.plugins`.

3. **The README's "Running on a host" says the set's module writes the
   runner's `inboxes`.** `README.md:325-329`: "On a host on the set, the
   module installs millpond with the runner and names each inbox once,
   in `services.boomdrive.millpond.settings.inbox`: it writes millpond's
   own host configuration, linked at `~/.config/millpond/config.toml`,
   and the runner's `inboxes` from it." After this change the modules
   write no runner's file and no `inboxes`, and install millpond with
   the set's switch. The service manager ticks each inbox
   (`boomdrive-millpond-tick`), as `README.md:820-833` says.

## The whole checks

`devenv shell -- sluice exec main -- moon run :#check-static :#check-fast`,
run once on the branch as it stood: exit 0, 41 tasks completed (21 from
the cache), in 1m 37s.

- `boomdrive`: format, lint (clippy -D warnings), type check, tests: 862
  run, 862 passed.
- `boomdrive-control`: format, lint, type check, tests: 48 passed.
- `boomdrive-crew`: format, lint, type check, tests: 190 passed.
- `boomdrive-hosted`: format, lint, type check, tests: 234 passed.
- `nix`: format, lint, type check, Mac scripts (`mac-sh`), tests: each
  passed, each from moon's cache at its inputs' hash.
- `root`: format, toolchain, specs (31 passed, 0 failed), changes
  (1 open, valid under `--strict` and archiving cleanly), commits
  (no errors in 25), releases, install (70 cases, each passed),
  versions, workflow: each passed.
- `site`: check, build, tests, workflow: each passed.
- `site-address`: format, lint, type check, tests: each passed.
- `models`: type check: passed.

moon warned that it could not write `.moon/cache/outputs` or the shared
blob cache from sluice's sandbox. That is the cache's store alone: no
task failed for it.

## OpenSpec

- `openspec instructions apply --change the-set-runs-flume-host-and-no-runner --json`:
  state `all_done`, 14 of 14 tasks done.
- `openspec validate the-set-runs-flume-host-and-no-runner --strict`:
  `Change 'the-set-runs-flume-host-and-no-runner' is valid`.
- Every REMOVED and RENAMED header of the six deltas matches its main
  spec's header exactly, once, so the archive can apply them.

## Tasks

Each task's check passes in the run above. Beyond it:

- 6.2: `devenv shell -- release-preview` prints the three `Host-move:`
  lines of `4ba5f330` under `Moving a host`, and its tools table names
  no crew, companion or portless.
- What no task changes: against `e897144d`, the branch changes no file
  under `openspec/specs`, `protocol/` or `site/`, and of the crates only
  `crates/boomdrive/moon.yml` and `crates/boomdrive/tests/module_files.rs`,
  which goes.

## The specs

### service-modules

| Requirement | Met by |
|---|---|
| The modules run no runner | `darwin.nix`, `nixos.nix` "The set's switch alone", "An option of the runner's" |
| The modules install nothing of crew's | `apps.nix` "Every switch on", "A companion's switch" for `pendingyou` and `portless` |
| On NixOS the set's user lingers with the set's switch | `nixos.nix` "The set's user lingers", "No lingering without the set's switch" |
| The service manager ticks each inbox millpond's configuration names | `millpond.nix` "The tick on nix-darwin", "The tick on NixOS", "No inbox, no tick" |
| A tick refused stops no other tick | `millpond-tick.sh` "The first inbox's tick refused", "Every tick held" |
| The launcher is the set's own | `apps.nix` "The set's launcher", "A host's own entries" |
| Each tool's package is the set's unless the host gives one of its own | `tools.nix` "The set's packages", "No sluice of the set's"; **"A host's own Flume": no case (finding 2)** |
| The modules link the set's herdr plugins by herdr's own command | `apps.nix` "The plugins linked on nix-darwin", "… on NixOS", "No herdr of the set's", "herdr turned off"; `activate.sh` "Each plugin linked" |
| No step signs without flume host's agent | `darwin.nix` "No signing without Flume" |
| The README says flume host's grant is asked once | `README.md:726-738`, read |
| The plugins installed are those of the tools the set installs | `sessions.nix` "Every plugin with the set's switch", "A tool turned off" |
| The Claude Code step never names boom's plugin | `sessions.nix` "boom turned on with the set's switch" |
| The twelve RENAMED requirements | their cases in `tools.nix`, `apps.nix`, `sessions.nix`, `flume-host.nix`, `caches.nix`, `darwin.nix`, `millpond.nix`, `claude-code.nix`, `collector.nix` and `activate.sh` |
| The 25 MODIFIED requirements | each scenario's case of the same name in `tools.nix`, `darwin.nix`, `nixos.nix`, `apps.nix`, `claude-code.nix`, `collector.nix`, `sessions.nix`, `millpond.nix`, `flume-host.nix`, `caches.nix` and `activate.sh`; the README's words, `README.md:762-868`, `951-994`, read |
| The 74 REMOVED requirements | each one's option, file, step, job and case is gone from `nix/`, `flake.nix`, `flake.lock`, `install.sh` and the README's **Installing with nix**; what stays is a keep the design names: the uninstall of an earlier release's runner and crew, the identity `Boomdrive runner`, the runner's old copy, the runner's own configuration in the README, and `nix/tests/files/setup.toml` |

### family-packages

| Requirement | Met by |
|---|---|
| The flake gives the family's host tools as packages | `typecheck.nix` "Every system's packages" (18 names, `default` flume), "No tool of the host's own"; `packages.nix` "Nothing of crew's" |
| The set's herdr plugins are one package a profile holds | `packages.nix` "The plugins in one package" (version from `Cargo.toml`) |
| The set's marketplace lists every Claude Code plugin a tool of the set ships but boom's | `plugins.nix` "The marketplace's plugins", "No link into the store" |
| Each tool's Claude Code plugins are of its tool's pin | `plugins.nix` |
| Each tool's Claude Code plugins say its tool's version | `plugins.nix` (each scenario's test half) |
| The flake gives each tool's version and least version | `versions.nix` "Every system's versions", "The runner and the plugins are not tools of the versions" |
| Each tool's least version is a version no newer than the set's | `versions.nix`, its five cases |
| The flake and its lock name each tool of the set by its release tag | `tags.nix`; `packages.nix` "No input of crew's" and the `main` cases |
| Each package is made from this tree, its tool's own flake at its release tag, or the flake's nixpkgs | `packages.nix`, each tool's case and "The runner from this tree" |
| The nine REMOVED requirements | the companions' and portless's recipes and inputs are gone from `nix/packages`, `flake.nix` and `flake.lock` |

### binary-cache

| Requirement | Met by |
|---|---|
| The workflow builds and pushes every package of every system | `workflow.nix` (all 17, the runner among them; a package that does not build; no branch's push) |
| The set's launcher is the flake's own | `apps.nix` "The set's launcher", `cache.nix` "A host's own nixpkgs", `way-in.nix`; **its own case, `cache.nix` "The set's launcher", never runs (finding 1)** |
| A host's launcher is the flake's own by its override (REMOVED) | gone |

### way-in

| Requirement | Met by |
|---|---|
| The flake gives a shell that starts herdr | `way-in.nix` "Every system's shell" (the seven tools, no runner); `way-in.sh` "Entering the shell", "A command through the shell", "Inside herdr already" |

### install

| Requirement | Met by |
|---|---|
| The install stops where Nix or another release gives the set | `check-install.sh` "Nix sets up the set", "Another release's set in the profile", "This release's set in the profile" |
| The install adds the set at its tag | "The set added" (one `nix profile add`, the exact line), "No runner and no crew" |
| The install attaches the host by the attach command alone | "An attach command", "A refused attach", "No attach command" |
| The uninstall takes out only the elements that the install adds | "The set beside the person's own packages", "This release's set", "A git the install did not add", "A remove that fails", and setup's agents booted out |
| The two REMOVED requirements | `install.sh` reads no runner's file or `boomdrive --version`, and adds no `boomdrive` or `crew` |

### booted-system

| Requirement | Met by |
|---|---|
| The boot's machine is a box that takes no work | `tests/boot.nix` "The boot's system" |
| Each tool of the set answers in the booted system | `tests/boot.nix` "Each tool's answer", "Every tool installed answers", millpond's revision |
| The boot passes only once its place's stage ends delivered at its first start | `tests/boot.nix` "Delivered at its first start", "A boot that fails names the stage" |
| The booted system's user lingers and the set's units start from boot | `tests/boot.nix` "The set's units from boot", "The set's units stay up" (`NRestarts=0` for both), "No runner's unit" |
| The REMOVED requirement | the boot names no `boomdrive.service` |

## Notes

None of these stops the change, and none is asked of the code stage.
Each is a case that checks less than its scenario says, or a word left
from the runner.

- On nix-darwin, "The tools' activation is their own" and "The tools'
  telemetry is their own" compare `postActivation` alone, and the
  signing step is in `extraActivation`.
- millpond on NixOS: "The set's millpond" with no millpond option, the
  first half of "millpond without the runner", and the set's user in
  its link are checked on nix-darwin alone.
- "Nothing turned on" and "Only the tools turned on" hold the profile
  against a list of the set's packages that leaves out millpond, the
  herdr plugins and the Claude Code plugins.
- The marketplace build's refusal of a plugin whose version differs,
  and its pass for worktrunk's, are in `claude-plugins.nix:86-94` and
  asserted by no case.
- `flume-host.nix:43` looks for `settle --every`, not any `flume settle`.
- Case names, failure messages and comments still say "the runner"
  where they mean the set's switch, as the deltas' scenario titles do:
  `nix/packages/launcher.sh:13`, `herdr-plugin.nix:5`,
  `claude-plugins.nix:16-17`, and `way-in.nix:184` says "thirteen
  tools" for seven.
- The README's "Setting up a drive on a Mac Nix does not manage"
  (`README.md:1179` on) describes `boomdrive setup` on a Mac whose
  programs come from `nix profile add`, where the install no longer
  adds the runner.
  It is the setup spec's, which this change leaves as it is.

## Outcome

The whole checks pass and OpenSpec's checks pass, but the work falls
short on findings 1 to 3. The change is not archived.
