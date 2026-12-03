# The family-packages spec's cases on boom's Claude Code plugin in the set
# (design Decisions 1 and 7 of the change
# the-set-turns-boom-on-with-its-own-switch), for each system the flake
# gives: "boom's plugin from boom's pin" and "A plugin other than its
# boom". The plugin is boom's flake's own, from the tag the set's boom is
# of, at boom's version (plugins-come-from-the-tools-flake;
# a-boom-release-is-a-tag-on-a-release-commit-and-its-flake-gives-boom-and-its-plugin-at-one-version).
# Each case reads the packages' versions and paths and builds nothing.
t:
let
  inherit (t) inputs lib outputs;

  # A check's failures over each system's packages.
  each = check: lib.concatMap (system: check system outputs.packages.${system}) t.systems;

  # boom's plugin against boom: one failure where the plugin's version is
  # not boom's, naming both.
  pluginHeld =
    { boom, plugin }:
    t.expect (
      plugin.version == boom.version
    ) "boom-claude-plugin says ${plugin.version}, and the set's boom is ${boom.version}";

  # A package of no build, giving its version alone.
  pkgs = inputs.nixpkgs.legacyPackages.x86_64-linux;
  versioned = name: version: pkgs.runCommand "${name}-${version}" { inherit version; } "";
in
{
  "boom's plugin from boom's pin" = each (
    system: packages:
    let
      plugin = packages.boom-claude-plugin;
      own = inputs.boom.packages.${system}.boom-claude-plugin;
    in
    t.expect (
      plugin.drvPath == own.drvPath
    ) "packages.${system}.boom-claude-plugin is not boom's flake's packages.${system}.boom-claude-plugin"
    ++ pluginHeld {
      inherit (packages) boom;
      inherit plugin;
    }
  );

  "A plugin other than its boom" =
    let
      found = pluginHeld {
        boom = versioned "boom" "0.30.0";
        plugin = versioned "boom-claude-plugin" "0.29.3";
      };
    in
    t.expect (
      builtins.length found == 1
      && builtins.all (word: lib.hasInfix word (builtins.head found)) [
        "boom-claude-plugin"
        "0.29.3"
        "0.30.0"
      ]
    ) "a boom plugin saying 0.29.3 beside a boom of 0.30.0 gives ${builtins.toJSON found}";
}
