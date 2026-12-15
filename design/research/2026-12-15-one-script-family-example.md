# One script runs a claim from Boom to main: what the set's tools take

Research for the change `one-script-shows-claims-planned-launched-and-merged`
(source: `boomdrive-is-the-familys-distribution@5620bc5d4d8f`), read from each
tool's tree at the tag the set's `flake.lock` pins: boom `v0.39.0`, Rollway
`v0.2.2`, Flume `v0.55.0`, sluice `v0.133.0`. Citations are `path:line` in
that tool's tree at that tag.

## The blocker: no tool of the set takes a plain SSH key

The brief has a throwaway SSH key accept the claim and answer the proposal.
Neither boom nor Rollway takes one.

- boom registers only `sk-ssh-ed25519@openssh.com` and
  `sk-ecdsa-sha2-nistp256@openssh.com` (`crates/judge/src/sign.rs:18-21`,
  `check_key_type` at `238-248`), checked at `boom init` and `boom register`
  before anything is signed (`crates/judge/src/judge.rs:877-880`). Its test
  `a_plain_key_file_is_refused` holds `boom init` with a plain key to exit 2
  with no store (`crates/boom/src/tests/persons.rs:65-91`). Every signature
  must carry the user-presence flag (`crates/judge/src/sign.rs:293-304`), so
  an `-sk` key made with `-O no-touch-required` is refused too. boom's newest
  tag, `v0.43.3`, still refuses `ssh-ed25519`
  (`crates/boom/src/tests/signatures.rs:55`).
- Rollway refuses a plain key before it signs (`crates/rollway/src/commands/answer.rs:116-121`;
  weir-sign `keygen.rs:50-56`, `key.rs:148-155`) and requires user presence.
  Rollway's `main` still refuses `ssh-ed25519` (`crates/rollway/src/sign.rs:291`).
- The accepted decision
  `timbers-key-store-decides-which-key-signs-and-an-ssh-key-is-the-fallback@c47c0f04b190`
  (the person, 2026-12-14) has an open tool take any SSH key its settings
  name, checked against an allowed-signers file, each act marked when no
  touch signed it. No release of boom or Rollway builds it yet.

A software security key (OpenSSH's `sk-dummy.so`, or a stand-in
`ssh-keygen`) would sign with the presence flag set and no person present,
which is the mark the decision keeps honest, so it is no way round.

## boom, on the drive `local`

- `boom init --person <p> --key <k>`; `--json` gives `boom-init/1`
  (`crates/boom/src/cli.rs:154-161`, `1979-2071`).
- An agent's proposal: `boom propose invariant <name> "<statement>" --provenance <text>`,
  with no `--key` (`cli.rs:2373-2382`, `2641-2646`); a person's own proposal
  cannot be accepted by them (`crates/judge/src/judge.rs:2171`). `--json`
  gives `boom-propose/2` with `.version`, 12 hex digits (`cli.rs:2745-2768`).
- `boom accept <name>@<version> --key <k>` (`cli.rs:374-394`).
- No repository needs registering; `BOOM_REPOSITORY`, where set to a name the
  store does not register, refuses the proposal (`crates/boom/src/repository.rs:86-92`).
- The store is `$XDG_DATA_HOME/boom/stores/boom_<drive>/`; settings are
  `$XDG_CONFIG_HOME/boom/config.toml` (`crates/boom/src/store.rs:226-265`,
  `crates/boom/src/settings.rs:37-45`). The drive `local` starts no
  `boom host` and reads no network (`crates/boom/src/host.rs:204-206`). The
  caller's `BOOM_DRIVE` must be unset or overridden with `--drive local`.

## Rollway, on the drive `local`

- `rollway --json propose <draft.json>` gives `{"proposal": <32 hex>}`
  (`crates/rollway/src/commands/propose.rs:84-93`). A draft:

  ```json
  {"bolts":[{"repository":"example/shop","name":"<bolt>","goal":"<goal>"}],
   "units":[{"repository":"example/shop","bolt":"<bolt>","name":"<unit>",
             "kind":"<kind>","words":"<words>","points":1,
             "claims":["<claim>@<version>"]}]}
  ```

  (`crates/rollway/src/draft.rs:24-66`; `repository` is `owner/name`,
  `schema/v1/shared.schema.json:10-15`; points are Fibonacci,
  `crates/rules/src/judge.rs:457-464`). Rollway reads no Boom store: the
  claim is checked by its form alone.
