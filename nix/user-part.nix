# One user's part of the set as one path of the Nix store, for a Linux
# machine whose system is somebody else's: lib.userPart.<system> of the
# flake. `user` names the user, `home` their home, and `settings` is a
# NixOS module of the same options as the set's own module,
# `services.boomdrive` and each tool's, so a playground's flake writes one
# module for both. It is the set's NixOS module, `module`, evaluated with
# no system around it, by nixpkgs' module system and NixOS's own types and
# texts of units: each part of NixOS that the set's modules set or read has
# a stand-in option here, and nothing of what they say is said again. An
# option with no stand-in fails evaluation by nix's own words, so a setting
# that needs the system is never dropped in silence, and the change that
# moves a tool's pin to a module that sets one more part of NixOS gives
# that part its stand-in, or its refusal, here.
#
# The path holds:
#
#   bin/, share/          each program of the set and of the settings
#   systemd/user/         the user units of the set, and who wants each
#   activate              the module's activation of this user
#   etc/profile.d/boomdrive.sh
#                         a login's PATH, and the module's login lines
#   empty/systemd/user/   no unit, which the first switch compares with
#   switch, check         user-part.sh, which puts the path in place, and
#                         says what that would change
#
# `switch` keeps the path as the user's Nix profile `boomdrive`. The
# modules name two folders that NixOS makes of a system, its profile and
# its profile of the user, so `here` names the user's profile in their
# place. sd-switch, home-manager's, compares the units of two paths and
# starts, restarts and ends them.
{
  lib,
  pkgs,
  module,
}:
{
  user,
  home ? "/home/${user}",
  settings,
}:
let
  inherit (lib) types;
  profile = "${home}/.local/state/nix/profiles/boomdrive";

  # The profile's programs and shared files where a module names the
  # system's, and the profile ahead of the user's and the system's own on
  # each PATH.
  here =
    builtins.replaceStrings
      [
        "/run/current-system/sw/bin/"
        "/run/current-system/sw/share/"
        "/etc/profiles/per-user/${user}/bin"
        "PATH=/run/current-system/sw/bin:"
      ]
      [
        "${profile}/bin/"
        "${profile}/share/"
        "${profile}/bin:/etc/profiles/per-user/${user}/bin"
        "PATH=${profile}/bin:/run/current-system/sw/bin:"
      ];

  # A part of NixOS, as the set's modules set or read it.
  part = type: default: lib.mkOption { inherit type default; };
  parts = part (types.attrsOf types.anything) { };

  standIns =
    {
      config,
      options,
      utils,
      ...
    }:
    let
      inherit (config.services.boomdrive) agentUsers claude-code;
      inherit (utils) systemdUtils;

      # The units' texts, as NixOS writes them, each folder `here`.
      unitsOf =
        suffix: toUnit:
        lib.mapAttrs' (
          name: value:
          let
            unit = toUnit value;
          in
          lib.nameValuePair "${name}.${suffix}" (unit // { text = here unit.text; })
        );

      # sd-switch reads in [Unit] what NixOS writes in [Service]: that a
      # changed unit's run goes on, as sluice's does, whose own activation
      # has it start afresh.
      serviceToUnit =
        service:
        systemdUtils.lib.serviceToUnit (
          service
          // lib.optionalAttrs (!service.restartIfChanged) {
            unitConfig = service.unitConfig // {
              X-SwitchMethod = "keep-old";
            };
          }
        );

      # The documents of Claude Code's that the set's module writes, which
      # a user's part leaves to the machine's owner.
      documents = "claude-code/managed-settings.d/10-boomdrive-";
      owners =
        name: "/etc/${documents}${name}.json needs the system, so the machine's owner puts it there.";
    in
    {
      imports = map (file: pkgs.path + "/nixos/modules/misc/${file}.nix") [
        "assertions"
        "extra-arguments"
      ];

      options = {
        environment = {
          etc = parts;
          extraInit = part types.lines "";
          pathsToLink = part (types.listOf types.str) [ ];
          systemPackages = part (types.listOf types.package) [ ];
        };
        security.sudo = {
          enable = part types.bool true;
          extraRules = part (types.listOf types.anything) [ ];
        };
        system = {
          activationScripts = parts;
          userActivationScripts = part (types.attrsOf (
            types.submodule {
              options = {
                deps = part (types.listOf types.str) [ ];
                text = part types.lines "";
              };
            }
          )) { };
        };
        # NixOS's own values of the four that are no unit, but the locales,
        # which are the machine's own by their path, so a unit says
        # here what it says in a system.
        systemd = {
          defaultPath = part (types.listOf types.package) [
            pkgs.coreutils
            pkgs.findutils
            pkgs.gnugrep
            pkgs.gnused
            config.systemd.package
          ];
          enableStrictShellChecks = part types.bool false;
          globalEnvironment = part (types.attrsOf types.str) {
            LOCALE_ARCHIVE = "/run/current-system/sw/lib/locale/locale-archive";
            TZDIR = "${pkgs.tzdata}/share/zoneinfo";
          };
          package = part types.package pkgs.systemd;
          user = {
            services = part systemdUtils.types.services { };
            timers = part systemdUtils.types.timers { };
            units = part systemdUtils.types.units { };
          };
        };
        users = {
          groups = parts;
          users = part (types.attrsOf (
            types.submodule {
              options = {
                home = part types.str "/var/empty";
                isNormalUser = part types.bool false;
                isSystemUser = part types.bool false;
                # The module's own, which the machine's owner gives.
                linger = part types.bool false;
                uid = part (types.nullOr types.int) null;
              };
            }
          )) { };
        };
      };

      config = {
        _module.args.pkgs = pkgs;

        # flume host chooses its telemetry once, at its start, and reads
        # every other setting as it stands, as sluice's daemon and timber's
        # server do all of theirs. So its unit changes with that table, and
        # sd-switch starts it again.
        systemd.user.services =
          lib.mkIf (config.services.flume.enable && config.services.flume.package != null)
            {
              flume-host.unitConfig.X-Restart-Triggers = builtins.hashString "sha256" (
                builtins.toJSON (config.services.flume.settings.telemetry or { })
              );
            };
        services.boomdrive.user = user;
        users.users.${user} = {
          isNormalUser = true;
          inherit home;
        };
        systemd.user.units =
          unitsOf "service" serviceToUnit config.systemd.user.services
          // unitsOf "timer" systemdUtils.lib.timerToUnit config.systemd.user.timers;

        assertions = [
          {
            assertion = !agentUsers.enable;
            message = "services.boomdrive.agentUsers.enable makes two users and a sudo rule, which need the system, and a user's part of the set holds neither: leave it off here, or take the set by its NixOS module in the machine's own configuration.";
          }
          {
            assertion =
              agentUsers.enable
              || (
                builtins.attrNames config.users.users == [ user ]
                && config.users.groups == { }
                && config.security.sudo.extraRules == [ ]
                && config.system.activationScripts == { }
                && lib.all (lib.hasPrefix documents) (builtins.attrNames config.environment.etc)
              );
            message = "environment.etc, security.sudo, system.activationScripts, users.groups and a user other than ${user} need the system, and a user's part of the set holds none of them: set them in the machine's own configuration.";
          }
        ];

        warnings =
          lib.optional (claude-code.telemetry.collector != null)
            "services.boomdrive.claude-code.telemetry turns on the telemetry of Flume and sluice here, and not of Claude Code: ${owners "telemetry"}"
          ++ lib.optional (
            options.services.boomdrive.claude-code.cleanupPeriodDays.highestPrio < (lib.mkOptionDefault null)
            .priority
          ) "services.boomdrive.claude-code.cleanupPeriodDays changes nothing here: ${owners "transcripts"}";
      };
    };

  evaluated = lib.evalModules {
    class = "nixos";
    modules = [
      standIns
      module
      settings
    ];
  };
  inherit (evaluated) config;
  inherit (import (pkgs.path + "/nixos/lib/utils.nix") { inherit config lib pkgs; }) systemdUtils;

  units = systemdUtils.lib.generateUnits {
    type = "user";
    inherit (config.systemd.user) units;
    upstreamUnits = [ ];
    upstreamWants = [ ];
    packages = [ ];
  };

  # The module's activation of this user, each step after those it names
  # and none stopping the next, as NixOS runs it.
  scripts = config.system.userActivationScripts;
  activate = pkgs.writeScript "boomdrive-activate" ''
    #!${pkgs.runtimeShell}
    export PATH=${
      lib.makeBinPath [
        pkgs.coreutils
        pkgs.gnugrep
        pkgs.findutils
        pkgs.gnused
      ]
    }:$PATH
    failed=0
    trap 'failed=1' ERR
    ${here (lib.textClosureMap lib.id scripts (builtins.attrNames scripts))}
    exit $failed
  '';

  login = pkgs.writeText "boomdrive.sh" ''
    # A login of ${user}: the programs of their part of the set, then the
    # lines that the set's module gives each login.
    case ":$PATH:" in
    *:${profile}/bin:*) ;;
    *) export PATH="${profile}/bin:$PATH" ;;
    esac
    export XDG_DATA_DIRS="${profile}/share:''${XDG_DATA_DIRS:-/usr/local/share:/usr/share}"
    ${here config.environment.extraInit}
  '';

  # The machine's own nix, systemctl's manager and shells come after the
  # programs named here.
  switch = pkgs.writeScript "boomdrive-switch" ''
    #!${pkgs.runtimeShell}
    user=${lib.escapeShellArg user}
    home=${lib.escapeShellArg home}
    profile=${lib.escapeShellArg profile}
    etc=/etc
    export PATH=${
      lib.makeBinPath [
        pkgs.coreutils
        pkgs.findutils
        pkgs.gawk
        pkgs.gnugrep
        pkgs.gnused
        pkgs.sd-switch
        pkgs.util-linux
        config.systemd.package
      ]
    }:$PATH:/run/current-system/sw/bin:/nix/var/nix/profiles/default/bin
    ${builtins.readFile ./user-part.sh}
  '';
in
lib.asserts.checkAssertWarn config.assertions config.warnings (
  pkgs.buildEnv {
    name = "boomdrive-user-part";
    paths = config.environment.systemPackages;
    pathsToLink = [
      "/bin"
      "/share"
    ]
    ++ config.environment.pathsToLink;
    # As NixOS's system profile: the first of two files of one name.
    ignoreCollisions = true;
    postBuild = ''
      mkdir -p $out/systemd $out/etc/profile.d $out/empty/systemd/user
      ln -s ${units} $out/systemd/user
      ln -s ${activate} $out/activate
      ln -s ${login} $out/etc/profile.d/boomdrive.sh
      cp ${switch} $out/switch
      printf '#!%s\nexec "$(dirname "$(readlink -f "$0")")/switch" --check\n' ${pkgs.runtimeShell} >$out/check
      chmod +x $out/check
    '';
    passthru = {
      inherit
        activate
        config
        login
        units
        ;
    };
  }
)
