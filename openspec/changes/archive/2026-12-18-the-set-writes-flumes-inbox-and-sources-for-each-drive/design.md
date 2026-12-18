# Design

## Context

See proposal.md, "Why". The design rests on these accepted claims:

- The follow: `a-drive-follows-releases-by-one-choice-and-one-yes@46f567924b04`, step 3: the host that runs the drive's sources records new settings with a source that names the follow.
- The set's settings of other tools: `the-module-gives-each-tool-the-settings-the-set-knows@8f6d61e4e2d7`, `a-tools-file-is-written-only-by-its-own-module-by-hand-or-by-a-local-layer@92f06dd1247d`, `each-tool-of-the-set-has-a-switch-of-its-own@4d7439809be2`, `the-service-manager-ticks-millpond@86b51d9868a6` and `flume-hosts-service-path-ends-with-the-users-local-bin@f6dd9aae30fd`.
- Versions: `a-tool-reads-its-version-from-the-package-that-installed-it@d44b4debc5ef`, `the-flakes-set-is-each-tool-at-a-release-tag@a631c6c0bcf3`, `the-set-gives-flume-its-versions-in-host-set@b6c5094d7707`, `each-release-names-each-tools-version-range@d6e9b494e965`, `plugins-come-from-the-tools-flake@78305fd0bae0` and `an-upgrade-of-flume-or-sluice-starts-with-no-state@7b54881d4001`.
- The signed copy: `on-macos-flume-hosts-service-runs-a-signed-copy@3cb4b17f40f2`.
- The boot: `the-boot-starts-a-place-before-a-set-reaches-a-box@1206cffdf550`.
- One owner: `a-rule-two-tools-apply-has-one-owner@9141538ac2c2`.
- The cloud: `a-host-takes-a-release-only-once-its-cloud-speaks-its-versions@7fc1f50ecc16`.

flume proposed `a-hosts-configuration-names-the-drives-whose-sources-it-runs`, binding flume and boomdrive: the set writes `[host] inbox` and `[host] sources` through flume's own settings, as it writes `[set]`. It is not accepted, so it binds nothing yet. This design follows it as it stands.

What the tree and the tools have today:

- The set pins flume `v0.55.0`. flume `v0.57.0` (`dc46c7956`) adds `[host] inbox` and `[host] sources` to the managed layer and to `services.flume.settings.host`, each `null` unless set and left out of the file where `null`. flume `v0.57.1` (`adb541309`) is its newest release, a fix over `v0.57.0`. The two keys refuse a configuration where `sources` names a drive and `inbox` is unset.
- flume's profile `millpond` runs `millpond settings` and `millpond status` from flume host's `PATH`, and records the source `headwater-follows`. The set's millpond `v0.2.0` records settings that name any adapter. flume's modules put `/run/current-system/sw/bin` on flume host's `PATH`, and the set installs millpond in the system profile.
- From `v0.56.0`, flume's package names no version and gives `withVersion "<x.y.z>"`: the same files copied, with `bin/flume.version` beside the binary. It compiles nothing. flume reads its version from `flume.version` beside its executable, resolved through every link, and a flume with none counts older than every version. `flume --version` prints `flume revision <rev>, built by <build>`. flume host answers each hello with `{"version", "revision", "build", "protocol", "pid", "since"}`, its version empty where its package wrote none. The protocol stays 4.
- flume's `plugins/claude/.claude-plugin/plugin.json` names no version. `plugins/herdr/herdr-plugin.toml` says `version = "unversioned"`, which no check of the set reads.
- flume's `devenv.lock` at `v0.57.1` locks Rex at `https://pkgs.superlogical.com/rex/nix/stable/1.0.1.tar.gz`. herdr stays `0.9.5`.
- flume's timber channels hold nothing today, so the set's rule of taking only a tool's stable (`each-tool-offers-only-schema-versions-the-cloud-speaks@b23fcb837246`, `each-pin-on-main-is-on-its-dependency-channel@cb304620d069`) has no channel to read for this pin (the planner, 2026-12-18).
- flume `v0.56.0` writes version 5 of its store. boomdrive-cloud's main speaks it since `6f9a0aaa0`. No release from `v0.55.0` to `v0.57.1` names a step a host takes by hand, and none changes what flume's kept state means.
- The runner gates each launch on the least Flume, `0.46.0`, by the first line of `flume --version` (`crates/boomdrive/src/flume.rs` `runs_with`, read by `carry::Least`). It already says its hello to flume host on each status ask and subscription, and reads only `protocol` from the answer.

