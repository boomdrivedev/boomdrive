# The cases on headwater in the set: the set gives headwater through its
# own flake at its release tag, its git crates fetched by the hashes
# nix/packages/headwater-git-crates.nix holds, each at the revision
# headwater's Cargo.lock names at that tag
# (the-flakes-set-is-each-tool-at-a-release-tag), and its Boomdrive plugin,
# plugins/boomdrive of the same tree at headwater's version, which holds
# millpond's adapter beside its schema and Flume's kind `bump` in its kinds
# folder (plugins-come-from-the-tools-flake;
# a-boomdrive-plugin-is-one-flake-across-the-tools). Each case reads the
# packages' versions and paths and the tag's tree, and builds nothing.
t:
let
  inherit (t) inputs lib outputs;

  each = check: lib.concatMap (system: check system outputs.packages.${system}) t.systems;
  gitCrates = import ./git-crates.nix { inherit lib; };

  # headwater's git crates against its Cargo.lock at the set's tag: one
  # failure for each crate whose hash is not of the revision the lock
  # names, naming the crate and both revisions.
  hashes = "nix/packages/headwater-git-crates.nix";
  held = import ../packages/headwater-git-crates.nix;
  cargoLock = builtins.fromTOML (builtins.readFile "${inputs.headwater}/Cargo.lock");
  cratesHeld = gitCrates hashes cargoLock;

  # headwater's plugin against headwater: one failure where the plugin's
  # version is not headwater's, naming both.
  pluginHeld =
    { headwater, plugin }:
    t.expect (plugin.version == headwater.version)
      "headwater-boomdrive-plugin says ${plugin.version}, and the set's headwater is ${headwater.version}";

  # The plugin as headwater's tree holds it at the set's tag, and what of
  # it the modules give millpond and Flume: the adapter's declaration and
  # its schema at its top, and the kinds folder that holds `bump@<version>`.
  tree = "${inputs.headwater}/plugins/boomdrive";
  kinds = "kinds";
  bumpsOf =
    folder:
    builtins.filter (
      entry:
      builtins.match "bump@[0-9]+" entry != null && builtins.pathExists "${folder}/${entry}/kind.toml"
    ) (builtins.attrNames (if builtins.pathExists folder then builtins.readDir folder else { }));

  # A package of no build, giving its version alone.
  pkgs = inputs.nixpkgs.legacyPackages.x86_64-linux;
  versioned = name: version: pkgs.runCommand "${name}-${version}" { inherit version; } "";
in
{
  # headwater's own flake's package, its git crates fetched by the hashes
  # nix/packages/headwater-git-crates.nix holds, each at the revision
  # headwater's Cargo.lock names at the set's tag.
  "headwater through its own flake" =
    each (
      system: packages:
      let
        inherit (packages) headwater;
        own = inputs.headwater.packages.${system}.headwater;
        version = t.lockedVersion "headwater";
      in
      t.expect (
        headwater.pname == own.pname && toString headwater.src == toString own.src
      ) "packages.${system}.headwater is not built from headwater's flake's package"
      ++ t.expect (
        headwater.version == version
      ) "packages.${system}.headwater says ${headwater.version}, not its tag's ${version}"
    )
    ++ cratesHeld held;

  "A git crate held at another revision" =
    let
      moved = "1111111111111111111111111111111111111111";
      found = cratesHeld (
        held
        // {
          "weir-capture-0.0.0" = held."weir-capture-0.0.0" // {
            rev = moved;
          };
        }
      );
    in
    t.expect (
      builtins.length found == 1 && lib.hasInfix "weir-capture" (builtins.head found)
    ) "a hash of weir-capture held at ${moved} gives ${builtins.toJSON found}";

  "The plugin at headwater's tag" = each (
    system: packages:
    let
      plugin = packages.headwater-boomdrive-plugin;
      name = "packages.${system}.headwater-boomdrive-plugin";
      source = toString plugin.src;
    in
    t.expect (source == tree) "${name} is of ${source}, not headwater's ${tree}"
    ++
      lib.concatMap
        (file: t.expect (builtins.pathExists "${source}/${file}") "${name} holds no ${file} at its top")
        [
          "adapter.toml"
          "config.schema.json"
        ]
    ++ t.expect (
      bumpsOf "${source}/${kinds}" != [ ]
    ) "${name}'s ${kinds} folder holds no kind bump@<version>/kind.toml"
    ++ t.expect (plugin.dontFixup or false) "${name} rewrites the plugin's files"
    ++ pluginHeld {
      inherit (packages) headwater;
      inherit plugin;
    }
  );

  "A plugin other than its headwater" =
    let
      found = pluginHeld {
        headwater = versioned "headwater" "0.3.0";
        plugin = versioned "headwater-boomdrive-plugin" "0.2.1";
      };
    in
    t.expect (
      builtins.length found == 1
      && builtins.all (word: lib.hasInfix word (builtins.head found)) [
        "headwater-boomdrive-plugin"
        "0.2.1"
        "0.3.0"
      ]
    ) "a headwater plugin saying 0.2.1 beside a headwater of 0.3.0 gives ${builtins.toJSON found}";
}
