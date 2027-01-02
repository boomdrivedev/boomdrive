# What the Boomdrive module gives Flume's own module of the set's versions.
# Each machine tells the cloud, on each connection, the set's version that
# it runs and each tool's version, read with no network
# (each-machine-tells-the-cloud-its-sets-version-and-each-tools), and the
# set knows both, so it gives them through Flume's module option, and a
# host writes them nowhere
# (the-module-gives-each-tool-the-settings-the-set-knows). Flume reads
# them from its managed layer's `[set]`, which the set writes through
# `services.flume.settings.set`
# (flume-reads-the-sets-versions-from-its-managed-layers-set-table).
# Wherever Flume is on, with the set's switch or without, since a host
# that turns Flume on alone still runs the set's tools (design Decision 1
# of the change the-set-tells-flume-host-its-version-and-each-tools), and
# `services.boomdrive.version` holds the set's release tag, `set` is
# `version`, that tag without its `v`, since Flume's `[set]` takes a
# version that starts with a digit and the cloud shows the `v` (Decision
# 2), and `tools`, each tool of ../versions.nix for the host's system
# whose version is not null, mapped to that version, the tag the set's
# lock pins it at, so the tools and lib.versions never differ (Decision
# 3). A tool whose input holds another file than that lock names has no
# version, so `tools` leaves it out (../tool-version.nix). The flake that
# pins the set fills the option with lib.pinnedTag of
# its own lock, since a flake knows its revision and never its tag, and no
# file of the tree carries the set's version
# (the-set-gives-flume-its-versions-in-host-set;
# no-file-of-a-tree-carries-a-version). Where the option is null, as for a
# set a flake pins by a revision, no `set` is given, and flume host tells
# Flume's version alone. It is given at the modules' normal priority, so a
# host's own value that differs fails evaluation, as it misstates what the
# machine runs, and a host's `lib.mkForce` wins (Decision 4). With Flume
# off, no `set` is given. Nothing else: Flume's own module writes its file
# (each-tools-module-writes-its-own-file-from-one-option-per-key).
{ packages, pins }:
{
  config,
  lib,
  pkgs,
  ...
}:
let
  versions = import ../versions.nix {
    inherit lib packages pins;
    inherit (pkgs.stdenv.hostPlatform) system;
  };
in
{
  config = lib.mkIf (config.services.flume.enable && config.services.boomdrive.version != null) {
    services.flume.settings.set = {
      version = lib.removePrefix "v" config.services.boomdrive.version;
      tools = lib.filterAttrs (_: version: version != null) (
        builtins.mapAttrs (_: given: given.version) versions
      );
    };
  };
}