## Goals / Non-Goals

**Goals:**

- Each host that ticks a drive's millpond, and runs Flume, names the drive in Flume's `[host] sources`, with `[host] inbox = "millpond"`, so flume host records the drive's standing follows as its `headwater-follows` source.
- The set takes flume `v0.57.1` whole: its version file beside every flume the set installs, the signed copy among them, its plugins, its Rex, its range, the boot and the runner.

**Non-Goals:**

- headwater's reading of the source `headwater-follows`. It is headwater's change. Until its plugin declares the adapter, millpond's status names the source as one no declaration declares, and the drive's other sources run as before.
- A version file beside the other tools the set installs. sluice, timber, boom and Rollway each take `withVersion` or its like in the change that moves its pin to a release that needs it.
- The runner's hello to its control plane. It keeps sending the first line of each tool's `--version`, as the tool printed it.
- A setting of the set's own for the drives whose sources a host runs.

## Decisions

### 1. This change carries the set's move to flume v0.57.1

The set needs flume `v0.57.0` for the two keys, and the move is no plain pin move. The planner ruled on 2026-12-18 that this change carries it in its own tasks: the plan holds no other unit for it, and the person wants one piece of work to clear its own blockers. Its tasks come before the keys, so they leave a tree that passes on flume `v0.57.1` with no key given.

- Not taken: a unit of its own that lands before this one, as `fix/main--the-set-takes-flume-v0-55-0` did.
- Not taken: `v0.57.0`. The planner named it as flume's newest release, but `v0.57.1` (`adb541309`) is tagged after it, a fix that changes nothing the set reads, so the set takes the newest.

### 2. The set's `flume` is Flume's own package by `withVersion`, in the flake

`packagesOf` in `flake.nix` gives `flume` as `inputs.flume.packages.<system>.flume.withVersion v`, `v` the tag `nix/pinned-tag.nix` reads for `flume` in `./flake.lock` without its `v`, as `rollway-boomdrive-plugin` reads Rollway's. So every installer of the set's flume writes its version: the modules by `services.flume.package`, the install's Nix profile, the shell, and crew's flake, which takes the set's packages.

`herdr-plugin.nix` reads `pname`, `version`, `src` and `meta.homepage` of its tool. The `withVersion` package gives each, so Flume's herdr plugin is unchanged in what it holds.

- Not taken: `withVersion` in the modules alone. The install's profile, the shell and crew's flake would install a flume with no version, which counts older than every version.
- Not taken: the version written by the modules. A package's files are the store's, and only the package names its version.

### 3. The signed copy keeps `flume.version` beside it

`activate.sh sign` takes the same arguments. It reads `flume.version` beside the program it is given and keeps `<folder>/flume.version` the same bytes, written to `flume.version.new` and put in place by a rename after the copy and before `flume.source`. The same build signs nothing and changes no file where the version file already matches; where it is missing or differs, the step writes it alone and says one line. Where the program has no version file beside it, the step removes the folder's. A version file that cannot be put in place leaves `flume.source` unwritten, so the agent runs the package's own flume, which reads its own.

flume reads `flume.version` in the folder of its executable resolved through every link. The signed copy is a file, not a link, in `/Library/Application Support/Boomdrive`, so the file there is the one it reads.

- Not taken: a link from the folder to the package's `bin/flume.version`. The copy outlives the package's store path until the next activation, and the link would point into a path the store may collect.

### 4. The marketplace lists Flume's plugin at the set's Flume's version

`claude-plugins.nix` marks Flume's plugin `named = false`, as worktrunk's, so the marketplace's entry gives its version and the build fails only where the manifest says another. `nix/tests/plugins.nix` marks it the same.

### 5. Rex moves with Flume's pin, and each range moves with its tag

`flake.nix` names Rex by the URL Flume's `devenv.lock` holds at `v0.57.1`, and the lock locks it at Flume's URL and hash, as the case *Rex is Flume's* holds. `nix/tool-requirements.nix` gives flume `>=0.57.0, <0.58.0`, since the set relies on the two keys `v0.57.0` adds, and Rex `>=1.0.1, <2.0.0`, from the release Flume's Rex profile was checked against to below the next major.

