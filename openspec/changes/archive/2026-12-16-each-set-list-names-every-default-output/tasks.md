# Tasks

One agent works these in order. Each comment says its point or names the
claims it rests on (`a-code-comment-says-its-point-or-names-a-claim`).
No commit of the change carries a `Host-move` footer: no host takes a
step by hand.

## 1. Each list names each package's default outputs

- [x] 1.1 `nix/set-list.nix` makes one system's list from its packages:
  each package's default outputs, as Nix picks the outputs of a flake's
  package whose installable names none, each path once, sorted, one to
  a line, each line ended by a newline. `flake.nix`'s `lib.setLists`
  gives its text for each system where `self` names a commit, and the
  comments of both cite timber's spec `nix-cache-target` for what a list
  holds. `nix/tests/set-lists.nix`'s case *A package's default outputs*
  holds a stdenv derivation of `bin`, `out`, `man` and `dev`, its `dev`
  and a bare derivation of `lib` and `out`, and *Each system's list*
  holds each system's text to the maker's. True when the scenarios of
  the requirement *The flake lists each system's store paths* hold and
  `sluice exec main -- moon run nix:test` passes.
- [x] 1.2 The specs `binary-cache` and `merge-gate` cite timber's spec
  `nix-cache-target` for what a list holds, and define no list of their
  own. Check: `devenv shell -- moon run root:changes`.
