# Each tool's version in the set and the range of its versions the set
# runs with, for one system, given the flake's packages: for each tool that
# tool-requirements.nix names, `version`, the tag the set's own flake.lock
# pins the tool's input at, without its `v`, as pinned-tag.nix reads it,
# else, for a tool the lock pins by no tag or that is no input of it, the
# version of the set's package of that name for the system, or null where
# the set holds none; and `requires`, the range tool-requirements.nix
# names. Where an input of the tool holds another file than that lock
# names, `version` is null, whatever the package says, with a warning that
# names the input (tool-version.nix, whose answers `pins` holds for each
# system). A tool's version is the tag of its pin, never what its package
# names, since a tool's tree carries no version
# (the-set-gives-flume-its-versions-in-host-set;
# no-file-of-a-tree-carries-a-version). flake.nix's lib.versionsJson makes
# each release's versions.json from them, by versions-json.nix
# (each-release-names-each-tools-version-range). It is one file
# because two read it: flake.nix's lib.versions, for each system, and the
# modules' set-versions.nix, for the host's, which gives Flume each tool's
# version, so the two never differ, and a tool that joins the set joins
# both in one change (design Decision 3 of the change
# the-set-tells-flume-host-its-version-and-each-tools). The system's
# packages are read through modules/set.nix, which fails for a system the
# flake gives none for, naming those it gives.
{
  lib,
  packages,
  pins,
  system,
}:
let
  set = import ./modules/set.nix { inherit lib packages system; };
in
builtins.mapAttrs (
  tool: requires:
  let
    pin = pins.${system}.${tool};
  in
  {
    version =
      if pin.moved != [ ] || pin.version != null then pin.version else set.${tool}.version or null;
    inherit requires;
  }
) (import ./tool-requirements.nix)
