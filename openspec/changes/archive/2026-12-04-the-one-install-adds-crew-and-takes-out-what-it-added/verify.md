# Verify

The verify stage of `the-one-install-adds-crew-and-takes-out-what-it-added`, on `change/the-one-install-adds-crew-and-takes-out-what-it-added` at `ff22a673`, 2026-12-04.

**Verdict: the whole checks pass and the work holds. The change is ready to archive.**

## The whole checks

`devenv shell -- sluice exec main -- moon run :#check-fast` ran once. `check-fast` is the whole set: every task tagged `check-static`, the gate's layer, is also tagged `check-fast`.

- **Outcome:** exit 0. 36 tasks completed, 19 of them replayed from moon's cache, in 3m 41s.
- **Each project:**
  - `boomdrive`, `boomdrive-control`, `boomdrive-crew` and `boomdrive-hosted` passed their format, lint, typecheck and test tasks. `boomdrive:test` ran 795 tests, and all passed.
  - `nix` passed format, lint, typecheck, test ("every case holds") and mac-sh.
  - `models:typecheck` passed.
  - `root` passed format, workflow, toolchain, specs (29 of 29), changes, commits (no errors in 36 commits), releases, versions and install.
  - `site` passed check, install, build, test and workflow.
- **`root:install`:** 33 cases passed under the shell's `sh`, and 33 under macOS's `/bin/sh`. No case failed.
- **`root:changes`:** one open change, valid under `openspec validate --strict`, and it archives to specs that pass.
- **Warnings:** moon printed `Failed to package task outputs into archive` for a few tasks. This is about moon's output cache in this place. No task failed because of it.

## OpenSpec

- `devenv shell -- openspec instructions apply --change the-one-install-adds-crew-and-takes-out-what-it-added --json` gives `state: all_done` and progress 8 of 8: tasks 1.1, 2.1, 3.1, 3.2, 3.3, 4.1, 5.1 and 6.1 are done.
- `devenv shell -- openspec validate the-one-install-adds-crew-and-takes-out-what-it-added --strict` says the change is valid.
- Each requirement the delta modifies or removes names a requirement of `openspec/specs/install/spec.md` exactly.

## The specs against the work

Each scenario of `specs/install/spec.md` is read against `install.sh`, and each has a case of `check-install.sh` that passed under both shells.

| Requirement | Scenario | Where the work meets it |
|---|---|---|
| GitHub serves the install with each release | The command the page copies | `install.sh` adds the set and runs `exec "$bin/flume" host attach`. Case "the command the page copies, run as sh -c's argument" |
| The install runs on macOS on Apple silicon | Linux | The `uname` stop names `services.boomdrive`, and `stop` adds "The code is not spent." where `attaching=yes` |
| | The uninstall on Linux | The system check runs before `uninstall`. The case finds that no `nix` and no `launchctl` ran |
| | A Mac that is not Apple silicon | The `Darwin *` stop names Apple silicon |
| The install stops where Nix or another source gives the runner | Nix sets up the runner | The store-link stop names `flume host attach --cloud $cloud $code` alone, and says that the code is not spent |
| | Another runner on the PATH | The stop names both versions and `install.sh --uninstall` |
| | This release's runner on the PATH | `installed=yes` skips every `nix` call and goes on to the attach |
| The install asks before it installs Nix | No Nix, and no answer | `ask` returns no when there is no `--yes` and no terminal. The stop names `--yes`, and nothing is fetched |
| The install runs Nix's installer at the pinned digest alone | An installer whose digest is not the pinned one | The digest is compared before the installer runs, and the install exits 1 naming the digest |
| | No Nix, and yes | The installer runs with `--daemon --yes --nix-extra-conf-file`, whose file holds flakes, the cache and its key. Then the set is added and the attach runs |
| The install asks before Nix uses the cache | Nix that uses the cache | No `sudo` runs. The set is added and the attach runs |
| | Nix that does not use the cache, and no answer | The question names `/etc/nix/nix.conf` and the two lines, and the install exits 2 |
| | Nix that does not use the cache, and yes | `sudo tee -a` adds the lines, then `launchctl kickstart -k system/org.nixos.nix-daemon` restarts the daemon |
| | A Nix configuration the install cannot write | A failed `tee` stops the install with exit 2, before any kickstart or `profile add` |
| The install takes its own flags and the attach command's | A flag that is not the install's; Part of the attach command; The uninstall with an attach command | `install-cases/usage/` holds five cases. Each passed under both shells, and in each the install ran no program |
| The install adds the set, crew among it, at its tag | The set added | One `nix profile add --inputs-from "$flake"` adds `boomdrive`, `crew`, `flume`, `sluice`, `herdr`, `herdr-plugins` and `nixpkgs#git`. The line that says what it adds names crew |
| The install attaches the host by the attach command alone | An attach command | `exec` makes the attach the last command. The case finds that no earlier line of the log holds the code |
| | A refused attach | `exec` makes the install's exit the attach's |
| | No attach command | The install's last line names `flume host attach` and `boomdrive setup`, and it exits 0 |
| The uninstall takes out only the elements that the install adds | The set beside the person's own packages | One `nix profile remove` of the seven elements. `ripgrep` stays |
| | A git that the install did not add | The revision does not match, so git stays, and the install says that it keeps git |
| | A remove that fails | The install exits 1, naming `nix profile remove` |
| The uninstall boots out the launch agents that setup loaded | Setup's agents loaded | Both `launchctl bootout gui/<uid>/<label>` calls and both plist removals come before `nix profile remove` |
| | An agent that setup did not load | Only a plist that is a file and no link is taken. Another label's plist and setup's linked plist stay |
| | A boot-out that fails | The install exits 1, the plist stays, and no `nix profile remove` runs |
| The uninstall asks before it takes anything out | No answer | The uninstall names each element and `--yes`, exits 2, and runs no `profile remove` and no `bootout` |
| | Nothing to take out | The uninstall says "Nothing is to take out" and exits 0 |
| The uninstall keeps what is the person's | Taken out | Every file of the home stays except setup's two plists. No `sudo` and no `curl` run, and the uninstall says what it kept |

The two REMOVED requirements, the enroll command's flags and the token for `boomdrive enroll`, are gone from `install.sh`. Nothing in `install.sh` reads standard input for a token or runs `boomdrive enroll`.

The words agree with the specs:

- README's "Installing on a Mac in one command" and `CLAUDE.md`'s sentence on the install describe crew, the attach and the uninstall.
- `install.sh` and `check-install.sh` cite claims by their names.
- `moon.yml`'s `root:install` names `/install-cases/**/*` among its inputs.
- `treefmt.nix` excludes `install-cases/usage/**`.

## Findings

None.
