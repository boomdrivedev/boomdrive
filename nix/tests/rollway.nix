# The cases on Rollway's Boomdrive plugin in the set: the set gives
# plugins/boomdrive of Rollway's tree at the tag the set pins, copied
# whole at the version the set gives Rollway, since Rollway's flake gives
# no package of the plugin at that tag and Rollway's package names no
# version (plugins-come-from-the-tools-flake;
# a-boomdrive-plugin-is-one-flake-across-the-tools; design Decision 1 of
# the change the-host-holds-rollway-and-its-plan-kind). The plugin holds
# Flume's kind `plan` in its kinds folder. Each case reads the packages'
# versions and paths and the tag's tree, and builds nothing. Rollway's
# module, nix/modules/rollway.nix, gives the plugin only beside the set's
# own Rollway (plugins-come-from-the-tools-flake; design Decision 3); each
# case of the module runs on nix-darwin and on NixOS, NixOS's with the
# set's user alice. The cases of Rollway's switch are apps.nix's.
t:
let
  inherit (t) inputs lib outputs;

  each = check: lib.concatMap (system: check system outputs.packages.${system}) t.systems;

  # Rollway's plugin against the version the set gives Rollway: one
  # failure where the plugin's version is not that version, naming both.
  pluginHeld =
    { version, plugin }:
    t.expect (
      plugin.version == version
    ) "rollway-boomdrive-plugin says ${plugin.version}, and the set's Rollway is ${version}";

  # The plugin as Rollway's tree holds it at the set's tag, and the kinds
  # folder that holds `plan@<version>`.
  tree = "${inputs.rollway}/plugins/boomdrive";
  kinds = "kinds";
  plansOf =
    folder:
    builtins.filter (
      entry:
      builtins.match "plan@[0-9]+" entry != null && builtins.pathExists "${folder}/${entry}/kind.toml"
    ) (builtins.attrNames (if builtins.pathExists folder then builtins.readDir folder else { }));

  # A package of no build, giving its version alone.
  pkgs = inputs.nixpkgs.legacyPackages.x86_64-linux;
  versioned = name: version: pkgs.runCommand "${name}-${version}" { inherit version; } "";

  # Each platform's system with the set's switch, NixOS's with the set's
  # user alice, and `set` the platform's packages.
  platforms = {
    "nix-darwin" = {
      system = t.darwinSystem;
      set = outputs.packages.aarch64-darwin;
    };
    NixOS = {
      system = t.nixosSystem;
      set = outputs.packages.x86_64-linux;
    };
  };
  onEach =
    scenario: check:
    lib.mapAttrs' (platform: host: {
      name = "${scenario} on ${platform}";
      value = check platform host;
    }) platforms;

  pluginOf = evaluated: evaluated.config.services.boomdrive.rollway.plugin;
  noFailure =
    platform: what: evaluated:
    t.expect (
      t.failures evaluated == [ ]
    ) "a ${platform} system ${what} fails: ${toString (t.failures evaluated)}";
in
{
  "The plugin at Rollway's tag" = each (
    system: packages:
    let
      plugin = packages.rollway-boomdrive-plugin;
      name = "packages.${system}.rollway-boomdrive-plugin";
      source = toString plugin.src;
    in
    t.expect (source == tree) "${name} is of ${source}, not Rollway's ${tree}"
    ++ t.expect (
      plansOf "${source}/${kinds}" != [ ]
    ) "${name}'s ${kinds} folder holds no kind plan@<version>/kind.toml"
    ++ t.expect (plugin.dontFixup or false) "${name} rewrites the plugin's files"
    ++ pluginHeld {
      inherit (outputs.lib.versions.${system}.rollway) version;
      inherit plugin;
    }
  );

  "A plugin other than its Rollway" =
    let
      found = pluginHeld {
        version = "0.2.2";
        plugin = versioned "rollway-boomdrive-plugin" "0.2.1";
      };
    in
    t.expect (
      builtins.length found == 1
      && builtins.all (word: lib.hasInfix word (builtins.head found)) [
        "rollway-boomdrive-plugin"
        "0.2.1"
        "0.2.2"
      ]
    ) "a Rollway plugin saying 0.2.1 beside a Rollway of 0.2.2 gives ${builtins.toJSON found}";
}
// onEach "The set's plugin beside the set's Rollway" (
  platform:
  { system, set, ... }:
  let
    evaluated = system { };
    plugin = pluginOf evaluated;
  in
  noFailure platform "with the set's switch" evaluated
  ++
    t.expect (plugin != null && plugin.outPath == set.rollway-boomdrive-plugin.outPath)
      "a ${platform} system with the set's Rollway gives the plugin ${
        if plugin == null then "none" else plugin.name
      }, not the set's rollway-boomdrive-plugin"
)
