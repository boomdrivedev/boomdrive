# The cases on a user's part of the set, lib.userPart.<system>
# (../user-part.nix): it says what the set's NixOS module says for the same
# settings, its units, its programs and its activation, and refuses what
# needs the system. nix/tests/user-part.sh runs its `switch`, and the guest
# nix/user-part-boot.nix puts it in place, which no gate runs.
t:
let
  inherit (t) lib;
  settings = {
    services.boomdrive = {
      enable = true;
      version = t.setsTag;
      millpond.drives = [ "family" ];
      secretspec.provider = "onepassword+token://drive-keys";
    };
    services.boom.enable = true;
  };
  partOf =
    settings:
    t.outputs.lib.userPart.x86_64-linux {
      user = "alice";
      inherit settings;
    };
  part = partOf settings;
  evaluates = given: (builtins.tryEval (partOf given).drvPath).success;

  # The same settings in a system, made with the flake's own nixpkgs, whose
  # packages the part's are, and its path of the machine's locales.
  system = t.nixosSystem {
    imports = [ settings ];
    nixpkgs.pkgs = import t.inputs.nixpkgs {
      system = "x86_64-linux";
      overlays = [ t.inputs.rust-overlay.overlays.default ];
    };
    nixpkgs.hostPlatform = lib.mkForce "x86_64-linux";
    systemd.globalEnvironment.LOCALE_ARCHIVE = lib.mkForce part.config.systemd.globalEnvironment.LOCALE_ARCHIVE;
  };

  profile = "/home/alice/.local/state/nix/profiles/boomdrive";
  plain = builtins.unsafeDiscardStringContext;
  # A text of the part with the folders of a system in the profile's place,
  # and without the two lines that only sd-switch reads.
  asSystem =
    text:
    withoutTrigger (
      builtins.replaceStrings
        [
          "PATH=${profile}/bin:"
          ":${profile}/bin:"
          "${profile}/"
          "X-SwitchMethod=keep-old\n"
        ]
        [
          "PATH="
          ":"
          "/run/current-system/sw/"
          ""
        ]
        (plain text)
    );
  withoutTrigger =
    text:
    lib.concatStringsSep "\n" (
      builtins.filter (line: !lib.hasPrefix "X-Restart-Triggers=" line) (lib.splitString "\n" text)
    );

  # A text of the system with the part's systemd, which NixOS patches for a
  # system.
  plainly =
    text:
    builtins.replaceStrings
      [ (plain "${system.config.systemd.package}") ]
      [ (plain "${part.config.systemd.package}") ]
      (plain text);

  inherit (part.config.systemd.user) units;
  theirs = system.config.systemd.user.units;
  names = builtins.attrNames units;
  # The units that the set's modules declare in the system: those that
  # name the set's user.
  sets = builtins.attrNames (
    lib.filterAttrs (
      _: unit: unit.text != null && lib.hasInfix "ConditionUser=alice" (plain unit.text)
    ) theirs
  );

  paths = evaluated: map (package: plain package.outPath) evaluated.environment.systemPackages;
