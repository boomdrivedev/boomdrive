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
# cache holds (the-set-reaches-a-host-from-the-familys-cache). The module
# starts no service of Rollway's, runs nothing of it at activation, writes
# no file of it and gives no tool a setting of it
# (each-tool-of-the-set-has-a-switch-of-its-own).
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
      description = "Rollway's `rollway`, the family's planning tool, which runs on each host as a command line, installed where `services.boomdrive.rollway.enable` is on; it starts no service and runs nothing at activation. A host's own replaces it, and `null` installs none.";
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
      description = "Rollway's Boomdrive plugin, which holds Flume's kinds of Rollway's, `plan` among them. By default, the set's `rollway-boomdrive-plugin` where `package` is the set's Rollway, and none where it is not; a host's own replaces it, and `null` gives none.";
    };
  };

  config = lib.mkIf cfg.rollway.enable {
    environment.systemPackages = lib.optional (cfg.rollway.package != null) cfg.rollway.package;
  };
}
