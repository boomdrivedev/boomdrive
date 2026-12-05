# Design

## Context

See proposal.md, Why. The boot is `nix/boot.nix`: a NixOS test of one machine, `box`, with the Boomdrive module on for `alice` and crew's module on for `host-a`, which the flake gives as `checks.aarch64-linux.boot` and the workflow `cache`'s job `boot (aarch64-linux)` builds at each release, its guest emulated by QEMU on GitHub's arm runner. Its script waits for the runner's unit from boot, runs each tool's answer as `alice` by `su -l alice -c`, and finds the runner's unit still up. `nix/tests/boot.nix` holds the booted-system spec over the boot's definition and its script's text, evaluated offline in the gate's sandbox, building nothing.

What the box already runs, with the runner on: Flume's module, `services.flume.user = "alice"`, with its resident `flume-host.service` in alice's manager; herdr, and Flume's `host.multiplexer = "herdr"` by `mkDefault` (`nix/modules/apps.nix`); sluice's daemon. alice lingers, so her manager and Flume's resident start with no login.

What Flume v0.41.2, the set's, gives the boot:

- An account is a `name`, a `program` and an `env` over the login environment, `$PATH` read from it at each start. A host names Claude Code as `program = "claude"` with `env.PATH = "<claude-code>/bin:$PATH"` and `env.CLAUDE_CONFIG_DIR`.
- Its agent profile reads a Nix wrapper, makeWrapper's script or makeCWrapper's binary, and runs the program the wrapper runs, `bin/.claude` or `bin/.claude-wrapped` beside it, with the wrapper's variables. Its terminal profile takes as the settings' program only such a file beside the wrapper, and closes and refuses a start whose pane runs any other.
- Its herdr profile gives the pane a shell of the start's own that reads no startup file, so a startup file that puts another `claude` first on `PATH` is not read.
- Its start check takes the agent's word only where its program, its variables and its mode match the start's record, and sends the stage's prompt only after it took that word.
- Its stand-in for Claude Code, the binary `flume-stand-in` of the crate `flume`, built only with the feature `tools`: it acts as the pinned Claude Code acts for Flume's plugin, runs the plugin's hooks, and in place of a model acts the script `STAND_IN_SCRIPT` names, at the first prompt its terminal types into it. It reaches no model, account or network. Flume's flake gives the package `flume` alone.

Claims this design relies on: `the-boot-starts-a-place-before-a-set-reaches-a-box`, which it carries out; `a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word` and `an-agent-gets-only-its-prompts-settings-identity-and-place-in-its-login-environment`, Flume's, which the place proves on NixOS; `a-bolts-gate-runs-the-unit-and-seam-tiers-and-mains-gate-adds-the-binary-tier`, under which no gate runs the boot, and the workflow `cache` runs it at each release; `no-credential-in-the-repository`; `no-private-text-or-real-host-name-in-the-repository`; `the-flakes-set-is-each-tool-at-a-release-tag`; `a-fake-is-proved-by-its-seams-suite-alone`, under which the boot writes no stand-in of its own and runs Flume's, which Flume's suite proves.

## Goals / Non-Goals

**Goals:**

- The boot runs Flume's start on NixOS as a host runs it: an account naming its program by a Nix wrapper first on the account's `PATH`, another `claude` first on the host user's own `PATH`, a login shell of zsh under NixOS's own startup files, and the agent in a herdr pane that Flume's resident starts.
- The boot's pass is read from Flume's own status, as an agent reads its work (`agents-read-work-through-the-tools`).
- Every new requirement is a case of `nix/tests/boot.nix`, evaluated in the gate's sandbox.

**Non-Goals:**

- Claude Code itself on Linux. The boot proves Flume's start; a fault of Claude Code that the stand-in does not share still reaches a box (the decision's consequence).
- A place that lands. The kind does not land, so no merge queue and no forge take part.
- A control plane or a drive of the runner's. The runner still takes no work.
- Any change to the workflow `cache`: its job builds the same check.

## Decisions

### 1. The stand-in is the set's Flume built with its feature `tools`

The stand-in is `set.flume` overridden by `overrideAttrs`: `pname` `flume-stand-in`, `cargoBuildFlags` `-p flume --features tools --bin flume-stand-in`, and `meta.mainProgram` `flume-stand-in`. It so takes the set's Flume's source at its tag, its toolchain, its crates' hashes and its version, and moves with the lock alone.

- Not taken: a stand-in of the boot's own, a script that runs Flume's hooks. Flume owns its stand-in and its proof against the pinned Claude Code (`a-fake-is-proved-by-its-seams-suite-alone`); a second stand-in would drift from it, and two tools would own one thing.
- Not taken: a new `buildRustPackage` of the boot's own over Flume's source. It repeats Flume's derivation and can drift from it.
- Not taken: asking Flume to publish the stand-in as a package of its flake. Every host that takes Flume's flake would see a package no host should install; the override needs nothing of Flume.

