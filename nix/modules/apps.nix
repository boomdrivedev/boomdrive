# The apps the Boomdrive module installs with the set's switch, which no tool's
# own module installs, and its own options for them: herdr and the
# plugins its activation links, Ghostty and the Boomdrive launcher, since
# neither herdr nor Ghostty gives a nix-darwin or NixOS module, and the
# launcher is this flake's. worktrunk's `wt`, which sluice's worktree
# driver calls, is installed the same way, since worktrunk gives
# no nix-darwin or NixOS module either. Each package is the set's for the
# host's system by default, so it is the path the family's cache holds
# whatever nixpkgs the host runs
# (the-set-reaches-a-host-from-the-familys-cache); a host's own replaces
# it, and `null` installs none. Each is turned on by a switch of its own,
# `services.boomdrive.<tool>.enable`, which the set's switch turns on by
# default, and goes in the system profile wherever its switch is on, with
# the set's switch or without, so a host without the set's switch takes
# the ones it turns on and nothing else
# (each-tool-of-the-set-has-a-switch-of-its-own).
# The plugins are linked by the platform's activation, darwin.nix's and
# nixos.nix's, with herdr's own command, after it writes herdr's
# configuration, which starts each pane's shell in login mode, as the
# set's user, where their home has none
# (the-set-starts-herdrs-pane-shells-in-login-mode). Where herdr is
# turned on, Flume's module is told herdr, its `host.multiplexer`, and
# where Ghostty is, Ghostty, its `host.terminal_app`, each by default, so
# a host's own wins,
# with the set's switch or without, and whether or not the host keeps the set's
# herdr and Ghostty. The plugins' default is the set's plugin of each tool
# the set installs, each only beside the set's own build of it: Flume's,
# sluice's and timber's, each where its tool is on, with the set's switch or
# without (plugins-come-from-the-tools-flake). timber, which delivers what the
# merge queue lands, comes by its own module, which flake.nix imports and
# tools.nix turns on with the set's switch; its herdr
# plugin is linked here with Flume's and sluice's, and the modules write
# no file of timber's and start no `timber serve`, which is timber's own.
# Rex, the other terminal Flume carries a profile for and drives from the
# PATH, is installed the same way, by a switch of its own, the set's at
# the release Flume's tree locks; Rex's own NixOS module, which runs Rex's
# server as a service, is not taken, and nix-darwin has none. The modules
# name Rex in no setting of Flume's, whose terminal stays the host's to
# choose, write no file of Rex's and start no server of it
# (each-tool-of-the-set-has-a-switch-of-its-own). Rollway, the family's
# planning tool, which runs on each host as a command line
# (rollway-runs-on-hosts-and-in-the-cloud-and-never-in-ci), is installed
# the same way, by a switch of its own, since its flake gives no module of
# its own; the modules start no service of Rollway's, run nothing of it at
# activation, write no file of it and give no tool a setting of it
# (each-tool-of-the-set-has-a-switch-of-its-own). The launcher is the
# set's own, `Default stream` alone, since the set holds no drive to make
# an entry for (a-host-has-no-runner); a host makes its own entries by the
# set's launcher's override, made with the set's own nixpkgs, so its
# compiled menu is the set's
# (the-set-reaches-a-host-from-the-familys-cache).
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

  # A package the host installs where its switch is on: the set's `name`
  # by default.
  installed =
    name: description:
    mkOption {
      type = types.nullOr types.package;
      default = set.${name};
      defaultText = setText name;
      inherit description;
    };

  # Whether the set installs a tool of its own module, `name`, as its own
  # build: the tool's module on with the set's package.
  tools = name: config.services.${name}.enable && config.services.${name}.package == set.${name};

  # A tool's switch, on by default with the set's switch, a host's own value
  # winning, with the set's switch or without
  # (each-tool-of-the-set-has-a-switch-of-its-own).
  switch =
    what:
    mkOption {
      type = types.bool;
      default = cfg.enable;
      defaultText = lib.literalExpression "config.services.boomdrive.enable";
      description = "Whether to install ${what}, its `package`, with the set's switch or without: on by default where `services.boomdrive.enable` is, so a host without the set's switch turns it on here, and off installs none of it.";
    };

  # A tool's package in the system profile where its switch is on and the
  # package is not `null`.
  installing =
    tool:
    lib.mkIf cfg.${tool}.enable {
      environment.systemPackages = lib.optional (cfg.${tool}.package != null) cfg.${tool}.package;
    };
