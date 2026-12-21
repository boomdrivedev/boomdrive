# The cases on headwater in the set: the set gives headwater through its
# own flake at its release tag, its git crates fetched by the hashes
# nix/packages/headwater-git-crates.nix holds, each at the revision
# headwater's Cargo.lock names at that tag
# (the-flakes-set-is-each-tool-at-a-release-tag), and its Boomdrive plugin,
# plugins/boomdrive of the same tree at the version the set gives
# headwater, its tag's, since headwater's package names none, which holds
# millpond's adapter beside its schema and Flume's kind `bump` in its kinds
# folder (plugins-come-from-the-tools-flake;
# a-boomdrive-plugin-is-one-flake-across-the-tools). Each case reads the
# packages' versions and paths and the tag's tree, and builds nothing.
# headwater is turned on by a switch of its own,
# services.boomdrive.headwater.enable, on by default with the set's switch,
# and its plugin is the set's only beside the set's headwater
# (each-tool-of-the-set-has-a-switch-of-its-own); each case of the module
# runs on nix-darwin and on NixOS.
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

  # headwater's plugin against the version the set gives headwater: one
  # failure where the plugin's version is not that version, naming both.
  pluginHeld =
    { version, plugin }:
    t.expect (
      plugin.version == version
    ) "headwater-boomdrive-plugin says ${plugin.version}, and the set's headwater is ${version}";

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

  # Each platform's systems: `system` with the set's switch, `withoutOf`
  # without it, NixOS's with the set's user alice, `set` the platform's
  # packages, and `own` a package of the host's own, of no build.
  platforms = {
    "nix-darwin" = {
      system = t.darwinSystem;
      withoutOf =
        given:
        t.darwinOf [
          outputs.darwinModules.default
          given
        ];
      set = outputs.packages.aarch64-darwin;
      own = name: inputs.nixpkgs.legacyPackages.aarch64-darwin.runCommand "${name}-own" { } "";
    };
    NixOS = {
      system = t.nixosSystem;
      withoutOf =
        given:
        t.nixosOf [
          outputs.nixosModules.default
          { services.boomdrive.user = "alice"; }
          given
        ];
      set = outputs.packages.x86_64-linux;
      own = name: inputs.nixpkgs.legacyPackages.x86_64-linux.runCommand "${name}-own" { } "";
    };
  };
  onEach =
    scenario: check:
    lib.mapAttrs' (platform: host: {
      name = "${scenario} on ${platform}";
      value = check platform host;
    }) platforms;

  # The drive `home`, which millpond's configuration is written for.
  drive = {
    services.boomdrive.millpond.drives = [ "home" ];
  };

  cfgOf = evaluated: evaluated.config.services.boomdrive.headwater;
  profileOf = evaluated: map (p: p.outPath) evaluated.config.environment.systemPackages;
  installs = evaluated: package: builtins.elem package.outPath (profileOf evaluated);
  pluginOf = evaluated: (cfgOf evaluated).plugin;
  noFailure =
    platform: what: evaluated:
    t.expect (
      t.failures evaluated == [ ]
    ) "a ${platform} system ${what} fails: ${toString (t.failures evaluated)}";

  # A system that installs no headwater of the set's: none in its profile.
  installsNone =
    platform: what: set: evaluated:
    noFailure platform what evaluated
    ++ t.expect (
      !(installs evaluated set.headwater)
    ) "the ${platform} system profile ${what} holds the set's headwater";

  # What a system gives millpond and Flume of headwater's: the
  # `declarations` millpond's configuration renders, or null where it
  # renders none, and Flume's source `headwater`, or null where there is
  # none.
  plain = text: builtins.unsafeDiscardStringContext (toString text);
  declarationsOf =
    evaluated:
    let
      inherit (evaluated.config.services.boomdrive.millpond) text;
    in
    if text == null then null else (builtins.fromTOML (plain text)).declarations;
  sourceOf = evaluated: evaluated.config.services.flume.sources.headwater or null;

  # A system that gives millpond and Flume nothing of headwater's: millpond's
  # configuration declares no adapter, and Flume has no source `headwater`.
  givesNothing =
    platform: what: evaluated:
    t.expect (declarationsOf evaluated == [ ])
      "millpond's configuration on a ${platform} system ${what} declares ${builtins.toJSON (declarationsOf evaluated)}, not none"
    ++ t.expect (
      sourceOf evaluated == null
    ) "a ${platform} system ${what} gives Flume the source headwater";

  # The plugin's adapter's declaration and its kinds folder, as the module
  # names them.
  adapterOf = plugin: "${plain plugin}/adapter.toml";
  kindsOf = plugin: "${plain plugin}/${kinds}";

  # What a step that locks a kind of Flume's names.
  locking = [
    "flume kinds lock"
    "flume.lock"
  ];
