# Proposal

## Why

Each `set-<system>` list named the main output of each package alone,
the `outPath` of each package of `packages.<system>`. A host that
installs a package takes all of its default outputs from the family's
cache, and `nix build` prints each of them. timber's `nix_cache` target
makes every package of `packages.<system>` with one `nix build
--print-out-paths`, and refuses the version where the made paths are not
the list's, naming the first path that differs (timber's spec
`nix-cache-target`, *Apply with a build makes every package of the
attribute for the machine's system* and *Apply with a build pushes only
the version's list, made*). So a list of main outputs leaves part of a
package unchecked, and timber's check refuses it.

boomdrive-design's ruling on batch 268: each list names every output
that a host's install of a package takes, its default outputs, each path
that `nix build` prints for it, not the main output alone. timber's spec
states what a list holds. This change cites it and defines no list of
its own.

The set already has such a package. On `aarch64-darwin` the set's
Ghostty is nixpkgs' `ghostty-bin`, whose `meta.outputsToInstall` is
`out`, `man`, `shell_integration` and `terminfo`. Nix 2.34.8's `nix
build --dry-run --json .#packages.aarch64-darwin.ghostty` prints those
four outputs. The list named `out` alone, so timber's check would refuse
each `aarch64-darwin` apply, naming Ghostty's `man`.

## What Changes

- **Each list names each package's default outputs.** A new file,
  `nix/set-list.nix`, makes one system's list from its packages. It
  reads each package's default outputs as Nix picks the outputs of a
  flake's package where the installable names none. `lib.setLists`
  gives its text for each system, so the flake defines the list in one
  file.
- **The nix project's test holds it.** A package of several default
  outputs, a test derivation of nixpkgs' stdenv with the outputs `bin`,
  `out`, `man` and `dev`, puts each of its default outputs, `bin` and
  `man`, on its list, and none of its other outputs. A package that
  names one output and a bare derivation each put one path. Each
  system's list is the maker's list of the system's packages.
- The comments of `flake.nix` and the specs `binary-cache` and
  `merge-gate` cite timber's spec for what a list holds.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `binary-cache`: each system's list holds the paths that timber's
  `nix_cache` target makes of the system's packages, as timber's spec
  `nix-cache-target` states them, and the test proves a package of
  several default outputs.
- `merge-gate`: `nix:set-lists` writes those lists, citing timber's
  spec.

## Impact

- Files: `nix/set-list.nix`, `flake.nix`, `nix/tests/set-lists.nix`, and
  the specs `binary-cache` and `merge-gate`.
- `dist/set-aarch64-darwin` gains three lines: the `man`,
  `shell_integration` and `terminfo` outputs of the set's Ghostty. The
  Linux lists do not change: nixpkgs' `ghostty` installs `out` alone,
  and every other package of the set has one output.
- Nothing reads the lists yet. No host takes a step by hand, and no
  commit of the change carries a `Host-move` footer.
