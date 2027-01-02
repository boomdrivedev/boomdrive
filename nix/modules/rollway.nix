# Rollway, the family's planning tool, which runs on each host as a
# command line (rollway-runs-on-hosts-and-in-the-cloud-and-never-in-ci),
# by a switch of its own, `services.boomdrive.rollway.enable`, which the
# set's switch turns on by default, a host's own value winning, with the
# set's switch or without (each-tool-of-the-set-has-a-switch-of-its-own).
# Where it is on, the module installs `package`, the set's Rollway by
# default, in the system profile, since Rollway's flake gives no module of
# its own; a host's own replaces it, and `null` installs none. Its
# `plugin`, Rollway's Boomdrive plugin, is the set's
# `rollway-boomdrive-plugin` by default only beside the set's own Rollway,
# so the plugin and the program its kinds run are one release, and none
# beside a host's own (plugins-come-from-the-tools-flake); a host's own
# replaces it, and `null` gives none (design Decisions 2 and 3 of the
# change the-host-holds-rollway-and-its-plan-kind). Each package is the
# set's for the host's system by default, so it is the path the family's
# cache holds (the-set-reaches-a-host-from-the-familys-cache).
#
# Where the switch is on with a Rollway and a plugin, the module gives
# Flume the source `rollway`, by default, so a host's own value wins: its
# `kinds_dir` names the plugin's kinds folder and it names no roles file,
# so Flume resolves `rollway/plan@<version>` from the plugin (design
# Decision 4; the-set-gives-rollways-plan-kind-to-flume-and-locks-no-kind;
# the-module-gives-each-tool-the-settings-the-set-knows). That source is
# the one setting of Rollway's the module gives any tool. Flume's module
# renders and links it, only where Flume's module is on; this module
# writes no file of Flume's or Rollway's itself
# (a-tools-file-is-written-only-by-its-own-module-by-hand-or-by-a-local-layer).
# It starts no service of Rollway's, whose server is servers.nix's from its
# first version with one, and runs nothing of it at activation
# (rollway-runs-on-hosts-and-in-the-cloud-and-never-in-ci), and it locks no
# kind: a person records `rollway/plan` in the host's lock with
# `flume kinds lock --host`, or a repository's lock records it, as the act
# of trust (design Decision 5; nothing-from-outside-runs-unlocked).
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

  # The plugin's kinds folder, the one that holds `plan@<version>/`, at the
  # plugin's top as Flume lays out a source, named here alone (design
  # Decision 4).
  kindsOf = plugin: "${plugin}/kinds";

  # Whether the module gives Flume the plugin: Rollway on with a package
  # and a plugin.
  giving = cfg.rollway.enable && cfg.rollway.package != null && cfg.rollway.plugin != null;
in
{
  options.services.boomdrive.rollway = {
    enable = mkOption {
      type = types.bool;
      default = cfg.enable;
      defaultText = lib.literalExpression "config.services.boomdrive.enable";
      description = "Whether to install Rollway, its `package`, with the set's switch or without: on by default where `services.boomdrive.enable` is, so a host without the set's switch turns it on here, and off installs none of it.";
    };

    package = mkOption {
      type = types.nullOr types.package;
      default = set.rollway;
      defaultText = setText "rollway";
      description = "Rollway's `rollway`, the family's planning tool, which runs on each host as a command line, installed where `services.boomdrive.rollway.enable` is on; it runs nothing at activation. A host's own replaces it, and `null` installs none.";
    };

    plugin = mkOption {
      type = types.nullOr types.package;
      # The set's plugin beside the set's own Rollway alone, so the plugin
      # is of the same pin as the Rollway installed. Two derivations are
      # equal by their `outPath`.
      default = if cfg.rollway.package == set.rollway then set.rollway-boomdrive-plugin else null;
      defaultText = lib.literalExpression ''
        if config.services.boomdrive.rollway.package == boomdrive.packages.''${pkgs.stdenv.hostPlatform.system}.rollway
        then boomdrive.packages.''${pkgs.stdenv.hostPlatform.system}.rollway-boomdrive-plugin
        else null
      '';
      description = "Rollway's Boomdrive plugin, which holds Flume's kinds of Rollway's, `plan` among them, and which the module gives Flume as the source `rollway`. By default, the set's `rollway-boomdrive-plugin` where `package` is the set's Rollway, and none where it is not; a host's own replaces it, and `null` gives none.";
    };
  };

  config = lib.mkMerge [
    (lib.mkIf cfg.rollway.enable {
      environment.systemPackages = lib.optional (cfg.rollway.package != null) cfg.rollway.package;
    })

    (lib.mkIf giving {
      services.flume.sources.rollway.kinds_dir = lib.mkDefault (kindsOf cfg.rollway.plugin);
    })
  ];
}