in
{
  "A user's part on each Linux system" =
    let
      given = builtins.attrNames t.outputs.lib.userPart;
      linux = builtins.filter (lib.hasSuffix "-linux") t.systems;
    in
    t.expect (given == linux) "lib.userPart gives ${toString given}, not ${toString linux}"
    ++ lib.concatMap (
      system:
      t.expect (lib.isDerivation (
        t.outputs.lib.userPart.${system} {
          user = "alice";
          inherit settings;
        }
      )) "lib.userPart.${system} gives no derivation"
    ) linux;

  "A user's part holds the module's units" =
    t.expect (names == sets) "the part's units are ${toString names}, and the module's ${toString sets}"
    ++ lib.concatMap (
      name:
      t.expect (
        asSystem units.${name}.text == plainly theirs.${name}.text
      ) "${name} is ${asSystem units.${name}.text}, and the module's ${plainly theirs.${name}.text}"
      ++
        t.expect (units.${name}.wantedBy == theirs.${name}.wantedBy)
          "${name} is wanted by ${toString units.${name}.wantedBy}, not ${toString theirs.${name}.wantedBy}"
    ) (lib.intersectLists names sets);

  "A user's part names no program of the system's profile" =
    lib.concatMap
      (
        text:
        t.expect (
          !lib.hasInfix "/run/current-system/sw/bin/" text
          && !lib.hasInfix "/run/current-system/sw/share/" text
        ) "the part names a file of the system's profile: ${text}"
      )
      (
        map (unit: plain unit.text) (builtins.attrValues units)
        ++ [
          (plain part.activate.text)
          (plain part.login.text)
        ]
      )
    ++ t.expect (lib.hasInfix "PATH=${profile}/bin:/run/current-system/sw/bin:" (
      plain units."boomdrive-millpond-tick.service".text
    )) "millpond's tick does not find the part's programs first";

  "A changed sluice goes on" =
    t.expect (lib.hasInfix "X-SwitchMethod=keep-old"
      units."sluice.service".text
    ) "sd-switch ends sluice's runs where its unit changes"
    ++ t.expect (
      !lib.hasInfix "X-SwitchMethod" units."flume-host.service".text
    ) "sd-switch leaves a changed flume-host as it is";

  # Flume's resident chooses its telemetry at its start alone.
  "A changed telemetry of Flume's starts flume-host again" =
    let
      unitOf =
        flume:
        plain
          (partOf {
            imports = [
              settings
              { services.flume.settings = flume; }
            ];
          }).config.systemd.user.units."flume-host.service".text;
      collector = at: {
        telemetry = {
          send = true;
          collector = "http://localhost:${at}";
        };
      };
    in
    t.expect (
      unitOf (collector "4318") != unitOf (collector "4319")
    ) "flume-host's unit is the same with another collector"
    ++ t.expect (
      unitOf { host.max_settles = 2; } == unitOf { host.max_settles = 3; }
    ) "flume-host's unit changes with a setting that it reads as it stands";

  "A user's part holds the module's programs" =
    let
      missing = lib.subtractLists (paths system.config) (paths part.config);
    in
    t.expect (missing == [ ]) "the system's profile holds no ${toString missing} of the part's"
    ++
      lib.concatMap
        (
          name:
          t.expect (builtins.elem (plain t.outputs.packages.x86_64-linux.${name}.outPath) (
            paths part.config
          )) "the part holds no ${name}"
        )
        [
          "boom"
          "boomdrive-launcher"
          "flume"
          "ghostty"
          "headwater"
          "herdr"
          "millpond"
          "rex"
          "rollway"
          "secretspec"
          "sluice"
          "timber"
          "worktrunk"
        ];

  "A user's part runs the module's activation" =
    let
      theirs = system.config.system.userActivationScripts.script;
    in
    lib.concatMap (
      name:
      t.expect (lib.hasInfix (asSystem part.config.system.userActivationScripts.${name}.text) (
        plainly theirs
      )) "the system's activation has no step ${name} as the part's"
    ) (builtins.attrNames part.config.system.userActivationScripts)
    ++
      t.expect
        (
          builtins.attrNames part.config.system.userActivationScripts == [
            "boomdrive"
            "flume"
            "sluice"
            "timber"
          ]
        )
        "the part's activation has the steps ${toString (builtins.attrNames part.config.system.userActivationScripts)}";

  # The flake README shows (an-example-a-test-checks-is-a-file-of-its-own).
  "A playground's flake" =
    let
      example = (import ./examples/user-part-flake.nix).outputs { boomdrive = t.outputs; };
    in
    t.expect (builtins.tryEval example.packages.aarch64-linux.default.drvPath).success "examples/user-part-flake.nix gives no part";

  "A user's part takes the module beside its settings" = t.expect (evaluates {
    imports = [
      t.outputs.nixosModules.default
      settings
    ];
  }) "a part whose settings import the set's module does not evaluate";

  "A user's part refuses what needs the system" =
    lib.concatMap
      (
        asked:
        t.expect (
          !evaluates {
            imports = [
              settings
              asked
            ];
          }
        ) "a part evaluates with ${builtins.toJSON asked}"
      )
      [
        { services.boomdrive.agentUsers.enable = true; }
        { environment.etc.example.text = "example"; }
        { nix.settings.trusted-users = [ "alice" ]; }
        { security.sudo.extraRules = [ { users = [ "alice" ]; } ]; }
        { users.users.bob.isNormalUser = true; }
      ];

  "A user's part says which document the machine's owner puts" =
    let
      warningsOf =
        given:
        (partOf {
          imports = [
            settings
            given
          ];
        }).config.warnings;
      says = given: words: lib.hasInfix words (toString (warningsOf given));
    in
    t.expect (warningsOf { } == [ ]) "a part with no such setting warns: ${toString (warningsOf { })}"
    ++ t.expect (says {
      services.boomdrive.claude-code.telemetry.collector = "http://localhost:4318";
    } "10-boomdrive-telemetry.json") "a part with a collector names no document"
    ++ t.expect (says {
      services.boomdrive.claude-code.cleanupPeriodDays = 30;
    } "10-boomdrive-transcripts.json") "a part with a span of transcripts names no document";
}
