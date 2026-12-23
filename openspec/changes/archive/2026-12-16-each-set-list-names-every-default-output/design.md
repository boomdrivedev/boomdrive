# Design

## Context

See proposal.md for why. What shapes the approach:

- timber's spec `nix-cache-target` states what a list holds. Its apply
  makes every package of `<build>.<system>` with one `nix build
  --print-out-paths`, and the paths that Nix prints are the roots of
  every closure that the table names, as sets (*Apply with a build makes
  every package of the attribute for the machine's system*; *Apply with
  a build pushes only the version's list, made*). Its change's design
  says that this holds each package's default outputs, and that
  boomdrive's list names the same outputs. That requirement is on
  timber's `bolt/the-nix-cache-target-builds-the-versions-list`, from
  the archived change `the-nix-cache-target-makes-the-lists-paths-before-it-pushes`,
  and its decision is the proposed claim
  `the-nix-cache-target-makes-the-lists-paths-at-the-versions-revision`.
- `nix:set-lists` evaluates the flake and builds nothing
  (`the-flakes-merge-gate-builds-each-system-and-boots`), and `nix:test`
  proves `lib.setLists` offline, against a dummy store, as D1 of the
  archived change `the-flakes-checks-list-each-systems-store-paths`
  chose.
- Nix picks the outputs of a flake's package where the installable
  names none, as `nix build .#<name>` does: the one output that the
  package names by `outputSpecified`, as nixpkgs' `drv.dev` does, else
  its `meta.outputsToInstall`, else `out`. nixpkgs' stdenv fills
  `meta.outputsToInstall` with the first of `bin` and `out` that the
  package has, and `man` where it has one. Nix 2.34.8's `nix build
  --dry-run --json` answered so for each of the three, in a scratch
  flake on the lock's nixpkgs.

## Goals / Non-Goals

**Goals:**

- Each system's list names each path that `nix build` prints for each
  package of that system, as timber's spec states, and nothing else.
- The list's definition stays in timber's spec. boomdrive's files cite
  it.

**Non-Goals:**

- No change to `nix:set-lists`, its key, its inputs or the gate.
- No list of every output of a package. An output that no install
  takes, such as a `dev`, is not on the list, since `nix build` does not
  print it and timber's check would refuse it.
- Nothing about which commit's runner a list names, which the archived
  change left to the person.

## Decisions

### D1. One maker, `nix/set-list.nix`

`nix/set-list.nix` takes `lib` and one system's `packages`, and gives
the text: each package's default outputs, by Nix's pick, each path once,
sorted, one to a line, each line ended by a newline. `lib.setLists`
calls it for each system where the flake's `self` names a commit, as
before.

- Why: the test calls the same maker with packages of its own, so a
  package of several default outputs is proved without one in the set,
  and each system's list is proved to be the maker's.
- Not taken: `nix build --dry-run --json` in the task's script. It asks
  Nix itself, but it writes each derivation to the store and asks the
  substituters about the whole closure on every run, and only a run on
  the real store would show what it writes. D1 of the archived change
  turned down logic in the task's script for the same reason.
- Not taken: every output of each package, `package.outputs`. A host
  does not take an output that no install names, and timber's check
  refuses a path that Nix did not make.

### D2. The test proves each pick with packages of its own

`nix/tests/set-lists.nix`'s case *A package's default outputs* makes, of
the lock's nixpkgs for `x86_64-linux`, a stdenv derivation with the
outputs `bin`, `out`, `man` and `dev`. Its list is the paths of `bin`
and `man`, each hard-coded in the case by the output's name, and holds
neither `out` nor `dev`. The list of its `dev` is `dev`'s path alone,
and the list of a bare derivation of `lib` and `out` is `out`'s path
alone. The case first checks that nixpkgs' stdenv still names `bin` and
`man` to install, so a change of nixpkgs fails with that cause.

*Each system's list* holds that each line is a path of some output of
a package, that the text is the maker's of the system's packages, and
that the maker's text of the packages but `default` is the same text.
It counts no line for each package, since a package of several default
outputs gives several lines.

With a maker of main outputs alone, the new case fails three of its
expectations, naming `man` and the bare derivation's `out`.

## Risks / Trade-offs

- [Nix changes how it picks a package's default outputs.] → The maker
  follows Nix 2.34.8's pick. timber's apply runs `nix build`, so a list
  that differs is refused there, naming the first path, which is the
  check's point.
- [`dist/set-aarch64-darwin` gains three paths of Ghostty.] → They are
  the paths a host's install of Ghostty takes, which `nix build` prints.
  Nothing reads the lists yet.

## Migration Plan

Nothing moves on a host. The next run of `nix:set-lists` writes the new
lists.
