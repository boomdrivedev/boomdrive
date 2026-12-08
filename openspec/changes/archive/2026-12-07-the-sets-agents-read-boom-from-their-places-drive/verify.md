# Verify: the-sets-agents-read-boom-from-their-places-drive

Verified on `change/the-sets-agents-read-boom-from-their-places-drive` at
`b67feacc`, cut from `bolt/the-sets-agents-read-boom-from-their-drive` at
`14804e76`.

## The whole checks

`sluice exec main -- moon run :#check-static :#check-fast`, run once: **pass**,
exit 0, `Tasks: 41 completed (10 cached)` in 2m 50s.

- Every crate's format, lint, type check and tests: `boomdrive:test` 878 of 878
  passed; `boomdrive-control`, `boomdrive-crew` and `boomdrive-hosted` each
  passed.
- The flake: `nix:format`, `nix:lint`, `nix:typecheck`, `nix:test` and
  `nix:mac-sh` passed. `nix:test` replayed a pass recorded for its key,
  `f2deaa76`, whose inputs are this tree's.
- The root: `root:format`, `root:toolchain`, `root:specs`, `root:changes`,
  `root:commits`, `root:versions`, `root:releases`, `root:install` and
  `root:workflow` passed.
- The site, `site:check`, `site:build`, `site:test` and `site:workflow`, the
  site's address, `site-address:format`, `lint`, `typecheck` and `test`, and
  `models:typecheck` passed.

## OpenSpec

- `openspec instructions apply --change the-sets-agents-read-boom-from-their-places-drive --json`:
  `state` is `all_done`, the 8 tasks each `done`.
- `openspec validate the-sets-agents-read-boom-from-their-places-drive --strict`:
  `Change 'the-sets-agents-read-boom-from-their-places-drive' is valid`.

## The tasks against the work

- **1.1** `flake.nix` names `github:boomdrivedev/flume/v0.48.0`, and the lock
  moves the `flume` node alone. `v0.48.0` is Flume's newest release, and its
  `crates/flume-core/src/settings.rs` reads `drive_variables`; `v0.47.0`'s does
  not. The notes of `v0.46.1`, `v0.47.0` and `v0.48.0` ask no host's step and
  mark no breaking change, so no `Host-move` footer is owed for the move.
- **1.2** `nix/least-versions.nix` names Flume `0.48.0`. boom's least version
  is `0.37.0`, which the bolt already held (`fix(nix): the set takes boom
  v0.37.0`) when this change was cut: it is past `0.31.0`, the first boom that
  reads `BOOM_DRIVE`, so the design's Decision 6 holds without lowering it, as
  commit `1b96e9d0` says.
- **1.3** `Cargo.toml`'s comment names `5d17713` as the revision of Flume
  `v0.46.0`, the runner's least Flume. No revision, crate or lock moves.
- **2.1** `nix/modules/drive-variables.nix` sets
  `services.flume.settings.agents.drive_variables = lib.mkDefault [ "BOOM_DRIVE" ]`
  under `lib.mkIf config.services.boom.enable`, and nothing else. Its header
  cites the four claims the task names. `darwin.nix` and `nixos.nix` import it
  beside `./collector.nix`. Commit `cd2c0b04` carries the task's `Host-move`
  footer word for word.
- **2.2** `nix/tests/drive-variables.nix`, listed in `nix/tests/default.nix`,
  gives the six cases, each on nix-darwin and on NixOS.
- **2.3** `nix:format` and `nix:lint` pass.
- **3.1** The README's **Installing with nix**, `CLAUDE.md` and
  `openspec/config.yaml`'s `context` say it, beside boom's switch, citing
  `flumes-agents-take-booms-drive-variable-where-boom-is-on`.
- **4.1** `root:changes` passes.

## The delta's requirements against the work

| Requirement and scenario | Met by |
|---|---|
| Where boom is on, Flume's agents take `BOOM_DRIVE`: *boom's drive with the set's switch* | `withSwitch` in `nix/tests/drive-variables.nix`: the set's system with boom on gives `{ drive_variables = [ "BOOM_DRIVE" ]; }` and fails no assertion |
| *boom's drive without the set's switch* | `withoutSwitch`: Flume and boom on, the set's switch off, the same table, no assertion failed |
| Without boom, no drive variable: *No drive variable with the set's switch alone* | `switchAlone`: Flume's `settings.agents` is `null` |
| A host's own list wins whole: *A host's own drive variables* | `ownList [ "TIMBER_DRIVE" ]` |
| *A host that gives no drive variable* | `ownList [ ]` |
| *A host's other key of the agents table* | `otherKey`: `{ drive_variables = [ "BOOM_DRIVE" ]; keep_open = "2h"; }` |
| The README names the agents' drive variable: *The README's drive variable* | README, **Installing with nix**: names `services.flume.settings.agents.drive_variables` and `BOOM_DRIVE`, says a host's own list replaces the set's whole, and says Flume refuses each stage of an account whose `env` gives `BOOM_DRIVE` |

The list is given at `lib.mkDefault`, so a host's list replaces it rather than
joining it (design Decision 3), and the module gives no other key of Flume's
`agents`. Each case passes in `nix:test`.

## Boom

The design's decision is proposed as
`flumes-agents-take-booms-drive-variable-where-boom-is-on`, version
`289253145fa8`, in entry 3414; no version is accepted yet. Nothing in this
change departs from an accepted claim.

## Outcome

The whole checks pass and the work holds: the change is archived.
