# Every Claude Code session on the host loads the set's plugins
# (the-set-installs-its-plugins-into-claude-code-only-by-claude-codes-own-commands):
# what darwin.nix and nixos.nix give the step `activate.sh claude`, which
# they run as the set's user where the set's switch and Flume, with a
# package, are on.
#
# - `runs`: whether a system runs the step.
# - `pluginsOf`: the set's marketplace's plugins split into those the step
#   installs, each whose tool the host installs with a package, and those
#   it removes, the rest: `flume` by Flume's module, `sluice` and
#   `sluice-board` by sluice's, `crew` by crew's, `timber` by timber's, and
#   `worktrunk` by its switch.
# - `argumentsOf`: the step's arguments after `claude`: the host's
#   `flume`, the system's `jq`, the set's marketplace, the plugins to
#   install, then `--` and those to remove.
#
# This file writes nothing, and runs no `claude`.
{ lib, packages }:
let
  # A tool the host installs: its switch on, with a package.
  installs = tool: (tool.enable or false) && (tool.package or null) != null;
in
rec {
  runs = config: config.services.boomdrive.enable && installs config.services.flume;

  pluginsOf =
    config: market:
    let
      inherit (config) services;
      on = {
        flume = installs services.flume;
        sluice = installs services.sluice;
        sluice-board = installs services.sluice;
        crew = installs services.crew;
        timber = installs services.timber;
        worktrunk = installs services.boomdrive.worktrunk;
      };
      names = map (plugin: plugin.name) market.plugins;
    in
    {
      install = lib.filter (name: on.${name} or false) names;
      remove = lib.filter (name: !(on.${name} or false)) names;
    };

  argumentsOf =
    { config, pkgs }:
    let
      market =
        (import ./set.nix {
          inherit lib packages;
          inherit (pkgs.stdenv.hostPlatform) system;
        }).boomdrive-claude-plugins;
      plugins = pluginsOf config market;
    in
    [
      (lib.getExe' config.services.flume.package "flume")
      (lib.getExe pkgs.jq)
      "${market}"
    ]
    ++ plugins.install
    ++ [ "--" ]
    ++ plugins.remove;
}