in
{
  options.services.boomdrive = {
    herdr = {
      enable = switch "herdr, write its configuration where the set's user has none, and link its plugins";
      package = installed "herdr" "herdr, the multiplexer Flume's terminal profile runs, installed where `services.boomdrive.herdr.enable` is on, with the set's herdr configuration, `[terminal] shell_mode = \"login\"`, written to the set's user's `~/.config/herdr/config.toml` where they have none, and running each plugin's link; a host's own replaces it, and `null` installs none, writes no configuration and links no plugin.";
      plugins = mkOption {
        type = types.listOf types.package;
        # The set's plugin of each tool the set installs, beside the set's own
        # build of it, so the plugin linked is built from the same pin as the
        # command line installed (plugins-come-from-the-tools-flake). Two
        # derivations are equal by their `outPath`.
        default =
          lib.optional (tools "flume") set.flume-herdr-plugin
          ++ lib.optional (tools "sluice") set.sluice-herdr-plugin
          ++ lib.optional (tools "timber") set.timber-herdr-plugin;
        defaultText = lib.literalExpression ''
          let
            set = boomdrive.packages.''${pkgs.stdenv.hostPlatform.system};
            tool = name: config.services.''${name}.enable && config.services.''${name}.package == set.''${name};
          in
          lib.optional (tool "flume") set.flume-herdr-plugin
          ++ lib.optional (tool "sluice") set.sluice-herdr-plugin
          ++ lib.optional (tool "timber") set.timber-herdr-plugin
        '';
        description = "The herdr plugins each activation links, in order, with herdr's own `herdr plugin link`, as the set's user, wherever `services.boomdrive.herdr.enable` is on, with the set's switch or without. By default, the set's plugin of each tool the set installs, each only beside the set's own build of it: Flume's, sluice's and timber's where that tool's module is on with the set's package. A host that runs its own build of a tool and wants its pane lists its own build's plugin here, and a list given is linked as given. A relink enables a plugin the person disabled, so a host that wants one off leaves it out; one left out stays linked until `herdr plugin unlink`.";
      };
    };
    rex = {
      enable = switch "Rex";
      package = installed "rex" "Rex, the terminal Flume's Rex profile drives from the PATH, installed where `services.boomdrive.rex.enable` is on, at the release Flume's tree locks; a host's own replaces it, and `null` installs none. Which terminal Flume opens stays the host's Flume settings: the modules name Rex in none.";
    };
    ghostty = {
      enable = switch "Ghostty";
      package = installed "ghostty" "Ghostty, the terminal app Flume's window profile opens, installed where `services.boomdrive.ghostty.enable` is on; a host's own replaces it, and `null` installs none.";
    };
    worktrunk = {
      enable = switch "worktrunk";
      package = installed "worktrunk" "worktrunk's `wt`, which sluice's worktree driver calls, installed where `services.boomdrive.worktrunk.enable` is on; a host's own replaces it, and `null` installs none.";
    };
    rollway = {
      enable = switch "Rollway";
      package = installed "rollway" "Rollway's `rollway`, the family's planning tool, which runs on each host as a command line, installed where `services.boomdrive.rollway.enable` is on; it starts no service and runs nothing at activation. A host's own replaces it, and `null` installs none.";
    };
    launcher.enable = switch "the Boomdrive launcher";
    launcher.package = mkOption {
      type = types.nullOr types.package;
      default = set.boomdrive-launcher;
      defaultText = setText "boomdrive-launcher";
      description = "The Boomdrive launcher, which runs `flume open`: `Boomdrive` in /Applications/Nix Apps on macOS, a menu-bar app, and the desktop's applications on Linux, installed where `services.boomdrive.launcher.enable` is on. By default it is the set's own, with the one entry `Default stream`. A host makes its own entries by the set's launcher's override, `boomdrive.packages.\${pkgs.stdenv.hostPlatform.system}.boomdrive-launcher.override { drives = [ { drive = \"home\"; session = \"home\"; } ]; }`, given here; a host's own replaces it, installed as given, and `null` installs none.";
    };
  };

  # Each tool's install reads its own switch
  # (each-tool-of-the-set-has-a-switch-of-its-own).
  config = lib.mkMerge [
    (installing "herdr")
    (installing "rex")
    (installing "ghostty")
    (installing "worktrunk")
    (installing "rollway")
    (installing "launcher")

    # Flume's terminal and window, each where its tool is turned on, with
    # the set's switch or without. `terminal` is the word a host wrote before for
    # `multiplexer`, which Flume reads as it and refuses beside it, so where
    # the host gives it no `multiplexer` is set. Flume's module declares no
    # `terminal`, so the condition reads no definition it guards.
    (lib.mkIf cfg.herdr.enable {
      services.flume.settings.host.multiplexer = lib.mkIf (
        !(config.services.flume.settings.host ? terminal)
      ) (lib.mkDefault "herdr");
    })
    (lib.mkIf cfg.ghostty.enable {
      services.flume.settings.host.terminal_app = lib.mkDefault "ghostty";
    })
  ];
}
