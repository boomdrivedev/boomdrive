# Each tool's version in the set and the least version the set runs with,
# for one system, given the flake's packages: for each tool that
# least-versions.nix names, `version`, the version of the set's package of
# that name for the system, or null where the set holds none, and `least`,
# the one least-versions.nix names. A release's notes name them
# (each-release-names-each-tools-least-version). It is one file because
# two read it: flake.nix's lib.versions, for each system, and the modules'
# set-versions.nix, for the host's, which gives Flume each tool's version, so
# the two never differ, and a tool that joins the set joins both in one
# change (design Decision 3 of the change
# the-set-tells-flume-host-its-version-and-each-tools). The system's
# packages are read through modules/set.nix, which fails for a system the
# flake gives none for, naming those it gives.
{
  lib,
  packages,
  system,
}:
let
  set = import ./modules/set.nix { inherit lib packages system; };
in
builtins.mapAttrs (tool: least: {
  version = set.${tool}.version or null;
  inherit least;
}) (import ./least-versions.nix)
