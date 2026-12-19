# The cases on boom's Claude Code plugin in the set, for each system the
# flake gives: boom's plugin from boom's pin, and a plugin other than its
# boom. The plugin is boom's flake's own, from the tag the set's boom is of,
# at boom's revision, since boom's plugin names no version and the set's
# boom names the one its `withVersion` gives it
# (plugins-come-from-the-tools-flake;
# a-boom-version-is-a-tag-on-the-commit-main-landed-and-its-flake-gives-boom-and-its-plugin-at-one-revision).
# Each case reads the packages' revisions and paths and builds nothing.
t:
let
  inherit (t) inputs lib outputs;

  # A check's failures over each system's packages.
  each = check: lib.concatMap (system: check system outputs.packages.${system}) t.systems;

  # boom's plugin against boom: one failure where the plugin's revision
  # is not boom's, naming both.
  pluginHeld =
    { boom, plugin }:
    t.expect (
      plugin.revision == boom.revision
    ) "boom-claude-plugin is of ${plugin.revision}, and the set's boom of ${boom.revision}";

  # A package of no build, giving its revision alone.
  pkgs = inputs.nixpkgs.legacyPackages.x86_64-linux;
  revised =
    name: revision: pkgs.runCommand "${name}-${revision}" { passthru = { inherit revision; }; } "";
in
{
  "boom's plugin from boom's pin" = each (
    system: packages:
    let
      plugin = packages.boom-claude-plugin;
      own = inputs.boom.packages.${system}.boom-claude-plugin;
    in
    t.expect (plugin.drvPath == own.drvPath)
      "packages.${system}.boom-claude-plugin is not boom's flake's packages.${system}.boom-claude-plugin"
    ++ pluginHeld {
      inherit (packages) boom;
      inherit plugin;
    }
  );

  "A plugin other than its boom" =
    let
      found = pluginHeld {
        boom = revised "boom" "c3f2f76";
        plugin = revised "boom-claude-plugin" "abbdb26";
      };
    in
    t.expect (
      builtins.length found == 1
      && builtins.all (word: lib.hasInfix word (builtins.head found)) [
        "boom-claude-plugin"
        "abbdb26"
        "c3f2f76"
      ]
    ) "a boom plugin of abbdb26 beside a boom of c3f2f76 gives ${builtins.toJSON found}";
}
