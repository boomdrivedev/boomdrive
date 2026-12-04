# Proposal

## Why

The accepted decision `the-one-install-is-a-script-that-adds-the-set-from-the-flake` says what the one install does, and `install.sh` at main does three parts of it otherwise. It adds no crew, though `boomdrive setup` refuses a host where `crew` is not on the `PATH` (point 3). It enrolls the host by a token and the flags `--control-plane`, `--drive` and `--repository`, where a host now attaches by `flume host attach`, the command the cloud's page shows (point 6; `a-host-has-no-runner`). It has no `--uninstall`, so a person who stops using the set has no one command that takes out what the install added (point 8).

## What Changes

- **The install adds crew with the rest of the set.** One `nix profile add` adds the runner, crew, flume, sluice, herdr, herdr's plugins and git, at the release's tag, from the family's cache.
- **BREAKING: the install attaches the host by `flume host attach` alone.** The install takes `--cloud <address>` and `--code <code>` together, or neither. Given both, it runs `flume host attach --cloud <address> <code>` from the profile as its last command, and its exit is the attach's. Given neither, it attaches nothing and names `boomdrive setup` for a drive of crew's. The flags `--control-plane`, `--drive` and `--repository`, the token on standard input and the run of `boomdrive enroll` go. Each stop before the attach says that the code is not spent.
- **`install.sh --uninstall` takes out what the install added, and nothing else.** It finds, in the person's Nix profile, each element whose source is one that the install adds: the set's six packages of `github:boomdrivedev/boomdrive/v<version>`, and git from the nixpkgs that the same flake locks. It finds each launch agent that `boomdrive setup` loaded, the runner's and sluice's daemon's. It tells the person each one, and asks first, as an install does, `--yes` being the answer yes. On yes, it boots out each agent, removes its plist, then removes the elements with one `nix profile remove`. It keeps Nix, the cache's lines, each tool's data and settings, and the person's repositories, and says so.
- **The install's command line has one table of cases.** Each kind of refusal of the install's flags is one case of a table that `root:install` reads, its answer compared with the case's snapshot (`wrong-input-is-one-table-of-cases-for-each-input`).
- **A runner of another version on the `PATH` names `--uninstall`.** The stop that names both versions also names `install.sh --uninstall`, which takes out the set that an earlier release's install added.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `install`: the set it adds holds crew; it attaches by `flume host attach --cloud <address> <code>` from its flags `--cloud` and `--code`, or names `boomdrive setup`; the enroll flags and the token go; `--uninstall` takes out of the profile only the elements that the install adds and boots out setup's launch agents, asking first; the command line's refusals are one table of cases.

## Impact

- `install.sh`: its flags, the set it adds, the attach, and `--uninstall`.
- `check-install.sh`: the cases of the install spec, the table of the command line's refusals, and the uninstall's cases, with stubs of `flume`, `launchctl` and `id`, and `nix`'s answers for `profile list`, `profile remove` and `eval`. The table's folder, `install-cases/`, and its files' type in `treefmt.nix`.
- `moon.yml`: `root:install`'s inputs name the table's folder.
- README's install section and `CLAUDE.md`'s sentence on the install.
- No crate, module, workflow or site page changes. The set's flake already gives `crew`, and its least Flume, 0.41.0, has `flume host attach`. A host that ran an earlier install moves to this release with `install.sh --uninstall`, then the install; nothing it keeps changes, so the release names no host's move.
