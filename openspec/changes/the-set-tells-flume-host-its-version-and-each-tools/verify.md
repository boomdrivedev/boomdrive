# Verify

The verify stage of `the-set-tells-flume-host-its-version-and-each-tools`, on `change/the-set-tells-flume-host-its-version-and-each-tools` at `f9a8db37`, 2026-12-11.

**Outcome: not archived.** The whole checks fail on one test, `boomdrive:test`'s `one_control_pass`. OpenSpec's checks pass, and the work meets every requirement and scenario of the change's delta. The change goes back to its apply stage for the failing check.

## The whole checks

Run once, as `CLAUDE.md` names both layers: `devenv shell -- sluice exec main -- moon run :#check-static :#check-fast`. Exit 1.

Every task of both layers ran. Each one passed except `boomdrive:test`:

- `boomdrive`: format, lint, typecheck pass; **test fails**.
- `boomdrive-control`, `boomdrive-crew`, `boomdrive-hosted`: format, lint, typecheck, test pass.
- `nix`: format, lint, typecheck (`nix: typecheck: every case holds`), test (`nix: test: every case holds`), mac-sh pass.
- `root`: changes, commits, format, install, releases, specs (32 passed, 0 failed), toolchain, versions, workflow pass.
- `site`: install, check, build, test, workflow pass.
- `site-address`: install, format, lint, typecheck, test pass.
- `models`: typecheck passes.

The failure, in its own words:

```
FAIL [   3.917s] (487/940) boomdrive::control one_control_pass
thread 'one_control_pass' panicked at crates/boomdrive/tests/control.rs:205:5:
assertion `left == right` failed
  left: []
 right: [["_reported", "home"]]
Summary [   9.450s] 504/940 tests run: 503 passed, 1 failed, 0 skipped
warning: 436/940 tests were not run due to test failure
× Task boomdrive:test failed to run.
╰─▶ Process cargo failed: exit code 100
```

The line at `crates/boomdrive/tests/control.rs:205` asserts that the stand-in `crew` was called once with `_reported home` after the runner's report. In this run it was never called. The change does not touch `crates/`, `Cargo.toml` or `Cargo.lock` (`git diff b0e59252 HEAD`), so the failure comes from the base or from the host, not from this change's code. The first failure stopped the run, so 436 of `boomdrive:test`'s 940 tests did not run.

## OpenSpec

- `openspec instructions apply --change the-set-tells-flume-host-its-version-and-each-tools --json`: state `all_done`. Tasks 1.1, 2.1, 2.2, 2.3, 3.1 and 4.1 are done.
- `openspec validate the-set-tells-flume-host-its-version-and-each-tools --strict`: `Change 'the-set-tells-flume-host-its-version-and-each-tools' is valid`.
- The delta's ADDED requirements do not share a name with any requirement of `openspec/specs/service-modules/spec.md`.

## The requirements and scenarios

`nix/modules/set-versions.nix` sets `services.flume.settings.set` only under `config.services.flume.enable`, at the modules' normal priority. `version` is the workspace version from `Cargo.toml`. `tools` is each tool of `nix/versions.nix` for the host's system whose version is not null. `nix/modules/darwin.nix` and `nix/modules/nixos.nix` import the module next to `./drive-variables.nix`. `flake.nix`'s `lib.versions` reads the same `nix/versions.nix` through `modules/set.nix`, which gives `packages.${system}` for each system the flake gives.

| Requirement | Scenario | Where it is held | Met |
|---|---|---|---|
| Wherever the set installs Flume, the modules give Flume's configuration the set's versions | The set's versions with the set's switch | `nix/tests/set-versions.nix`, on nix-darwin and on NixOS | yes |
| | The set's versions without the set's switch | the same, Flume on and the set's switch off | yes |
| The set's version is its release's, computed from the tree | The set's version is the tree's | the same, against `Cargo.toml`, `0.0.0` on this tree | yes |
| Each tool's version is the version of the set's package of it | Each tool's version is the set's | the same, against `outputs.lib.versions` of `aarch64-darwin` and `x86_64-linux` | yes |
| The set's versions take Flume's forms | The set's versions in Flume's forms | the same, with Flume's patterns for a version and a name, and at most 63 tools other than `flume` | yes |
| Without Flume, the modules give no set's versions | No set's versions without Flume | the same, the set's switch on and Flume off | yes |
| A host does not restate the set's versions | A host's own set version | the same: reading `settings.set` fails | yes |
| | A host's forced set version | the same: `lib.mkForce "9.9.9"` wins, and the tools stay the set's | yes |
| The README names the set's versions | The README's set's versions | `README.md`, **Installing with nix**, after boom's drive variable: it names `services.flume.settings.set` and `[set]`, the set's version and each tool's, that flume host tells the cloud, and that a Mac set up by the install alone gives none | yes |

`nix:test` and `nix:typecheck` hold every case. `nix:test` was replayed from a passing run with the same inputs.

`CLAUDE.md` and `openspec/config.yaml`'s `context` say the same thing, and cite `flume-reads-the-sets-versions-from-its-managed-layers-set-table`.

Notes that do not block:

- The test for *A host's own set version* passes whenever reading `settings.set` fails. It does not match Nix's conflict message. Because the case with the switch reads `settings.set` cleanly, only the host's conflicting value can cause the failure.
- *No set's versions without Flume* is tested with the set's switch on, which is the case the scenario names. With the switch off and Flume off, nothing imports a definition.
- The claim this change relies on, `flume-reads-the-sets-versions-from-its-managed-layers-set-table`, has no accepted version. Its newest version, `d6f5444a45e9`, is still proposed from Flume's change. The design names this.
