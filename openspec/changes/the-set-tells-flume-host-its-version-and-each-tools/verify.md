# Verify

The verify stage of `the-set-tells-flume-host-its-version-and-each-tools`, on `change/the-set-tells-flume-host-its-version-and-each-tools` at `ff37b212`, 2026-12-11.

**Outcome: archived.** The whole checks pass, OpenSpec's checks pass, and the work meets every requirement and scenario of the change's delta.

## The whole checks

Run once, with both layers as `CLAUDE.md` names them: `devenv shell -- sluice exec main -- moon run :#check-static :#check-fast`. Exit 0, `Tasks: 41 completed (29 cached)`.

Every task of both layers passed:

- `boomdrive`: format, lint, typecheck, test (`940 tests run: 940 passed`, `one_control_pass` among them).
- `boomdrive-control`: format, lint, typecheck, test (`48 tests run: 48 passed`).
- `boomdrive-crew`: format, lint, typecheck, test (`198 tests run: 198 passed`, `a_run_asked_for_when_the_crew_is_dropped` among them).
- `boomdrive-hosted`: format, lint, typecheck, test (`234 tests run: 234 passed`).
- `nix`: format, lint, typecheck (`nix: typecheck: every case holds`), test (`nix: test: every case holds`), mac-sh.
- `root`: changes, commits, format, install, releases, specs (`32 passed, 0 failed`), toolchain, versions, workflow.
- `site`: install, check, build, test, workflow.
- `site-address`: install, format, lint, typecheck, test.
- `models`: typecheck.

moon replayed 29 tasks from earlier passing runs with the same inputs, `boomdrive:test` and `boomdrive-crew:test` among them. It ran `nix:test`, `nix:typecheck` and the other twelve.

## OpenSpec

- `openspec instructions apply --change the-set-tells-flume-host-its-version-and-each-tools --json`: state `all_done`. Tasks 1.1, 2.1, 2.2, 2.3, 3.1, 4.1 and 5.1 are done.
- `openspec validate the-set-tells-flume-host-its-version-and-each-tools --strict`: `Change 'the-set-tells-flume-host-its-version-and-each-tools' is valid`.
- The `service-modules` delta's ADDED requirements share no name with a requirement of `openspec/specs/service-modules/spec.md`. The `crew-control-plane` delta's MODIFIED requirement, *crew's command runs beside the partition's pass*, keeps the main spec's two scenarios word for word and adds a third.

## The requirements and scenarios

### service-modules

`nix/modules/set-versions.nix` sets `services.flume.settings.set` only under `config.services.flume.enable`, at the modules' normal priority. `version` is the workspace version from `Cargo.toml`. `tools` is each tool of `nix/versions.nix` for the host's system whose version is not null. `nix/modules/darwin.nix` and `nix/modules/nixos.nix` import the module next to `./drive-variables.nix`. `flake.nix`'s `lib.versions` reads the same `nix/versions.nix` for each system.

| Requirement | Scenario | Where it is held | Met |
|---|---|---|---|
| Wherever the set installs Flume, the modules give Flume's configuration the set's versions | The set's versions with the set's switch | `nix/tests/set-versions.nix`, on nix-darwin and on NixOS | yes |
| | The set's versions without the set's switch | the same, Flume on and the set's switch off | yes |
| The set's version is its release's, computed from the tree | The set's version is the tree's | the same, against `Cargo.toml`: `0.0.0` on this tree | yes |
| Each tool's version is the version of the set's package of it | Each tool's version is the set's | the same, against `outputs.lib.versions` of each platform's system | yes |
| The set's versions take Flume's forms | The set's versions in Flume's forms | the same, with Flume's patterns for a version and a name, and at most 63 tools other than `flume` | yes |
| Without Flume, the modules give no set's versions | No set's versions without Flume | the same, the set's switch on and Flume off | yes |
| A host does not restate the set's versions | A host's own set version | the same: reading `settings.set` fails | yes |
| | A host's forced set version | the same: `lib.mkForce "9.9.9"` wins, and the tools stay the set's | yes |
| The README names the set's versions | The README's set's versions | `README.md`, **Installing with nix**, after boom's drive variable: it names `services.flume.settings.set` and `[set]`, the set's version and each tool's, that flume host tells the cloud, and that a Mac set up by the install alone gives none | yes |

`CLAUDE.md` and `openspec/config.yaml`'s `context` say the same thing, and cite `flume-reads-the-sets-versions-from-its-managed-layers-set-table`.

### crew-control-plane

In `crates/boomdrive-crew/src/reported.rs`, the partition's thread returns at the crew's drop only when no run is asked for or the runner's halt is set (`state.ending && (!state.asked || halt.halted())`). The thread clears `asked` when a run begins. A failed run sets `owed` and leaves `asked` alone, so no run begins after the asked one. `Drop` joins the thread, so the drop waits for each run. The module's header says so and cites `the-crew-control-plane-runs-crews-command-after-a-report`, and the comments on `Drop` and `work` say so too.

| Requirement | Scenario | Where it is held | Met |
|---|---|---|---|
| crew's command runs beside the partition's pass | A report while a run goes | `crates/boomdrive-crew/tests/reported.rs`, `a_report_while_a_run_goes` | yes |
| | Another partition's run goes meanwhile | the same file, `another_partitions_run_goes_meanwhile` | yes |
| | A run asked for when the crew is dropped | the same file, `a_run_asked_for_when_the_crew_is_dropped`: two calls of `_reported home`, and the drop's thread joins | yes |

`boomdrive:test`'s `one_control_pass`, whose failure sent this change back to its apply stage, passes.

Notes that do not block:

- In `a_run_asked_for_when_the_crew_is_dropped`, the drop runs on a thread that is spawned just before the run is let go, so the drop can set `ending` after the release. The case holds in either order. It proves that the asked run is kept, not that the drop came first.
- The comment on `State::ending` still reads "no run begins". Now the run that a report asked for still begins.
- The test for *A host's own set version* passes whenever reading `settings.set` fails. It does not match Nix's conflict message.
- The claim this change relies on, `flume-reads-the-sets-versions-from-its-managed-layers-set-table`, is still proposed from Flume's change. The design names this.
