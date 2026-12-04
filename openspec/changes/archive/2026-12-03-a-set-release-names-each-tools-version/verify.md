# Verify

The verify stage of the change `a-set-release-names-each-tools-version`, on the branch `change/a-set-release-names-each-tools-version` at `f66ebf47`, 2026-12-03.

**Outcome: the work holds.** The whole checks pass, OpenSpec reads every task as done, the change passes the strict check, and the work meets each requirement and scenario of its two delta specs.

## The whole checks

Run once, with no fix between, as the repository's `CLAUDE.md` names them: both layers of every project, through sluice.

```
devenv shell -- sluice exec main -- moon run ':#check-static' ':#check-fast'
```

Exit 0. `Tasks: 36 completed (3 cached)`, in 3m 45s.

| Project | Tasks | Outcome |
| --- | --- | --- |
| `boomdrive` | format, lint, typecheck, test | pass, 776 tests run, 776 passed |
| `boomdrive-control` | format, lint, typecheck, test | pass |
| `boomdrive-crew` | format, lint, typecheck, test | pass |
| `boomdrive-hosted` | format, lint, typecheck, test | pass |
| `nix` | format, lint, typecheck, test, mac-sh | pass: `nix: test: every case holds`, `nix: typecheck: every case holds` |
| `models` | typecheck | pass |
| `site` | install, check, build, test, workflow | pass |
| `root` | format, toolchain, specs, changes, commits, install, releases, versions, workflow | pass: `jq is 1.8.2`; `changes: 1 open, each valid under openspec validate --strict`; `no errors in 13 commits`; `Totals: 29 passed, 0 failed` |

`root:releases`, `root:versions` and `root:workflow` replayed a pass that this host recorded for the same inputs, as `.moon/workspace.yml` says a task does. The replay printed each scenario of `check-releases.sh` as passed. moon warned that it could not write two archives of outputs to `.moon/cache/outputs`. The warning is about the cache and is not a failure of a task.

## OpenSpec

- `openspec instructions apply --change a-set-release-names-each-tools-version --json`: `state` is `all_done`, 11 of 11 tasks complete, 0 remaining.
- `openspec validate a-set-release-names-each-tools-version --strict`: `Change 'a-set-release-names-each-tools-version' is valid`.

## The specs against the work

### `releases`

| Requirement | Scenario | Met by |
| --- | --- | --- |
| The notes are git-cliff's, for the same commits | A release's notes; The notes after a release commit | `release.sh notes <tag> <versions>` renders git-cliff's context under `cliff.toml`. `check-releases.sh` passes both, now given its versions file. |
| Each push to main that git-cliff finds a new version in is released | The workflow's trigger; A release; Nothing built, committed or pushed but the tag | `.github/workflows/release.yml` writes `nix eval --json .#lib.versions.x86_64-linux` to `$RUNNER_TEMP/versions.json` before the notes line, which runs git-cliff and jq from `nixpkgs`. `check-releases.sh` holds each line once and in order. The workflow builds nothing. |
| A commit that changes only the site releases nothing | A change to the site alone; A change to the site and the runner; The site's commit in no notes | `check-releases.sh` passes each, the notes given the versions file. |
| The notes name each step a host takes by hand | Two steps; No step | The template of `cliff.toml` prints `### Moving a host` after the groups: each footer whose token is `host-move` in lower case, in the commits' order, with its commit's link, or `A host takes no step by hand to move to this release.` |
| A commit that names a host's step is released whatever its type | A chore that names a step | The parser `{ footer = "(?i)^host-move", group = "<!-- 9 -->Host moves" }` is placed before the `chore` skip. The template prints no group `Host moves`. `release.sh next` gives `v0.1.1`. |
| The notes name each tool of the set, its version and its least version | The tools of a release | `release.sh notes` sets `extra.tools`, sorted by name, with jq. `### Tools` follows `### Moving a host`, and has the row of crew and then the row of flume. |
| release.sh notes refuses a versions file it cannot read | No versions file; What is not a versions file | A run with no second argument exits 2 with its usage. `[]`, `{}`, a tool with no `least` and a missing file each exit 1, name the file and print no notes. |
| release-preview shows the next release's notes | The preview of a release | `release-preview` runs `release.sh notes` with the version that git-cliff bumps to and `$BOOMDRIVE_SET_VERSIONS`, which `devenv.nix` writes from `lib.versions` of the shell's system. `check-releases.sh` compares the two and finds that the preview writes nothing. |

### `family-packages`

| Requirement | Scenario | Met by |
| --- | --- | --- |
| The flake gives each tool's version and least version | Every system's versions; The runner and the plugins are not tools of the versions | `flake.nix` gives `lib.versions`, one set for each of the three systems, with `{ version; least; }` for each tool that `nix/least-versions.nix` names. The case *Every system's versions* in `nix/tests/versions.nix` holds the names to exactly the fourteen tools, and each `version` and `least` to its source. The runner's case refuses `boomdrive`, `default`, a plugin and a launcher. A marketplace cannot be in the set either, because the first case allows only the fourteen names. |
| Each tool's least version is a version no newer than the set's | The tree's least versions; A least version newer than the set's; A tool with no least version; A least version of a tool the set does not hold; What is not a version | `leastHeld` gives one failure for each case, naming the tool and what it found. Each made-up case expects exactly one failure that holds the scenario's words. `nix:test` passes. |
| Each tool's version is the same on every system | The tree's versions on every system; A version that differs between systems | `systemsHeld` names the tool, both systems and both versions. `nix:test` passes. |

## Notes

- **The claim.** This change carries out `each-release-names-each-tools-least-version`. Its version `f6946610c6c3` is accepted, and the work meets it. Its new version `f082b967efe4`, which the change proposes, is still proposed in Boom. The work meets that version too: it has both sections, the least versions in `nix/least-versions.nix`, the `Host-move` footer, and no table appended by the shell.
- **Crew on main.** After this branch was cut, `main` took crew `v0.68.4` (`7827a378`). Crew's least version, `0.68.1`, is no newer than `0.68.4`, so `nix:test`'s case of the least versions still holds on the merged tree.
