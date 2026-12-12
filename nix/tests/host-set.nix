# The cases on the set's versions reaching Flume's configuration
# (the-set-gives-flume-its-versions-in-host-set): Flume's `settings.host`,
# read from each platform's system with its `null` keys dropped, against
# the tree's Cargo.toml and the flake's lib.versions of the platform's
# system. Each case runs on nix-darwin and on NixOS.
t:
let
  inherit (t) lib;

  # Flume's `settings.host` in `evaluated`, less its `null` keys: null
  # where it has none, and the string "unread" where reading it fails.
  hostOf =
    evaluated:
    let
      read = builtins.tryEval (
        builtins.deepSeq evaluated.config.services.flume.settings.host evaluated.config.services.flume.settings.host
      );
    in
    if !read.success then
      "unread"
    else if read.value == null then
      null
    else
      lib.filterAttrs (_: value: value != null) read.value;

  # The messages of the assertions `evaluated` fails, or one saying it does
  # not evaluate.
  failuresOf =
    evaluated:
    let
      read = builtins.tryEval (builtins.deepSeq (t.failures evaluated) (t.failures evaluated));
    in
    if read.success then read.value else [ "the system does not evaluate" ];

  # The set's version: `v` and the tree's workspace version.
  version = "v" + (builtins.fromTOML (builtins.readFile ../../Cargo.toml)).workspace.package.version;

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

  # Flume's host in `evaluated`, less its `null` keys, is `expected`.
  gives =
    what: evaluated: expected:
    let
      read = hostOf evaluated;
    in
    t.expect (
      read == expected
    ) "${what} gives Flume's settings.host ${builtins.toJSON read}, not ${builtins.toJSON expected}";

  # The set's versions on the platform whose lib.versions are of `system`.
  setOf = system: {
    inherit version;
    tools = toolsOf system;
  };

  # The terminal and the window the modules give where herdr and Ghostty
  # are on, as they are with the set's switch (apps.nix).
  apps = {
    multiplexer = "herdr";
    terminal_app = "ghostty";
  };

  withSwitch =
    platform:
    { system, versions, ... }:
    let
      what = "a ${platform} system with the set's switch";
      evaluated = system { };
    in
    failsNone what evaluated ++ gives what evaluated (apps // { set = setOf versions; });

  withoutSwitch =
    platform:
    { without, versions, ... }:
    let
      what = "a ${platform} system with Flume on and the set's switch off";
      evaluated = without { };
    in
    failsNone what evaluated ++ gives what evaluated { set = setOf versions; };

  # Flume's `settings.host.set` in `evaluated`, or null where it has none.
  setIn =
    evaluated:
    let
      host = hostOf evaluated;
    in
    if builtins.isAttrs host then host.set or null else null;

  treesVersion =
    platform:
    { system, ... }:
    let
      read = (setIn (system { })).version or null;
    in
    t.expect (
      version == "v0.0.0" || builtins.match "v[0-9]+\\.[0-9]+\\.[0-9]+" version != null
    ) "the tree's Cargo.toml gives the version ${version}, which is no release's"
    ++
      t.expect (read == version)
        "a ${platform} system with the set's switch gives Flume's settings.host.set.version ${builtins.toJSON read}, not ${version}";

  setsTools =
    platform:
    { system, versions, ... }:
    let
      read = (setIn (system { })).tools or null;
      expected = toolsOf versions;
    in
    t.expect (expected != { }) "lib.versions.${versions} gives no tool a version"
    ++
      t.expect (read == expected)
        "a ${platform} system with the set's switch gives Flume's settings.host.set.tools ${builtins.toJSON read}, not lib.versions.${versions}'s ${builtins.toJSON expected}";

  # With the set's switch and Flume off, Flume's host holds no `set`.
  withoutFlume =
    platform:
    { system, ... }:
    let
      read = hostOf (system {
        services.flume.enable = false;
      });
    in
    t.expect (read != "unread" && !(builtins.isAttrs read && read ? set))
      "a ${platform} system with the set's switch and Flume off gives Flume's settings.host ${builtins.toJSON read}";

  otherKey =
    platform:
    { system, versions, ... }:
    let
      what = "a ${platform} system with the set's switch and Flume's host.agents 4";
      evaluated = system { services.flume.settings.host.agents = 4; };
    in
    failsNone what evaluated
    ++ gives what evaluated (
      apps
      // {
        agents = 4;
        set = setOf versions;
      }
    );

  # A host's own set version that differs from the set's fails evaluation,
  # as it misstates what the machine runs.
  ownVersion =
    platform:
    { system, ... }:
    let
      read = hostOf (system {
        services.flume.settings.host.set.version = "v9.9.9";
      });
    in
    t.expect (read == "unread")
      "a ${platform} system with its own host.set.version v9.9.9 gives Flume's settings.host ${builtins.toJSON read}";

  forcedVersion =
    platform:
    { system, versions, ... }:
    let
      read = setIn (system {
        services.flume.settings.host.set.version = lib.mkForce "v9.9.9";
      });
      expected = {
        version = "v9.9.9";
        tools = toolsOf versions;
      };
    in
    t.expect (read == expected)
      "a ${platform} system with host.set.version forced to v9.9.9 gives Flume's settings.host.set ${builtins.toJSON read}, not ${builtins.toJSON expected}";
in
onEach "The set's versions with the set's switch" withSwitch
// onEach "The set's versions without the set's switch" withoutSwitch
// onEach "The set's version is the tree's" treesVersion
// onEach "Each tool's version is the set's" setsTools
// onEach "No set's versions without Flume" withoutFlume
// onEach "A host's other key of the host table" otherKey
// onEach "A host's own set version" ownVersion
// onEach "A host's forced set version" forcedVersion