### 6. The boot reads flume's revision, and builds the stand-in from Flume's own package

`nix/boot.nix` takes flume's answer as its package's `src.rev`, as it takes millpond's, timber's and Rollway's, since flume's `--version` names its revision and its build. `flake.nix` gives `nix/boot.nix` Flume's own `aarch64-linux` package beside the set, and `nix/boot-stand-in.nix` builds the stand-in from it, since the `withVersion` package copies files and compiles nothing. The stand-in names no version.

### 7. The runner reads the least Flume from flume host's hello

`crates/boomdrive/src/flume_host.rs` reads `version` from flume host's answer to its hello beside `protocol`. Each pass reads it once, through the runner's seam to Flume, so a test's fake gives it, and `carry::Least` judges it against `flume::LEAST`: older, or empty, launches nothing and is said once; no flume host answering judges nothing, and a launch is tried as before. `flume --version` stays the hello's line to the control plane.

flume gates on sluice the same way: a sluice host whose hello names a release before the least, or none, is refused. flume's own code reads flume's version file and answers it in the hello, so the runner keeps no reading of the file of its own (`a-rule-two-tools-apply-has-one-owner@9141538ac2c2`).

- Not taken: the runner reads `flume.version` beside the flume it runs. Two tools would read one file by two codes.
- Not taken: the runner drops the least. A host whose flume host is older than `0.46.0` would number no end, and the runner would confirm out of order.
- Not taken: the first line of `flume --version` kept, with a line that names no version taken as new enough. A build in a place's worktree names no version either, and counts older than every version.

### 8. millpond's module gives Flume's `[host] inbox` and `[host] sources`

`nix/modules/millpond.nix` owns `drives`, so it gives the two keys. Where `services.flume.enable` is on and `services.boomdrive.millpond.file` is not `null`, millpond on with a package and a drive named, it sets `services.flume.settings.host.inbox = lib.mkDefault "millpond"` and `services.flume.settings.host.sources = lib.mkDefault drives`. It writes no file of Flume's: Flume's module writes the managed layer (`a-tools-file-is-written-only-by-its-own-module-by-hand-or-by-a-local-layer@92f06dd1247d`).

A host that ticks a drive runs that drive's sources whose host is this one, so the drives it ticks are the drives whose follows it records. Each key is a default, and a host's own value wins whole, as a host's own drive variables do: where two hosts tick one drive, the configurer names it on one host and gives the other host's `sources` without it.

- Not taken: the modules' normal priority, as `[set]` takes it. A host could not leave a drive it ticks to another host, and two hosts would record one drive's settings.
- Not taken: an option of the set's own, such as `services.boomdrive.millpond.sources`. It would be a second list to keep in step with Flume's, which is already the one place a host names it.

### 9. No claim is proposed

Each decision applies an accepted claim, or the proposed `a-hosts-configuration-names-the-drives-whose-sources-it-runs`, to what this change builds. None guides other work beyond it, so each stays in this change.

## Risks / Trade-offs

- [The cloud a host syncs with runs a commit before `6f9a0aaa0`] → flume refuses no event, but the cloud would refuse version 5's. The landing waits until production speaks it (`a-host-takes-a-release-only-once-its-cloud-speaks-its-versions@7fc1f50ecc16`). ops checks it at the landing.
- [A host that runs crew takes the set's release before the runner reads flume host's version] → Both come in one release of the flake: crew's flake takes the runner and the set's flume from one tag.
- [An older flume host still runs when the new set is switched in] → A newer client has an older resident start again as the newer one. Until it does, the runner reads the older flume host's version, which `0.55.0` names, and launches.
- [headwater declares no `headwater-follows` yet] → millpond's status names the source, and the drive's other sources run as before. The proof on deneb reads the settings, which hold the source either way.
- [Two hosts tick one drive and neither names its own `sources`] → Each records where its read differs, and the newest stands, as flume's design says. The configurer names the drive on one host.

## Migration Plan

No step is taken by hand. The switch that takes the release writes the two keys where the host ticks a drive, writes `flume.version` beside the signed copy, and has flume host start again as `v0.57.1`. At its next connection, flume host records each standing follow of each drive the host names. To roll back, a host takes the release before, whose flume reads neither key; the source stays in the drive's settings as recorded, and a person removes it with `millpond settings --set`.