- `rollway approve <proposal> --key <k>` (`crates/rollway/src/main.rs:68`,
  `97-108`); no member ledger is read at `v0.2.2` (`answer.rs:87-97`).
- `rollway --json plan` gives each bolt's units with `name`, `kind`,
  `words` and `state: "queued"`, and names no branch or launch
  (`crates/rollway/src/commands/plan.rs:48-73`, `162-178`): a script builds
  the `flume launch` from them.
- The store is `$XDG_STATE_HOME/rollway/stores/rollway_<drive>/`, no
  resident, no sync on `local` (`crates/rollway/src/store/open.rs:44-69`).

## Flume

- Every command but `flume host` needs a `flume host` answering on
  `/private/tmp/flume-<uid>/host-<sha1 of the state folder>.sock`
  (`crates/flume/src/commands/mod.rs:710-727`; `served.rs:268-322`). A
  script starts its own, `flume host --every 2s`, against a throwaway
  `XDG_STATE_HOME`, and stops it with SIGTERM (`resident.rs:1442-1673`).
- `[host] multiplexer` defaults to `printed`: Flume prints each start's line
  in `status.places[].agent.printed` and runs nothing (`printed/mod.rs:1-115`).
  No herdr is needed.
- A command stage is a statechart state `machine = "command"` with
  `params = { command = [...] }`; it is delivered once it exits 0 with a
  commit made (`kinds.mdx:679-735`; `command.rs:292`). Readiness,
  `sluice equip`, runs under `$SHELL -l` with a scrubbed environment
  (`git_worktree/mod.rs:125-178`), so the script points `SHELL` at a login
  shell of its own.
- The default branch comes from `refs/remotes/origin/HEAD` alone
  (`git.rs:522-539`); `[profiles] merge_queue = "sluice"` in
  `.config/flume.toml` lands a kind that `lands = true`.
- The stand-in, `flume-stand-in` (feature `tools`), ships in no package or
  release (`crates/flume/Cargo.toml:116-127`; `nix/packages/flume.nix:36-41`);
  this tree builds it in `nix/boot-stand-in.nix`. Named `claude`, first on
  `PATH`, with `STAND_IN_SCRIPT` its acts.
- `flume wait <place> --stage <name>` and `--submission` wait for delivered
  and landed (`commands/mod.rs:303-344`). Under `printed`, a real `claude`
  meets Claude Code's folder-trust question with no profile to answer it.
- The caller's `FLUME_*`, `CLAUDE*`, `HERDR_*`, `REX_*`, `SLUICE_*` and
  `STAND_IN_*` must be stripped (`crates/flume/tests/profiles/tools/walk.rs:80-94`).

## sluice

- The least policy: `[tests] runner = "command"`, `command = "<one string>"`,
  `[branches.main] remote = "origin"` (`crates/sluice/src/profiles/checks.rs:742-747`,
  `907-913`, `2062-2110`). No moon, forge or token.
- No daemon is needed: a write starts the host process
  (`host_process/client.rs:503-584`); reads do not. State is
  `$XDG_STATE_HOME/sluice`, the socket hashed from it
  (`host_process/mod.rs:197-247`).
- sluice fetches origin, runs the command, and pushes main with a lease
  (`profiles/pushed_refs/transport.rs:34-72`). Once Flume claims a place, a
  hand-run `sluice submit` is refused with exit 7 (`host_process/claims.rs:248-359`):
  Flume submits. The model is the test `sluice_submit_lands_on_the_remote`
  (`crates/sluice/tests/end_to_end/remote.rs:923-1022`).
- The origin's HEAD must name `main` (`pushed_refs.rs:242-271`), and the
  main checkout is left detached once the policy is pushed.