The stand-in is no package of Boomdrive's flake. It is built in the boot's closure alone, so the workflow `cache` pushes no store path of it, and no host installs it (`the-flakes-set-is-each-tool-at-a-release-tag`). It lives in a file of its own, `nix/boot-stand-in.nix`, which `nix/boot.nix` calls with the box's `pkgs` and the set's Flume, and which gives the wrapper of Decision 2.

### 2. The account's program is a wrapper as nixpkgs makes Claude Code's on Linux

The wrapper is a derivation whose `bin/claude` is the stand-in's binary copied in, then wrapped by makeWrapper's `wrapProgram`: `bin/claude` becomes makeWrapper's shell script and the binary `bin/.claude-wrapped` beside it, as nixpkgs' Claude Code is on Linux, the shape of the first fault. `wrapProgram` sets `STAND_IN_SCRIPT` to the stand-in's script with `--set`, as Claude Code's wrapper sets its own variables, so the account names only what a host's account names.

- Not taken: `makeWrapper` of the stand-in's own store path. Flume takes as the settings' program only a file beside the wrapper, so the start would be refused; the boot would prove a shape no host has.
- Not taken: makeCWrapper's binary. Flume reads both; the shell script is the shape the fault came from.
- Not taken: `STAND_IN_SCRIPT` in the account's `env`. The account would name a variable no host's account names.

The script is one run of acts, a JSON file in the store: a Bash act that writes a file in the place, adds it and commits it. The stand-in acts it at the stage's first prompt, which Flume sends only after it took the agent's word.

### 3. The account names the program as a host's account names Claude Code

The box's `services.flume.settings` gives `host.pool = "boot"` and the pool `boot`, `strategy = "fill-first"`, of one account: `name = "boot"`, `program = "claude"`, and `env` with `CLAUDE_CONFIG_DIR = "~/.claude-boot"` and `PATH = "<wrapper>/bin:$PATH"`, and nothing else. The place runs in the stream `default`, whose pool is the host's.

- Not taken: a token word in `CLAUDE_CODE_OAUTH_TOKEN`, as Flume's walkthroughs give the stand-in to prove what Claude Code keeps from its hooks. That is Flume's to prove, and a token-shaped value in this repository's configuration is what `no-credential-in-the-repository` and the gate's secret scan refuse.

The boot sets `host.multiplexer` to nothing of its own: the module's `herdr` holds, and the case reads it, so the agent starts in a herdr pane that Flume's resident brings up, as on a host.

### 4. alice's own `claude` is a plain script in her own profile

`users.users.alice.packages` holds `writeShellScriptBin "claude"`, which says on standard error that it is alice's own `claude` and not the account's, and exits 1. It lies in `/etc/profiles/per-user/alice/bin`, which NixOS's `/etc/zshenv` puts on every login `PATH`, and which Flume's resident's unit `PATH` leads with. It is no Nix wrapper of anything beside it, so Flume reads it as another program.

Where Flume ran the login environment's `claude`, or the pane's shell read `/etc/zshenv` over the account's `PATH`, the pane would run this script, and Flume would refuse the start: the stage would never begin, and the boot would fail naming it. Before the launch, the script runs `command -v claude` as alice by a login shell and fails unless it gives this program's path, so a change of NixOS that took the per-user profile off the login `PATH` cannot quietly make the boot prove less.

### 5. alice's login shell is zsh under NixOS's own startup files

The box sets `programs.zsh.enable = true` and `users.users.alice.shell = pkgs.zsh`, and none of zsh's init options. Its `/etc/zshenv` is NixOS's own, which sources the system's environment and so sets `PATH`, the third fault's shape.

### 6. The box's repository is made by the boot's script

A store script, `boot-repository`, run as alice by `su -l alice -c`, gives alice a git identity of the boot's own in her global configuration, a name and an address under `example.invalid`, no person's; makes the bare repository `~/boot/origin.git`; makes `~/boot/repo` on `main`, whose one commit holds `.config/flume.toml` with `[profiles]` `place = "git-worktree"` alone; adds the bare repository as its `origin`; and pushes `main` to it, tracked.

- Not taken: a repository the runner keeps from `services.boomdrive.accounts`. The runner fetches from a forge, and the boot has none.
- Not taken: no `origin`. Flume reads a base's revision at `origin` where it has one, and its own walkthroughs prove the stand-in on a repository whose `origin` is a bare folder; a path on the box is no forge.
- Not taken: making it at the box's activation. The repository exists for the boot alone, and the script is the boot's.

The binding names no merge queue and no change tool: the kind does not land and reads no change.

### 7. The kind is carried by the launch from a store folder

