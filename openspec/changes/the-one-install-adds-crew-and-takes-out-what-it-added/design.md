# Design

## Context

The accepted decision `the-one-install-is-a-script-that-adds-the-set-from-the-flake@fa00a7d45d77` binds this change, its points 3, 6 and 8 above all. `install.sh` at main does the rest of it: it runs on macOS on Apple silicon alone, asks before it installs Nix or sets Nix to use the family's cache, runs Nix's installer only at its pinned digest, and adds the set at its release's tag with one `nix profile add` (see proposal.md, Why, for what it does otherwise).

The facts the design stands on:

- A host attaches by `flume host attach --cloud <address> <code>`, the command the cloud's first-run page shows (`a-host-has-no-runner`; `boomdrive-is-the-familys-distribution`). The code lapses in minutes, and one attach spends it. flume checks the host before it sends the code (`an-enrollment-checks-the-host-before-it-sends-the-token`). It exits 0 when it attached the host, 1 when it was refused, and 2 for a usage error (`flume-host-attach-takes-json-and-exits-0-1-or-2`). flume has the command from v0.39.0, and the set's least Flume is 0.41.0 (`nix/least-versions.nix`).
- The flake gives `crew` for `aarch64-darwin`, crew's own package at the tag the lock names (`the-flakes-set-is-each-tool-at-a-release-tag`).
- `boomdrive setup` writes and loads two launchd agents of the login: the runner's, `io.github.agentplot.boomdrive`, and sluice's daemon's, `io.github.agentplot.sluice`, each a plist in `~/Library/LaunchAgents` named by its label. nix-darwin's agents of the set are under `org.nixos.*`, in `/Library/LaunchAgents`.
- `nix profile list --json`, at manifest version 3 (Nix 2.20 and later; the install's Nix is 2.36.0), gives each element by its name, with `originalUrl`, `attrPath` and the locked `url`. A package that the install adds by `nixpkgs#git` with `--inputs-from <the set's flake>` is recorded with `originalUrl` `flake:nixpkgs`, and a `url` that names the nixpkgs revision that the set's flake locks. A run on a scratch profile showed this.
- `root:install` (`check-install.sh`) runs each scenario of the install spec on a scratch home, with stubs of the programs the install runs, under the shell's `sh` and macOS's `/bin/sh` (`the-gate-reads-each-mac-script-with-macos-bin-sh`).

## Goals / Non-Goals

**Goals:**

- The install's three parts that differ from the decision do what it says, and `root:install` proves each scenario.
- The uninstall can tell what the install added from what the person added, from the profile alone, with no record of its own.

**Non-Goals:**

- `boomdrive enroll`, the runner's protocol and the hosted control plane: the runner keeps them as they are. The install no longer runs them.
- The cloud's page, which shows `flume host attach`, and what it shows for a host with no set.
- An uninstall on Linux, where the NixOS module installs the set (the decision's point 7).
- The quick start's Mac step, which adds the set from the flake with no tag by its own `nix profile add`.

## Decisions

### Decision 1: the set the install adds holds crew

The one `nix profile add` gains `$flake#crew`, beside `boomdrive`, `flume`, `sluice`, `herdr`, `herdr-plugins` and `nixpkgs#git` (point 3). The line that says what the install adds names crew. A store path from the family's cache is no release, so the check of a release's provenance does not apply to it (`an-install-runs-a-release-only-once-its-provenance-is-verified`; `the-set-reaches-a-host-from-the-familys-cache`).

`each-tool-of-the-set-has-a-switch-of-its-own` holds for the modules, where a host's configuration installs a tool. The install is no host configuration: the decision names what it adds.

### Decision 2: the attach command is `--cloud` and `--code`

The install takes `--cloud <address>` and `--code <code>`, together or not at all. Given both, once the set is on, it runs `exec "$bin/flume" host attach --cloud "$cloud" "$code"`, where `$bin` is the folder of the `boomdrive` it added or found at the release's version. So the attach is the set's flume, never another flume earlier on the `PATH`, and the install's exit is the attach's. Given neither, its last line names `flume host attach --cloud <address> <code>` for the cloud and `boomdrive setup` for a drive of crew's (point 6).

`--cloud` is flume's own word for the address (`names-use-the-domains-terms`). The code is a named flag, so the install checks every value of its command line before it runs anything, as now.

The code is in the arguments of `flume host attach`, as flume takes it and as the page shows it. No other program that the install runs has it. Each stop before the attach says that the code is not spent, as the stops said of the token.

Where the runner's file links into the Nix store, the install stops as now, and names `flume host attach --cloud <address> <code>` alone, since the host's own set holds flume. Where `boomdrive` on the `PATH` is of another version, the stop names `install.sh --uninstall` too, since the uninstall takes out the set that an earlier release's install added (Decision 3).

Options not taken:

- **The console's form, `--cloud <address> <code>`, with the code a word of its own.** The install's command line would mix a positional word with its flags, and a stray word would be read as a code.
- **The whole attach line after `--`.** The install would run any command line that it was given.

### Decision 3: the uninstall knows the install's elements by their source

`install.sh --uninstall` reads `nix profile list --json` and takes an element as the install's where:

- its `originalUrl` is `github:boomdrivedev/boomdrive/v<version>`, of any release, and its `attrPath` is `packages.aarch64-darwin.<p>`, `<p>` one of `boomdrive`, `crew`, `flume`, `sluice`, `herdr` and `herdr-plugins`; or
- its `originalUrl` is `flake:nixpkgs`, its `attrPath` is `legacyPackages.aarch64-darwin.git`, and the revision in its `url` is the nixpkgs revision that the flake of a set's element locks: `nix eval --raw --expr '(builtins.getFlake "<that element's url>").inputs.nixpkgs.rev'`, pure, since the URL is locked.

Any release, because an earlier release's install added the set at its own tag, and this one is what takes it out (point 8). The quick start's step adds the set from the flake with no tag, so the uninstall leaves its elements as they are.

The JSON is read by one `nix eval` of an expression in `install.sh`, which prints one line for each element: its name, `originalUrl`, `attrPath` and `url`, separated by tabs. The choice of the elements is `sh` over those lines, so `root:install` proves it with a stub's answers. Nix is the one reader of JSON that every Mac the uninstall serves has: jq is not on every Mac, and the text form of `nix profile list` has no fixed layout.

Where a set's element is in the profile but its flake cannot be read, the uninstall keeps git and says so. Where no set's element is in the profile, it keeps git. Where no `nix` is on the `PATH` or in Nix's default profile, it finds no element. Where `nix profile list` or the `nix eval` fails, it stops with exit 1 and changes nothing.

It removes the elements by their names with one `nix profile remove`.

Options not taken:

- **A record that the install writes of what it added.** It would be a file of the install's own beside the profile, which says the same, and an earlier release's install wrote none.
- **The elements by their names alone.** It would take out a `git` or a `crew` that the person added from another source.

### Decision 4: the uninstall boots out each agent that setup loaded

For each of setup's two labels, where `~/Library/LaunchAgents/<label>.plist` is a file and no link, the uninstall runs `launchctl print gui/<uid>/<label>`, `<uid>` from `id -u`. Where the agent is loaded, it runs `launchctl bootout gui/<uid>/<label>`. Then it removes the plist. It does this for both agents before it removes any element. A plist that is a link, and every other label, stays.

Point 8 says "its launch agent". When it was accepted, setup loaded the runner's agent alone. Setup now also loads sluice's daemon's, which runs `sluice daemon` from the profile with `KeepAlive`. An agent left loaded after its program leaves the profile fails, and launchd starts it again each 30 seconds. So the uninstall takes both of setup's agents out, as the decision means, and both go before the programs they run.

The uninstall ends each agent by launchd's name for the job, never by a pattern over the host's processes (`an-agent-ends-only-the-processes-it-started`). Where a boot-out fails, it stops with exit 1, keeps that plist, and removes no element.

### Decision 5: the uninstall asks as the install asks

The uninstall finds every element and agent first. Where it finds none, it says that nothing is to take out, and exits 0. Otherwise it names each element, with its name and its source, and each agent, with its label and plist. Then it asks with the install's own `ask`: `--yes`, or a yes on the terminal that is its standard input. A no stops it with exit 2, naming `--yes`, and nothing changes.

Once done, it says that it kept Nix, the cache's lines in Nix's configuration, each tool's data and settings, and the person's repositories. It runs no `sudo` and no `curl`, and writes no file.

The system check runs after the flags, with `--uninstall` or without. The check of the runner's file and of `boomdrive` on the `PATH` is the install's alone: the uninstall takes out the set that an install added, whatever else gives a runner.

### Decision 6: the install's command line is one table of cases

`wrong-input-is-one-table-of-cases-for-each-input` holds for the install's command line, which this change rewrites. Each kind of refusal is one case in `install-cases/usage/`, five in all:

- a flag that is not the install's;
- a flag with no value;
- a flag given twice;
- one of `--cloud` and `--code` alone;
- `--uninstall` with the attach command.

Each case is one file. Its first line is the flags, as `sh` words. The rest of the file is the install's answer, as it gives it: the line `exit <code>`, then the words that it writes. `root:install` runs each case under each shell, then compares the answer with the rest of the file, and checks that the install ran no program. A case whose answer differs fails, naming its file and showing both answers. The files are excluded from `treefmt.nix`, because no formatter may change an answer's bytes (`each-tracked-file-has-a-formatter`). `root:install`'s inputs name the folder.

The profiles that the uninstall's cases read are files too, in `install-cases/profiles/`, each the JSON that `nix profile list --json` gives. jsonfmt formats them as the tree's own JSON, and the nix stub gives one of them for each case.

The other scenarios stay as `check-install.sh` runs them now, one line for each, pass or fail. Each is an answer of the install, not a refusal of its command line.

### Decision 7: the stubs

`check-install.sh` gains stubs of `flume`, `launchctl` and `id`, each of which logs its arguments. `flume` exits with the case's exit. `launchctl print` finds the labels that the case loads, and `launchctl bootout` exits with the case's exit. `id -u` gives one number. The `nix` stub gains `profile list --json`, which gives the case's profile, and `profile remove`, which logs the names and exits with the case's exit. Its `eval` of `getFlake` gives the case's nixpkgs revision. Its other `eval`, the profile's lines, runs the real `nix` that the shell has, which reads the JSON and fetches nothing. `check-install.sh` finds that `nix` before it narrows the `PATH`.

The `boomdrive` stub no longer reads a token. The check that the token reached `boomdrive enroll` alone becomes a check that `flume host attach --cloud <address> <code>` is the last line of the log, and that no line before it holds the code.

### Decision 8: the words

README's install section and `CLAUDE.md`'s sentence on the install say what the install adds, crew among it, that it runs `flume host attach` from its flags or names `boomdrive setup`, and what `--uninstall` takes out and keeps. `install.sh`'s and `check-install.sh`'s comments cite claims by their names, not records or rules by number.

## Risks / Trade-offs

- [A person's own `nixpkgs#git` at the very revision that the set's flake locks would read as the install's] → The uninstall names each element before it asks, so the person sees git in the list and can answer no.
- [A Nix older than 2.20 gives a profile whose manifest is not version 3] → The `nix eval` fails on it, and the uninstall stops with exit 1 and changes nothing. The install's own Nix is 2.36.0.
- [The code is in a process's arguments while the attach runs] → It is flume's own form, which the page shows. The code lapses in minutes, and one attach spends it.
- [A `crew` of the person's own in the profile makes `nix profile add` fail on a file that two packages hold] → The install stops with exit 1, as it does for each package of the set now, and adds nothing.

## Migration Plan

A host that an earlier release's install set up keeps running as it is. To take this release, the person runs this release's `install.sh --uninstall`, which takes out that set, then the install. The install's stop for another runner on the `PATH` names that step. No kept file changes, so the release names no host's move (`a-release-that-changes-a-kept-field-names-the-hosts-move-in-its-notes`).
