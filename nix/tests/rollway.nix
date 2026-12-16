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
# own Rollway (plugins-come-from-the-tools-flake; design Decision 3), and
# gives Flume the source `rollway`, whose kinds folder is the plugin's,
# as the one setting of Rollway's it gives any tool (design Decision 4;
# the-set-gives-rollways-plan-kind-to-flume-and-locks-no-kind); each case
# of the module runs on nix-darwin and on NixOS, NixOS's with the set's
# user alice. No step of the activation locks a kind of Rollway's (design
# Decision 5; nothing-from-outside-runs-unlocked). The kind's command
# stages find the set's `rollway` on `flume host`'s PATH, which Flume's
# module owns (flume-hosts-service-path-ends-with-the-users-local-bin;
# design Decision 6). The cases of Rollway's switch are apps.nix's.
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
  # user alice, `set` the platform's packages, and `own` a package of the
  # host's own, of no build.
  platforms = {
    "nix-darwin" = {
      system = t.darwinSystem;
      set = outputs.packages.aarch64-darwin;
      own = name: inputs.nixpkgs.legacyPackages.aarch64-darwin.runCommand "${name}-own" { } "";
    };
    NixOS = {
      system = t.nixosSystem;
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

  pluginOf = evaluated: evaluated.config.services.boomdrive.rollway.plugin;
  profileOf = evaluated: map (p: p.outPath) evaluated.config.environment.systemPackages;
  installs = evaluated: package: builtins.elem package.outPath (profileOf evaluated);

  # Flume's source `rollway` of a system, or null where there is none, and
  # the kinds folder of a plugin as the module names it.
  plain = text: builtins.unsafeDiscardStringContext (toString text);
  sourceOf = evaluated: evaluated.config.services.flume.sources.rollway or null;
  kindsOf = plugin: "${plain plugin}/${kinds}";

  # What a step that locks Rollway's kind names.
  locking = [
    "flume kinds lock"
    "flume.lock"
    "rollway/plan"
  ];

  # The system profile's programs, which Flume's module puts on
  # `flume host`'s PATH, and the failures of a `PATH` that does not hold
  # them or a system profile that does not hold the set's `rollway`.
  systemProfile = "/run/current-system/sw/bin";
  findsRollway =
    platform: service: path: evaluated: set:
    noFailure platform "with the set's switch" evaluated
    ++
      t.expect (path != null && builtins.elem systemProfile (lib.splitString ":" (plain path)))
        "the ${platform} ${service} flume-host sets the PATH ${toString path}, which holds no ${systemProfile}"
    ++ t.expect (installs evaluated set.rollway) "the ${platform} system profile with the set's switch holds no set's rollway";

  # A system that gives Flume no source `rollway`.
  givesNoSource =
    platform: what: evaluated:
    noFailure platform what evaluated
    ++ t.expect (
      sourceOf evaluated == null
    ) "a ${platform} system ${what} gives Flume the source rollway";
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
// onEach "The set's source of Rollway's kinds" (
  platform:
  { system, set, ... }:
  let
    evaluated = system { };
    plugin = set.rollway-boomdrive-plugin;
    source = sourceOf evaluated;
    folder = plain (source.kinds_dir or "");
    # The folder the source names, read in the plugin's source, which the
    # plugin copies whole.
    tag = "${plugin.src}${lib.removePrefix (plain plugin) folder}";
  in
  noFailure platform "with the set's switch" evaluated
  ++ t.expect (
    source != null
  ) "a ${platform} system with the set's switch gives Flume no source rollway"
  ++
    t.expect (folder == kindsOf plugin)
      "Flume's source rollway on a ${platform} system names ${folder}, not the set's plugin's kinds folder ${kindsOf plugin}"
  ++
    t.expect (lib.hasPrefix (plain plugin) folder && plansOf tag != [ ])
      "Flume's source rollway on a ${platform} system names ${folder}, which holds no kind plan@<version>/kind.toml"
  ++
    t.expect ((source.roles or null) == null)
      "Flume's source rollway on a ${platform} system names the roles file ${toString (source.roles or "")}"
)
// onEach "A host's own kinds folder for Rollway" (
  platform:
  { system, ... }:
  let
    evaluated = system { services.flume.sources.rollway.kinds_dir = "/srv/kinds/rollway"; };
    folder = (sourceOf evaluated).kinds_dir or null;
  in
  noFailure platform "naming its own kinds folder for Rollway" evaluated
  ++
    t.expect (folder == "/srv/kinds/rollway")
      "Flume's source rollway on a ${platform} system naming its own kinds folder names ${toString folder}, not /srv/kinds/rollway"
)
// onEach "A host's own Rollway with no plugin" (
  platform:
  {
    system,
    set,
    own,
    ...
  }:
  let
    rollway = own "rollway";
    evaluated = system { services.boomdrive.rollway.package = rollway; };
  in
  givesNoSource platform "with a Rollway of its own" evaluated
  ++ t.expect (installs evaluated rollway) "the ${platform} system profile with a Rollway of its own does not hold it"
  ++ t.expect (
    !(installs evaluated set.rollway)
  ) "the ${platform} system profile with a Rollway of its own holds the set's rollway"
  ++ t.expect (
    pluginOf evaluated == null
  ) "a ${platform} system with a Rollway of its own gives the plugin ${(pluginOf evaluated).name}"
)
// onEach "A host's own Rollway plugin" (
  platform:
  { system, own, ... }:
  let
    plugin = own "rollway-boomdrive-plugin";
    evaluated = system {
      services.boomdrive.rollway = {
        package = own "rollway";
        inherit plugin;
      };
    };
    folder = plain ((sourceOf evaluated).kinds_dir or "");
  in
  noFailure platform "with a Rollway and a plugin of its own" evaluated
  ++
    t.expect (folder == kindsOf plugin)
      "Flume's source rollway on a ${platform} system with a plugin of its own names ${folder}, not that plugin's kinds folder ${kindsOf plugin}"
)
// onEach "Rollway's switch off gives no source" (
  platform:
  { system, ... }:
  givesNoSource platform "with Rollway's switch off" (system {
    services.boomdrive.rollway.enable = false;
  })
)
// onEach "No Rollway gives no source" (
  platform:
  { system, set, ... }:
  let
    evaluated = system { services.boomdrive.rollway.package = null; };
  in
  givesNoSource platform "with no Rollway" evaluated
  ++ t.expect (
    !(installs evaluated set.rollway)
  ) "the ${platform} system profile with no Rollway holds the set's rollway"
)
// onEach "No plugin gives no source" (
  platform:
  { system, set, ... }:
  let
    evaluated = system { services.boomdrive.rollway.plugin = null; };
  in
  givesNoSource platform "with no Rollway plugin" evaluated
  ++ t.expect (installs evaluated set.rollway) "the ${platform} system profile with no Rollway plugin holds no set's rollway"
)
// onEach "Flume's source alone" (
  platform:
  { system, set, ... }:
  let
    evaluated = system { };
    inherit (evaluated) config;
    folder = plain ((sourceOf evaluated).kinds_dir or "");
    # Each setting of a tool the set gives that is not Flume's source, as
    # JSON, against the store paths of the set's Rollway and its plugin.
    settings = {
      "services.flume.settings" = config.services.flume.settings;
      "services.sluice.settings" = config.services.sluice.settings;
      "services.boomdrive.millpond.settings" = config.services.boomdrive.millpond.settings;
    };
    paths = {
      rollway = plain set.rollway;
      rollway-boomdrive-plugin = plain set.rollway-boomdrive-plugin;
    };
  in
  noFailure platform "with the set's switch" evaluated
  ++
    t.expect (folder == kindsOf set.rollway-boomdrive-plugin)
      "Flume's source rollway on a ${platform} system names ${folder}, not the set's plugin's kinds folder"
  ++ lib.concatLists (
    lib.mapAttrsToList (
      option: value:
      let
        text = plain (builtins.toJSON value);
      in
      lib.concatLists (
        lib.mapAttrsToList (
          name: path:
          t.expect (!lib.hasInfix path text) "${option} on a ${platform} system names the set's ${name}"
        ) paths
      )
    ) settings
  )
)
// {
  # No step of the set's activation locks Rollway's kind: a lock is the
  # act of trust, a person's or a repository's (design Decision 5;
  # nothing-from-outside-runs-unlocked).
  "No lock of Rollway's kind at activation on nix-darwin" =
    let
      text = plain (t.darwinSystem { }).config.system.activationScripts.postActivation.text;
    in
    lib.concatMap (
      word: t.expect (!lib.hasInfix word text) "nix-darwin's post-activation names ${word}"
    ) locking;
  "No lock of Rollway's kind at activation on NixOS" =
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
// {
  # Flume's module owns `flume host`'s PATH, and the set relies on it to
  # hold the system profile, where the set's `rollway` lies, so the plan
  # kind's command stages run the set's Rollway; the set adds no PATH of
  # its own (flume-hosts-service-path-ends-with-the-users-local-bin; design
  # Decision 6).
  "flume host's PATH on nix-darwin" =
    let
      evaluated = t.darwinSystem { };
      agent = evaluated.config.launchd.user.agents.flume-host or { };
      path = agent.serviceConfig.EnvironmentVariables.PATH or null;
    in
    findsRollway "nix-darwin" "launchd user agent" path evaluated outputs.packages.aarch64-darwin;

  # Flume's module owns `flume host`'s PATH, as on nix-darwin
  # (flume-hosts-service-path-ends-with-the-users-local-bin; design
  # Decision 6); t.nixosSystem's set's user is alice.
  "flume host's PATH on NixOS" =
    let
      evaluated = t.nixosSystem { };
      service = evaluated.config.systemd.user.services.flume-host or { };
      path = service.environment.PATH or null;
    in
    findsRollway "NixOS" "systemd user service" path evaluated outputs.packages.x86_64-linux;
}
