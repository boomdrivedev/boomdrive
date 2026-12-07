# Verify: the-set-runs-flume-host-and-no-runner

The work on `change/the-set-runs-flume-host-and-no-runner` at `1603375b`,
cut from `bolt/boomdrives-set-leaves-crew-to-crews-flake` (`e897144d`),
holds. The whole checks pass. OpenSpec finds every task done and the
change valid under `--strict`. Every requirement and scenario of the six
delta specs is met by the code, and each scenario has a case that runs
and proves it. The change is archived.

## The whole checks

`devenv shell -- sluice exec main -- moon run :#check-static :#check-fast`,
run once on the branch as it stood: exit 0, 41 tasks completed (33 from
the cache), in 12s.

- `boomdrive`: format, lint (clippy -D warnings), type check, tests: 862
  run, 862 passed.
- `boomdrive-control`: format, lint, type check, tests: 48 passed.
- `boomdrive-crew`: format, lint, type check, tests: 190 passed.
- `boomdrive-hosted`: format, lint, type check, tests: 234 passed.
- `nix`: format, lint, type check ("every case holds"), Mac scripts
  (`mac-sh`, the 5 scripts a Mac runs by its `/bin/sh`), tests ("every
  case holds", replayed from moon's cache at its inputs' hash
  `0a4ba53b`, which covers every file under `nix/tests`).
- `root`: format (767 files, 0 changed), toolchain, specs (31 passed,
  0 failed), changes (1 open, valid under `--strict` and archiving
  cleanly), commits (no errors in 30), releases, install, versions,
  workflow: each passed.
- `site`: check, build, tests, workflow: each passed.
- `site-address`: format, lint, type check, tests (32 passed): each
  passed.
- `models`: type check: passed.

moon warned that it could not write `.moon/cache/outputs` or the shared
blob cache from sluice's sandbox. That is the cache's store alone: no
task failed for it.

## OpenSpec

- `openspec instructions apply --change the-set-runs-flume-host-and-no-runner --json`:
  state `all_done`, 17 of 17 tasks done.
- `openspec validate the-set-runs-flume-host-and-no-runner --strict`:
  `Change 'the-set-runs-flume-host-and-no-runner' is valid`.
- `root:changes` finds the change archiving cleanly to specs that pass.

## Tasks

Each task's check passes in the run above. Beyond it:

- 2.5: `nix/tests/default.nix` merges the files of one list and holds
  `Each case is named once`, which holds: no case of one file hides
  another's. `cache.nix`'s launcher case is `The launcher with a host's
  own nixpkgs`, and `apps.nix`'s is `No app without the runner`. The
  files the list leaves out, `tags.nix` and `git-crates.nix`, are
  helpers that `packages.nix` and `typecheck.nix` import, with no cases
  of their own.
- 2.6: `tools.nix` holds `A host's own Flume package` on each platform,
  named apart from `apps.nix`'s `A host's own Flume`.
- 6.2: `devenv shell -- release-preview` prints the three `Host-move:`
  lines of `4ba5f330` under `Moving a host`.
- 6.3: the README's **Running on a host** (`README.md:325-332`) says the
  set's modules write no file of the runner's and no `inboxes`, install
  millpond with the set's switch, write millpond's own configuration
  from `services.boomdrive.millpond.settings`, and that the service
  manager ticks each inbox in `boomdrive-millpond-tick`.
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
| Each tool's package is the set's unless the host gives one of its own | `tools.nix` "The set's packages", "A host's own Flume package" (the profile holds the host's Flume and not the set's, and Flume's activation links the same file), "No sluice of the set's" |
| The modules link the set's herdr plugins by herdr's own command | `apps.nix` "The plugins linked on nix-darwin", "… on NixOS", "No herdr of the set's", "herdr turned off"; `activate.sh` "Each plugin linked" |
| No step signs without flume host's agent | `darwin.nix` "No signing without Flume" |
| The README says flume host's grant is asked once | `README.md:729-741`, read |
| The plugins installed are those of the tools the set installs | `sessions.nix` "Every plugin with the set's switch", "A tool turned off" |
| The Claude Code step never names boom's plugin | `sessions.nix` "boom turned on with the set's switch" |
| The twelve RENAMED requirements | their cases in `tools.nix`, `apps.nix`, `sessions.nix`, `flume-host.nix`, `caches.nix`, `darwin.nix`, `millpond.nix`, `claude-code.nix`, `collector.nix` and `activate.sh` |
| The 25 MODIFIED requirements | each scenario's case of the same name, and the apps' "Not without the runner" by `apps.nix` "No app without the runner", in `tools.nix`, `darwin.nix`, `nixos.nix`, `apps.nix`, `claude-code.nix`, `collector.nix`, `sessions.nix`, `millpond.nix`, `flume-host.nix`, `caches.nix` and `activate.sh`; the README's words, `README.md:765-871`, `954-997`, read |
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
| The set's launcher is the flake's own | `cache.nix` "The launcher with a host's own nixpkgs" (with the host's overlay, the flake's own `boomdrive-launcher`, `drives == [ ]`, and on nix-darwin its menu the flake's own), "A host's own nixpkgs"; `apps.nix` "The set's launcher"; `way-in.nix` |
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
  (`README.md:1180` on) describes `boomdrive setup` on a Mac whose
  programs come from `nix profile add`, where the install no longer
  adds the runner.
  It is the setup spec's, which this change leaves as it is.

## Outcome

The whole checks pass, OpenSpec's checks pass, and the work meets every
requirement and scenario of the change's specs. The change is archived
with `openspec archive the-set-runs-flume-host-and-no-runner --yes`.
