# The cases on boom's drive variable reaching Flume's agents
# (flumes-agents-take-booms-drive-variable-where-boom-is-on): Flume's
# `settings.agents`, read from each platform's system with its `null` keys
# dropped. Each case runs on nix-darwin and on NixOS.
t:
let
  inherit (t) lib;

  # Flume's `settings.agents` in `evaluated`, less its `null` keys: null
  # where it has none, and the string "unread" where reading it fails.
  agentsOf =
    evaluated:
    let
      read = builtins.tryEval (
        builtins.deepSeq evaluated.config.services.flume.settings.agents evaluated.config.services.flume.settings.agents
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

  platforms = {
    "nix-darwin" = {
      system = t.darwinSystem;
      # The set's modules with Flume's and boom's on and the set's switch
      # off, and the module `given`.
      without =
        given:
        t.darwinOf [
          t.outputs.darwinModules.default
          {
            services = {
              flume.enable = true;
              boom.enable = true;
            };
          }
          given
        ];
    };
    NixOS = {
      system = t.nixosSystem;
      without =
        given:
        t.nixosOf [
          t.outputs.nixosModules.default
          {
            services = {
              flume = {
                enable = true;
                user = "alice";
              };
              boom.enable = true;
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

  # Flume's agents in `evaluated`, less their `null` keys, are `expected`.
  gives =
    what: evaluated: expected:
    let
      read = agentsOf evaluated;
    in
    t.expect (
      read == expected
    ) "${what} gives Flume's settings.agents ${builtins.toJSON read}, not ${builtins.toJSON expected}";

  # The agents table the set gives where boom is on.
  boomDrive = {
    drive_variables = [ "BOOM_DRIVE" ];
  };

  withSwitch =
    platform:
    { system, ... }:
    let
      what = "a ${platform} system with the set's switch and boom on";
      evaluated = system { services.boom.enable = true; };
    in
    failsNone what evaluated ++ gives what evaluated boomDrive;

  withoutSwitch =
    platform:
    { without, ... }:
    let
      what = "a ${platform} system with Flume and boom on and the set's switch off";
      evaluated = without { };
    in
    failsNone what evaluated ++ gives what evaluated boomDrive;

  switchAlone =
    platform:
    { system, ... }:
    gives "a ${platform} system with the set's switch on and boom off" (system { }) null;
in
onEach "boom's drive with the set's switch" withSwitch
// onEach "boom's drive without the set's switch" withoutSwitch
// onEach "No drive variable with the set's switch alone" switchAlone