in
{
  # headwater's own flake's package, its git crates fetched by the hashes
  # nix/packages/headwater-git-crates.nix holds, each at the revision
  # headwater's Cargo.lock names at the set's tag. The package names no
  # version, as Rollway's names none, so the set's version of headwater is
  # its pin's tag, which versions.nix's case "A tool's package names no
  # version but its pin's" holds
  # (the-set-gives-flume-its-versions-in-host-set).
  "headwater through its own flake" =
    each (
      system: packages:
      let
        inherit (packages) headwater;
        own = inputs.headwater.packages.${system}.headwater;
        name = "packages.${system}.headwater";
        program = headwater.meta.mainProgram or "none";
      in
      t.expect (
        headwater.name == own.name && toString headwater.src == toString own.src
      ) "${name} is not built from headwater's flake's package"
      ++
        t.expect (!(headwater ? version))
          "${name} says ${toString (headwater.version or null)}, and headwater's package names no version"
      ++ t.expect (program == "headwater") "${name}'s program is ${program}, not headwater"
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
      version = t.lockedVersion "headwater";
      inherit plugin;
    }
  );

  "A plugin other than its headwater" =
    let
      found = pluginHeld {
        version = "0.3.0";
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
// onEach "The set's headwater" (
  platform:
  { system, set, ... }:
  let
    evaluated = system { };
  in
  noFailure platform "with the set's switch" evaluated
  ++ t.expect (installs evaluated set.headwater) "the ${platform} system profile with the set's switch holds no set's headwater"
)
// onEach "headwater without the set's switch" (
  platform:
  { withoutOf, set, ... }:
  let
    untouched = withoutOf {
      imports = [ drive ];
      services.boomdrive.millpond.enable = true;
    };
    on = withoutOf {
      imports = [ drive ];
      services.boomdrive = {
        millpond.enable = true;
        headwater.enable = true;
      };
    };
  in
  installsNone platform "without the set's switch, headwater's switch untouched" set untouched
  ++ givesNothing platform "without the set's switch, headwater's switch untouched" untouched
  ++ noFailure platform "without the set's switch, headwater on" on
  ++ t.expect (installs on set.headwater) "the ${platform} system profile without the set's switch, headwater on, holds no set's headwater"
)
// onEach "headwater's switch off with the set's" (
  platform:
  { system, set, ... }:
  let
    evaluated = system {
      imports = [ drive ];
      services.boomdrive.headwater.enable = false;
    };
  in
  installsNone platform "with headwater's switch off" set evaluated
  ++ givesNothing platform "with headwater's switch off" evaluated
)
// onEach "No headwater" (
  platform:
  { system, set, ... }:
  let
    evaluated = system {
      imports = [ drive ];
      services.boomdrive.headwater.package = null;
    };
  in
  installsNone platform "with no headwater" set evaluated
  ++ givesNothing platform "with no headwater" evaluated
)
// onEach "The set's plugin beside the set's headwater" (
  platform:
  { system, set, ... }:
  let
    evaluated = system { };
    plugin = pluginOf evaluated;
  in
  noFailure platform "with the set's switch" evaluated
  ++
    t.expect (plugin != null && plugin.outPath == set.headwater-boomdrive-plugin.outPath)
      "a ${platform} system with the set's headwater gives the plugin ${
        if plugin == null then "none" else plugin.name
      }, not the set's headwater-boomdrive-plugin"
)
// onEach "A host's own headwater" (
  platform:
  {
    system,
    set,
    own,
    ...
  }:
  let
    headwater = own "headwater";
    evaluated = system { services.boomdrive.headwater.package = headwater; };
  in
  installsNone platform "with a headwater of its own" set evaluated
  ++ t.expect (installs evaluated headwater) "the ${platform} system profile with a headwater of its own does not hold it"
  ++ t.expect (
    pluginOf evaluated == null
  ) "a ${platform} system with a headwater of its own gives the plugin ${(pluginOf evaluated).name}"
)
// onEach "The set's adapter declared" (
  platform:
  { system, set, ... }:
  let
    evaluated = system drive;
    plugin = set.headwater-boomdrive-plugin;
    declared = declarationsOf evaluated;
    adapters = (builtins.fromTOML (builtins.readFile "${plugin.src}/adapter.toml")).adapter or { };
  in
  noFailure platform "naming the drive home" evaluated
  ++
    t.expect (declared == [ (adapterOf plugin) ])
      "millpond's configuration on a ${platform} system declares ${builtins.toJSON declared}, not the set's plugin's adapter.toml alone"
  ++
    t.expect (adapters ? headwater)
      "the set's plugin's adapter.toml declares ${toString (builtins.attrNames adapters)}, not the adapter headwater"
)
// onEach "A host's own declarations" (
  platform:
  { system, ... }:
  let
    evaluated = system {
      imports = [ drive ];
      services.boomdrive.millpond.settings.declarations = [ "/srv/adapters/acme.toml" ];
    };
    declared = declarationsOf evaluated;
  in
  noFailure platform "declaring its own adapters" evaluated
  ++
    t.expect (declared == [ "/srv/adapters/acme.toml" ])
      "millpond's configuration on a ${platform} system declaring its own adapters declares ${builtins.toJSON declared}, not /srv/adapters/acme.toml alone"
)
// onEach "The set's source of headwater's kinds" (
  platform:
  { system, set, ... }:
  let
    evaluated = system { };
    plugin = set.headwater-boomdrive-plugin;
    source = sourceOf evaluated;
    folder = plain (source.kinds_dir or "");
    # The folder the source names, read in the plugin's source, which the
    # plugin copies whole.
    tag = "${plugin.src}${lib.removePrefix (plain plugin) folder}";
  in
  noFailure platform "with the set's switch" evaluated
  ++ t.expect (
    source != null
  ) "a ${platform} system with the set's switch gives Flume no source headwater"
  ++
    t.expect (folder == kindsOf plugin)
      "Flume's source headwater on a ${platform} system names ${folder}, not the set's plugin's kinds folder ${kindsOf plugin}"
  ++
    t.expect (lib.hasPrefix (plain plugin) folder && bumpsOf tag != [ ])
      "Flume's source headwater on a ${platform} system names ${folder}, which holds no kind bump@<version>/kind.toml"
  ++
    t.expect ((source.roles or null) == null)
      "Flume's source headwater on a ${platform} system names the roles file ${toString (source.roles or "")}"
)
// onEach "A host's own kinds folder" (
  platform:
  { system, ... }:
  let
    evaluated = system { services.flume.sources.headwater.kinds_dir = "/srv/kinds/headwater"; };
    folder = (sourceOf evaluated).kinds_dir or null;
  in
  noFailure platform "naming its own kinds folder" evaluated
  ++
    t.expect (folder == "/srv/kinds/headwater")
      "Flume's source headwater on a ${platform} system naming its own kinds folder names ${toString folder}, not /srv/kinds/headwater"
)
// onEach "A host's own plugin" (
  platform:
  { system, own, ... }:
  let
    plugin = own "headwater-boomdrive-plugin";
    evaluated = system {
      imports = [ drive ];
      services.boomdrive.headwater = {
        package = own "headwater";
        inherit plugin;
      };
    };
    declared = declarationsOf evaluated;
    folder = plain ((sourceOf evaluated).kinds_dir or "");
  in
  noFailure platform "with a headwater and a plugin of its own" evaluated
  ++
    t.expect (declared == [ (adapterOf plugin) ])
      "millpond's configuration on a ${platform} system with a plugin of its own declares ${builtins.toJSON declared}, not that plugin's adapter.toml"
  ++
    t.expect (folder == kindsOf plugin)
      "Flume's source headwater on a ${platform} system with a plugin of its own names ${folder}, not that plugin's kinds folder ${kindsOf plugin}"
)
// {
  # No step of the set's activation locks a kind: a lock is the act of
  # trust, a repository's chore or a person's (design Decision 5;
  # nothing-from-outside-runs-unlocked).
  "No lock at activation on nix-darwin" =
    let
      text = plain (t.darwinSystem { }).config.system.activationScripts.postActivation.text;
    in
    lib.concatMap (
      word: t.expect (!lib.hasInfix word text) "nix-darwin's post-activation names ${word}"
    ) locking;
  "No lock at activation on NixOS" =
    let
      inherit ((t.nixosSystem { }).config) system;
      texts =
        lib.mapAttrsToList (name: step: {
          inherit name;
          text = plain (step.text or step);
        }) system.activationScripts
        ++ [
          {
            name = "userActivationScripts";
            text = plain system.userActivationScripts.script;
          }
        ];
    in
    lib.concatMap (
      step:
      lib.concatMap (
        word: t.expect (!lib.hasInfix word step.text) "NixOS's activation step ${step.name} names ${word}"
      ) locking
    ) texts;
}
