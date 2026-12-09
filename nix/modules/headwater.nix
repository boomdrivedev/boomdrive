# headwater, by a switch of its own, `services.boomdrive.headwater.enable`,
# which the set's switch turns on by default, a host's own value winning,
# with the set's switch or without
# (each-tool-of-the-set-has-a-switch-of-its-own). Where it is on, the
# module installs `package`, the set's headwater by default, in the system
# profile; a host's own replaces it, and `null` installs none. Its
# `plugin`, headwater's Boomdrive plugin, is the set's
# `headwater-boomdrive-plugin` by default only beside the set's own
# headwater, so the plugin and the program it names are one release, and
# none beside a host's own (plugins-come-from-the-tools-flake); a host's
# own replaces it, and `null` gives none. headwater gives no module of its
# own, starts no service and runs nothing at activation, so it needs no
# user (design Decision 3). Each package is the set's for the host's
# system by default, so it is the path the family's cache holds
# (the-set-reaches-a-host-from-the-familys-cache).
#
# Where the switch is on with a headwater and a plugin, the module gives
# the plugin to millpond and to Flume, each by its own option and by
# default, so a host's own value wins (design Decision 4;
# the-set-gives-headwaters-plugin-to-millpond-and-flume-and-locks-no-kind):
# millpond's `declarations` name the plugin's `adapter.toml`, so the
# configuration millpond.nix renders declares the adapter `headwater`; and
# Flume's source `headwater` names the plugin's kinds folder and no roles
# file, so Flume resolves `headwater/bump@<version>` from the plugin
# (the-module-gives-each-tool-the-settings-the-set-knows). It writes no
# file of millpond's or Flume's itself: each is its own module's
# (a-tools-file-is-written-only-by-its-own-module-by-hand-or-by-a-local-layer).
# It locks no kind: a repository's chore or a person records
# `headwater/bump` in a lock, as the act of trust (design Decision 5;
# nothing-from-outside-runs-unlocked).
{ packages }:
{
  config,
  lib,
  pkgs,
  ...
}:
let
  inherit (lib) mkOption types;
  cfg = config.services.boomdrive;

  set = import ./set.nix {
    inherit lib packages;
    inherit (pkgs.stdenv.hostPlatform) system;
  };
  setText =
    name: lib.literalExpression "boomdrive.packages.\${pkgs.stdenv.hostPlatform.system}.${name}";

  # The plugin's kinds folder, the one that holds `bump@<version>/`, at the
  # plugin's top as Flume lays out a source, named here alone (design
  # Decision 2).
  kindsOf = plugin: "${plugin}/kinds";

  # Whether the module gives millpond and Flume the plugin: headwater on
  # with a package and a plugin.
  giving =
    cfg.headwater.enable && cfg.headwater.package != null && cfg.headwater.plugin != null;
in
{
  options.services.boomdrive.headwater = {
    enable = mkOption {
      type = types.bool;
      default = cfg.enable;
      defaultText = lib.literalExpression "config.services.boomdrive.enable";
      description = "Whether to install headwater, its `package`, and give its `plugin` to millpond and Flume, with the set's switch or without: on by default where `services.boomdrive.enable` is, so a host without the set's switch turns it on here, and off installs none of it.";
    };

    package = mkOption {
      type = types.nullOr types.package;
      default = set.headwater;
      defaultText = setText "headwater";
      description = "headwater, installed where `services.boomdrive.headwater.enable` is on; a host's own replaces it, and `null` installs none and gives millpond and Flume nothing of headwater's.";
    };

    plugin = mkOption {
      type = types.nullOr types.package;
      # The set's plugin beside the set's own headwater alone, so the plugin
      # is of the same pin as the headwater installed. Two derivations are
      # equal by their `outPath`.
      default = if cfg.headwater.package == set.headwater then set.headwater-boomdrive-plugin else null;
      defaultText = lib.literalExpression ''
        if config.services.boomdrive.headwater.package == boomdrive.packages.''${pkgs.stdenv.hostPlatform.system}.headwater
        then boomdrive.packages.''${pkgs.stdenv.hostPlatform.system}.headwater-boomdrive-plugin
        else null
      '';
      description = "headwater's Boomdrive plugin, which holds millpond's adapter `headwater` and Flume's kinds of headwater's. By default, the set's `headwater-boomdrive-plugin` where `package` is the set's headwater, and none where it is not; a host's own replaces it, and `null` gives none.";
    };
  };

  config = lib.mkMerge [
    (lib.mkIf cfg.headwater.enable {
      environment.systemPackages = lib.optional (cfg.headwater.package != null) cfg.headwater.package;
    })

    (lib.mkIf giving {
      services.boomdrive.millpond.settings.declarations = lib.mkDefault [
        "${cfg.headwater.plugin}/adapter.toml"
      ];
      services.flume.sources.headwater.kinds_dir = lib.mkDefault (kindsOf cfg.headwater.plugin);
    })
  ];
}
