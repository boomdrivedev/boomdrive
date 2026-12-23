# The text of one system's list of the flake's store paths, from that
# system's packages. A list holds the paths that timber's nix_cache target
# makes for the system and checks against it, as timber's spec
# nix-cache-target states them: each path that `nix build
# --print-out-paths` prints for each package, its default outputs, which a
# host takes from the cache when it installs the package, and not its
# first output alone
# (the-familys-nix-cache-is-installations-of-the-flake-that-timber-applies).
# The maker reads a package's default outputs as Nix picks the outputs of
# a flake's package whose installable names none: the one output that the
# package names by `outputSpecified`, as nixpkgs' `drv.dev` does, else
# its `meta.outputsToInstall`, which nixpkgs' stdenv fills, else `out`.
# Each path once, sorted, one to a line, each line ended by a newline.
# flake.nix's lib.setLists gives the text.
{
  lib,
  packages,
}:
let
  outputsOf =
    package:
    let
      named =
        if package ? outputSpecified then
          lib.optionals (package.outputSpecified && package ? outputName) [ package.outputName ]
        else
          package.meta.outputsToInstall or [ ];
    in
    if named == [ ] then [ "out" ] else named;

  pathsOf = package: map (output: package.${output}.outPath) (outputsOf package);
in
lib.concatMapStrings (path: "${path}\n") (
  lib.sort (a: b: a < b) (lib.unique (lib.concatMap pathsOf (builtins.attrValues packages)))
)
