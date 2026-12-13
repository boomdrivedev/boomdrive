# Verify: each-release-carries-each-tools-least-version

The verify stage, on `change/each-release-carries-each-tools-least-version`
at `9357e79a`, cut from `bolt/each-boomdrive-release-names-each-tools-least-version`.

Outcome: the checks pass, OpenSpec passes, and the work meets each
requirement and scenario of the change's specs. The change is archived.

## The checks

`sluice exec bolt/each-boomdrive-release-names-each-tools-least-version`,
run once with no command, gave the checks the repository names for what
the head touched against the bolt:

```
passed: 25 tasks (20 replayed)
recorded 5 results under their keys for 9357e79
```

Among them `root:commits` (no errors in 80 commits), `root:format`
(810 files, 0 changed), `nix:typecheck` (every case holds), `nix:lint`,
`boomdrive:lint`, `boomdrive:typecheck`, `site:check` and
`site-address:typecheck`.

`nix:test`, which holds the scenarios as cases, is in the layer
`check-fast` and in no gate, so this stage did not run it; the apply
stage ticked tasks 1.1, 3.1 and 4.1 on it. One narrow evaluation,
`nix eval --raw .#lib.versionsJson`, gave the tree's text:

```json
{"boom":{"least":"0.38.0","version":"0.39.0"},"flume":{"least":"0.48.0","version":"0.52.0"},"ghostty":{"least":"1.4.0","version":"1.4.0"},"headwater":{"least":"0.4.0","version":"0.4.0"},"herdr":{"least":"0.9.5","version":"0.9.5"},"millpond":{"least":"0.2.0","version":"0.2.0"},"rex":{"least":"0.1.0-preview.14","version":"0.1.0-preview.14"},"sluice":{"least":"0.115.3","version":"0.126.0"},"timber":{"least":"0.15.0","version":"0.16.0"},"worktrunk":{"least":"0.82.0","version":"0.82.0"}}
```

## OpenSpec

- `openspec instructions apply --change each-release-carries-each-tools-least-version --json`:
  state `all_done`, each of the 7 tasks done.
- `openspec validate each-release-carries-each-tools-least-version --strict`:
  `Change 'each-release-carries-each-tools-least-version' is valid`.

## The specs against the work

### family-packages

| Requirement | Scenario | Where the work meets it |
|---|---|---|
| The flake gives the text of versions.json | The tree's versions | `flake.nix` `lib.versionsJson`; case `versions.json gives each system's versions` in `nix/tests/versions.nix`; the evaluation above names the ten tools alone |
| | No version of the set | case `versions.json names no version of the set`: no `boomdrive`, `default` or `set` key, each tool's object `least` and `version` alone, both strings |
| The versions of every system agree | Two systems give two versions | `nix/versions-json.nix` `differs` names the tool and each system's pair; case `versions.json of two systems that give two versions` (one finding naming ghostty, `aarch64-darwin`, `1.4.0`, `x86_64-linux`, `1.3.1`; text null) |
| | A tool with no version | `missing` gives `rex has no version on aarch64-linux`; case `versions.json of a tool with no version` (text null) |
| | Versions that agree | case `versions.json of versions that agree`: no findings, text equal to the planted object; `lib.versionsJson` throws the findings otherwise |

### flake-channels

| Requirement | Scenario | Where the work meets it |
|---|---|---|
| The flake's GitHub release follows the flake's stable | The flake's policy | `.config/timber.toml` gives `installations.flake.github.target.github_release` the assets `["install.sh", "versions.json"]`; `nix/tests/channels.nix`'s `github` holds both |
| | A second GitHub release, of beta | the case stands as before, its copy's assets now both outputs |
| | The GitHub release follows beta | unchanged case |
| | A GitHub release with no versions.json | case `A GitHub release with no versions.json is named` |

### releases

| Requirement | Scenario | Where the work meets it |
|---|---|---|
| The flake is one component of timber's policy | The component | `outputs = ["install.sh", "versions.json"]`, `prefix = "v"`; `findings` in `nix/tests/publish.nix` checks the outputs exactly |
| | A second component | unchanged case |
| | A component with no versions.json | case `A component with no versions.json` (a finding naming `outputs` and `versions.json`) |
| Each output of the flake is a file that its moon task makes | The outputs' projections and tasks | `projections = { "install.sh" = "file", "versions.json" = "file" }`, `[build.outputs."install.sh"] task = "root:release-install"`, `[build.outputs."versions.json"] task = "nix:release-versions"`; case of the same name |
| | An output with no task | case `An output with no task` (names `versions.json` and `nix:release-versions`) |
| | An output of another projection | case `An output of another projection` (names `install.sh` and `npm`) |
| The release's install.sh is the tree's | The task | `moon.yml` `release-install`: `mkdir -p dist && cp install.sh dist/install.sh`, input `/install.sh`, output `/dist/install.sh`, no tags, `toolchains: ['system']`; case `The release's install.sh is the tree's` |
| The release's versions.json is the flake's | The task | `nix/moon.yml` `release-versions`: `nix eval --raw .#lib.versionsJson > dist/versions.json` under a scratch `XDG_CACHE_HOME`, inputs `/flake.nix`, `/flake.lock`, `/nix/**/*`, output `/dist/versions.json`, no tags; case `The release's versions.json is the flake's` |
| git ignores what the output tasks write | The ignored folder | `.gitignore` holds `/dist`; `root:format`'s inputs give `!/dist/**/*`; case `git ignores what the output tasks write` |
| The publish job runs moon at the tree's pin | The publish job's moon | `.github/workflows/publish.yml`'s job `publish` runs `moonrepo/setup-toolchain@966619d7…` (v0.6.5, no `auto-install`) and then `proto install moon` before the step that runs `timber publish`; `.prototools` pins moon 2.6.1 and no workflow line names a version of moon; case `The publish job's moon` |
| | moon after the publish | case `moon after the publish`, which moves the install step after the step's `esac` and finds the break |

The words of task 5.1 stand: the README's paragraph on a release's notes
says that each release attaches `versions.json` beside `install.sh`, with
the example and `lib.versionsJson`'s refusal, and `CLAUDE.md`'s paragraph
on timber's policy names the two outputs and their tasks.

## Claims

The work relies on `each-release-names-each-tools-least-version@6bf7d878f195`,
`the-flakes-github-release-follows-its-stable@aa79911b223d`,
`tools-at-their-pinned-versions@274efe1244ff` and
`one-task-per-check@1c550fb50c1d`, each accepted. Its comments also name
`each-release-carries-install-sh-and-versions-json-as-the-flakes-outputs`,
the design's decision, proposed to Boom at `ee855cf9b42c` and not yet
accepted: it waits on the person in Boom, as a proposed claim does.