A store folder holds `kinds.toml`, rendered by nixpkgs' TOML format from a Nix value of the boot's, and `prompts/boot.md` beside it, so the tree gains no file of a new type. `kinds.toml` declares `[kinds.boot]` alone: `version = 1`, `lands = false`, and one stage, `name = "work"`, `prompt = "prompts/boot.md"`, `deliverables = ["commits"]`, `agents = [{}]`. The prompt asks for no `{{brief}}`, so the launch gives none. The script launches, as alice in `~/boot/repo`, `flume launch --kind boot --name first --base main --kinds <folder>/kinds.toml --recipient boot`, so the place is `boot--first`. The launch names its recipient, `boot`, a terminal's session that no pane holds: Flume refuses a launch that names no recipient where `$FLUME_RECIPIENT` is unset, the command runs in no terminal's session and no source declares a role standing behind the place's stream, as a command run by `su -l alice -c` is. The place's ends wait for that name, and no role's run is woken by them.

- Not taken: the kind in the repository's `.config/flume.toml`. It works too, but the case would have to read it from the repository's making; the store folder is read directly.
- Not taken: one of Flume's own kinds. Those land, and need a merge queue.
- Not taken: `$FLUME_RECIPIENT` in the launch's environment. It gives the same recipient, but the script's line would not show it.
- Not taken: a role of crew's source standing behind the stream `default`. Crew writes its roles file, and its role's run would be woken by the place's ends.

### 8. The pass is the stage delivered at its first start

The script reads `flume --json status` as alice every ten seconds, the place `boot--first` in `status.places` and its stage `work` in its `stages`, until the stage's `state` is `delivered` or one of its other ends, `refused`, `never_begun`, `stuck`, `lost`, `stopped` or `ended_short`, as Flume's stage state names them in snake case, or `wait` passes. It passes on only where the state is `delivered` and `starts` is 1. Otherwise it raises an exception holding the stage as status gives it, or the place's whole status, or the whole answer, where no such stage or place is.

This is enough because each fault ends the stage otherwise. Flume sends the prompt only after it took the agent's word, and the stand-in commits only at its prompt, so the deliverable exists only after the word was taken. Flume closes and refuses a start whose pane runs another program, so a stage under the wrong `claude` never begins. `starts` 1 rules out a first start that began without its settings and a fresh start that then passed.

- Not taken: a signal file the script writes once status reads the agent started, with the stand-in's `wait_for` act. The stand-in waits for it two minutes at most, short under emulation, and the word is already implied.
- Not taken: `wait_until_succeeds` over a shell test. A failure would name no stage.

Before the launch the script waits for `flume-host.service` active in alice's manager, `wait_until_succeeds` with `timeout=wait`, since Flume's commands ask its resident's socket. The place's wait is bounded by `wait`, 30 minutes, and the whole boot stays within its 90.

### 9. Where the place goes in the script

After the last tool's answer: alice's `claude` found (Decision 4), the repository made (Decision 6), Flume's resident waited for, the launch, and the wait for the stage's end (Decision 8). Then the runner's last checks, active with `NRestarts=0`, which so stay after the last command run as alice. Every command as alice stays `su -l alice -c`, the one way the script logs alice in.

### 10. The cases

`nix/tests/boot.nix` gains a case for each new or changed scenario, read from the boot's evaluated machine, the wrapper's and the stand-in's derivations, and the script's text, in the shapes its cases use now: the machine's options, a derivation's attributes and `outPath`, `inOrder` over positions in the script, and `argumentsOf` a call. The boot passes through, by `passthru` on the check as it passes `answers` now, the wrapper, the stand-in, the kinds' declaration and the stand-in's acts as Nix values, and the kinds folder and the repository's making as derivations, so a case reads each value and not the text of a file rendered from it.

The script's text keeps the shapes the existing cases read: every command as alice is `su -l alice -c`, so no `runuser` and no `user=` appears in it, and each wait for a unit is `wait_for_unit` or `wait_until_succeeds` with `timeout=wait`.

## Risks / Trade-offs

- [Emulation slows Flume's start past a bound of herdr's or Flume's own, so the stage ends `never_begun` with no fault of NixOS] → The failure names the stage and its end; the first release's boot measures it. A bound of Flume's that emulation breaks is Flume's to give a host's setting, and is said to Flume, not worked around here.
- [The boot runs longer, under emulation on GitHub's arm runner] → The wait for the stage is one `wait`, 30 minutes, inside the boot's 90; a release whose boot runs past it is a reason for a later change, measured.
- [Building the stand-in adds a Rust build to the boot's job] → The set's Flume is built from the same source with the same crates; the boot's job substitutes what the cache holds and builds the rest, once per release.
- [The activation's install of the set's plugins finds alice's own `claude` on its `PATH` and runs `claude plugin` with it, which fails] → The step says one line and stops nothing else, by its own rule; the boot reads nothing of it.
- [A later Flume renames the stand-in's binary or its feature, or changes its status's words] → The boot's build or its wait fails at the release that moves the lock, naming what changed; the lock moves only in a change the boot runs on.
- [A place of a kind that does not land is tidied before the script reads it] → Flume tidies such a place only when its caller declares it done, and the boot declares nothing.

## Migration Plan

No host moves: the boot is the workflow `cache`'s, and runs at the next release's tag. A release whose boot fails reaches no box, as intended. Reverting the change's commits restores the boot without the place.
