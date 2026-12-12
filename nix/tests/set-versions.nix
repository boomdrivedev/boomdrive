# The cases on the set's versions reaching Flume's configuration
# (flume-reads-the-sets-versions-from-its-managed-layers-set-table):
# Flume's `settings.set`, read from each platform's system, against the
# tree's Cargo.toml and the flake's lib.versions of the platform's system.
# Each case runs on nix-darwin and on NixOS.
t:
let
  inherit (t) lib;

  # Flume's `settings.set` in `evaluated`: null where its settings hold
  # none, and the string "unread" where reading it fails.
  setOf =
    evaluated:
    let
      settings = evaluated.config.services.flume.settings;
      read = builtins.tryEval (builtins.deepSeq (settings.set or null) (settings.set or null));
    in
    if read.success then read.value else "unread";

  # The messages of the assertions `evaluated` fails, or one saying it does
  # not evaluate.
  failuresOf =
    evaluated:
    let
      read = builtins.tryEval (builtins.deepSeq (t.failures evaluated) (t.failures evaluated));
    in
    if read.success then read.value else [ "the system does not evaluate" ];

  # The set's version: the tree's workspace version.
  inherit ((builtins.fromTOML (builtins.readFile ../../Cargo.toml)).workspace.package) version;

  # Each tool of lib.versions of `system` with a version, mapped to it.
  toolsOf =
    system:
    lib.filterAttrs (_: given: given != null) (
      builtins.mapAttrs (_: given: given.version) t.outputs.lib.versions.${system}
    );

  platforms = {
    "nix-darwin" = {
      system = t.darwinSystem;
      versions = "aarch64-darwin";
      # The set's modules with Flume's on and the set's switch off, and the
      # module `given`.
      without =
        given:
        t.darwinOf [
          t.outputs.darwinModules.default
          { services.flume.enable = true; }
          given
        ];
    };
    NixOS = {
      system = t.nixosSystem;
      versions = "x86_64-linux";
      without =
        given:
        t.nixosOf [
          t.outputs.nixosModules.default
          {
            services.flume = {
              enable = true;
              user = "alice";
            };
          }
          given
        ];
    };
  };
  onEach =
    scenario: check:
    lib.mapAttrs' (platform: host: {
      name = "${scenario} on ${platform}";
      value = check platform host;
    }) platforms;

  # `evaluated` fails no assertion.
  failsNone =
    what: evaluated:
    t.expect (failuresOf evaluated == [ ]) "${what} fails: ${toString (failuresOf evaluated)}";

  # Flume's `set` in `evaluated` is `expected`.
  gives =
    what: evaluated: expected:
    let
      read = setOf evaluated;
    in
    t.expect (
      read == expected
    ) "${what} gives Flume's settings.set ${builtins.toJSON read}, not ${builtins.toJSON expected}";

  # The set's versions on the platform whose lib.versions are of `system`.
  expectedOf = system: {
    inherit version;
    tools = toolsOf system;
  };

  withSwitch =
    platform:
    { system, versions, ... }:
    let
      what = "a ${platform} system with the set's switch";
      evaluated = system { };
    in
    failsNone what evaluated ++ gives what evaluated (expectedOf versions);

  withoutSwitch =
    platform:
    { without, versions, ... }:
    let
      what = "a ${platform} system with Flume on and the set's switch off";
      evaluated = without { };
    in
    failsNone what evaluated ++ gives what evaluated (expectedOf versions);

  treesVersion =
    platform:
    { system, ... }:
    let
      read = (setOf (system { })).version or null;
    in
    t.expect (
      builtins.match "[0-9]+\\.[0-9]+\\.[0-9]+" version != null
    ) "the tree's Cargo.toml gives the version ${version}, which is no release's"
    ++
      t.expect (read == version)
        "a ${platform} system with the set's switch gives Flume's settings.set.version ${builtins.toJSON read}, not ${version}";

  setsTools =
    platform:
    { system, versions, ... }:
    let
      read = (setOf (system { })).tools or null;
      expected = toolsOf versions;
    in
    t.expect (expected != { }) "lib.versions.${versions} gives no tool a version"
    ++
      t.expect (read == expected)
        "a ${platform} system with the set's switch gives Flume's settings.set.tools ${builtins.toJSON read}, not lib.versions.${versions}'s ${builtins.toJSON expected}";
in
onEach "The set's versions with the set's switch" withSwitch
// onEach "The set's versions without the set's switch" withoutSwitch
// onEach "The set's version is the tree's" treesVersion
// onEach "Each tool's version is the set's" setsTools
