# Each input's ref in flake.nix against the one flake.lock locks for it,
# and each tool of the set named by a version tag, a beta's with its
# prerelease, Flume, sluice, herdr, worktrunk, timber, boom, headwater and
# Rollway, and each input taken from an address, as sluice's and timber's
# files are, against the address the lock locks
# (the-flakes-set-is-each-tool-at-a-release-tag,
# the-gate-proves-the-flakes-set-with-its-own-binaries). An input named by
# a commit is locked by its `rev`. Each failure names the input and both
# refs, or both addresses.
{ lib }:
inputs: lock:
let
  tagOf = import ../packages/tag.nix { inherit lib; };
  roots = lock.nodes.${lock.root}.inputs;
  show = ref: if ref == null then "no ref" else ref;

  ofInput =
    name: input:
    let
      named = tagOf (input.url or "");
      original = lock.nodes.${roots.${name}}.original;
      locked = original.ref or original.rev or null;
    in
    if !(roots ? ${name}) then
      [ "${name}: flake.nix names it, and flake.lock locks no such input" ]
    else
      lib.optional (
        named != locked
      ) "${name}: flake.nix names ${show named}, and flake.lock locks ${show locked}"
      ++ lib.optional (
        original ? url && original.url != input.url or null
      ) "${name}: flake.nix names ${show (input.url or null)}, and flake.lock locks ${original.url}"
      ++ lib.optional (
        builtins.elem name [
          "boom"
          "flume"
          "headwater"
          "herdr"
          "rollway"
          "sluice"
          "timber"
          "worktrunk"
        ]
        && builtins.match "v[0-9]+\\.[0-9]+\\.[0-9]+(-[0-9A-Za-z.-]+)?" (show named) == null
      ) "${name}: flake.nix names it by ${show named}, which is no version tag";
in
lib.concatLists (lib.mapAttrsToList ofInput inputs)
