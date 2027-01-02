# The set's NixOS module, in nixosModules.default. It runs no runner
# (a-host-has-no-runner): `services.boomdrive.enable` is the set's switch,
# which turns on each tool of the set and makes the set's user,
# `services.boomdrive.user`, linger, so that user's manager starts at boot
# and runs the user units of `flume host`, `flume-host`, which Flume's own
# module declares, of sluice's daemon, `sluice`, which sluice's own module
# declares, and of the other tools' servers, which servers.nix declares, on
# a host no one logs into
# (the-sets-switch-runs-flume-host-and-sluices-daemon-and-no-runner;
# the-service-manager-starts-each-resident). Each tool of the set is
# installed by its own module, which flake.nix imports beside this one,
# and tools.nix sets their options
# (each-tools-module-writes-its-own-file-from-one-option-per-key). Each
# tool's user, Flume's, sluice's and timber's, is the set's user wherever
# the host names it, with the set's switch or without, unless the host
# names the tool's own; collector.nix turns Flume's and sluice's
# telemetry on to the collector the host names for its Claude Code
# sessions, with the set's switch on
# (the-module-gives-each-tool-the-settings-the-set-knows), and
# drive-variables.nix gives Flume's agents boom's drive variable,
# `BOOM_DRIVE`, where boom is on, with the set's switch or without
# (flumes-agents-take-booms-drive-variable-where-boom-is-on), and
# set-versions.nix gives Flume's configuration the set's version, from the
# tag `services.boomdrive.version` holds, which the flake that pins the
# set fills with lib.pinnedTag, and each tool's version in `[set]`
# wherever Flume is on and that option holds a tag, with the set's switch
# or without (the-set-gives-flume-its-versions-in-host-set;
# flume-reads-the-sets-versions-from-its-managed-layers-set-table). The
# set's user's activation links millpond's host configuration where
# millpond is turned on, writes herdr's configuration, which starts each
# pane's shell in login mode, where herdr is turned on and their home has
# none (the-set-starts-herdrs-pane-shells-in-login-mode), links the herdr
# plugins apps.nix lists with herdr's own command where herdr is turned
# on, writes SecretSpec's user-global file from the provider the host
# names where SecretSpec is turned on and their home has none
# (the-set-writes-secretspecs-provider-only-where-a-user-has-none;
# secretspec.nix), and runs activate.sh's
# `claude` with what sessions.nix gives it where the set's switch and
# Flume, with a package, are on, after Flume's own user snippet, which
# installs the set's marketplace and the plugins of the tools the host
# installs into every Claude Code home of Flume's accounts and the default
# home by Claude Code's own commands
# (the-set-installs-its-plugins-into-claude-code-only-by-claude-codes-own-commands);
# any other user's activation does nothing. Without the set's switch, the
# set's user does not linger, and no step but those of the tools the host
# turns on runs as them; where such a step runs and no user is named,
# evaluation fails, naming it. Where the set's switch is on and
# `services.boomdrive.claude-code.telemetry` names a collector, `/etc`
# holds Claude Code's managed telemetry document, claude-code.nix's,
# which every Claude Code session on the host reads
# (the-set-sends-claude-codes-telemetry-only-to-the-hosts-collector).
# Wherever Flume is on, with the set's switch or without, `/etc` holds
# Claude Code's managed transcripts document beside it, claude-code.nix's,
# which keeps every session's transcript
# `services.boomdrive.claude-code.cleanupPeriodDays` days
# (the-set-keeps-claude-codes-transcripts-a-year-wherever-it-installs-flume).
# With the set's switch and sluice, caches.nix keeps the host's check
# caches under the set's user's home, and the module declares their two
# compiler cache servers as that user's systemd user services
# (a-places-checks-share-the-hosts-caches-with-the-merge-queue).
# agent-users.nix makes the agents' two users where the host turns on
# `services.boomdrive.agentUsers.enable`, off by default
# (a-persons-own-mac-with-no-cloud-runs-agents-as-the-person;
# agents-run-as-two-users-of-their-own).
{ packages, pins }:
{
  config,
  lib,
  options,
  pkgs,
  ...
}:
let
  cfg = config.services.boomdrive;
  claudeCode = import ./claude-code.nix { inherit lib; };
  sessions = import ./sessions.nix { inherit lib packages; };
  caches = import ./caches.nix { inherit lib; };
  interval = import ./interval.nix;
  telemetry = cfg.claude-code.telemetry;

  # herdr's configuration, the set's file with login mode, where the module
  # installs herdr: written only where the set's user has none, so a
  # host's own file stays as it is
  # (the-set-starts-herdrs-pane-shells-in-login-mode).
  configuring = cfg.herdr.enable && cfg.herdr.package != null;
  configure = "${pkgs.runtimeShell} ${./activate.sh} herdr ${./herdr-config.toml} || true";

  # herdr's own link of each plugin, where herdr is turned on and a herdr
  # and a plugin are given (apps.nix).
  linking = cfg.herdr.enable && cfg.herdr.package != null && cfg.herdr.plugins != [ ];
  plugins = lib.escapeShellArgs (
    [
      "plugins"
      (lib.getExe' cfg.herdr.package "herdr")
    ]
    ++ map toString cfg.herdr.plugins
  );

  inherit (cfg) user;
  named = options.services.boomdrive.user.isDefined;
  account = config.users.users.${user};
  inherit (account) home;

  # Whether millpond's host configuration is linked: where its switch is on
  # with a package and a drive named (millpond.nix).
  millponding = cfg.millpond.file != null;

  # Whether SecretSpec's file is written: where its switch is on with a
  # package and a provider named (secretspec.nix).
  secretspecing = cfg.secretspec.file != null;

  # The set's user's steps, in order: millpond's host configuration's link,
  # then herdr's configuration, then herdr's links of the plugins, then
  # SecretSpec's file, each wherever its tool is on, with the set's switch
  # or without; then, with the set's switch and Flume, the install into
  # Claude Code's homes.
  steps =
    lib.optional millponding "${pkgs.runtimeShell} ${./activate.sh} millpond ${cfg.millpond.file} || true"
    ++ lib.optional configuring configure
    ++ lib.optional linking "${pkgs.runtimeShell} ${./activate.sh} ${plugins} || true"
    ++ lib.optional secretspecing "${pkgs.runtimeShell} ${./activate.sh} secretspec ${cfg.secretspec.file} || true"
    ++ lib.optional installing "PATH=${lib.escapeShellArg claudePath} ${pkgs.runtimeShell} ${./activate.sh} ${claude} || true";

  # The install into Claude Code's homes, where the set's switch and Flume,
  # with a package, are on, on the profiles' PATH and then ~/.local/bin,
  # where Claude Code's own installer puts `claude`.
  installing = sessions.runs config;
  claude = lib.escapeShellArgs ([ "claude" ] ++ sessions.argumentsOf { inherit config pkgs; });
  claudePath = lib.concatStringsSep ":" (path ++ [ "${home}/.local/bin" ]);

  # The switches that run steps as the set's user, make that user linger
  # or give that user a grant, which a failure names where no user is.
  needing =
    lib.optional cfg.enable "services.boomdrive.enable"
    ++ lib.optional millponding "services.boomdrive.millpond.enable"
    ++ lib.optional configuring "services.boomdrive.herdr.enable"
    ++ lib.optional secretspecing "services.boomdrive.secretspec.provider"
    ++ lib.optional cfg.agentUsers.enable "services.boomdrive.agentUsers.enable";

  # The profiles: never a package's own folder, so the set's steps, what
  # Flume launches and a person's shell run one copy of each tool.
  path = [
    "/etc/profiles/per-user/${user}/bin"
    "${home}/.nix-profile/bin"
    "${home}/.local/state/nix/profile/bin"
    "/run/wrappers/bin"
    "/run/current-system/sw/bin"
    "/nix/var/nix/profiles/default/bin"
  ];
in
{
  imports = [
    ./options.nix
    (import ./tools.nix { inherit packages; })
    (import ./apps.nix { inherit packages; })
    (import ./millpond.nix {
      inherit packages;
      platform = "nixos";
    })
    (import ./headwater.nix { inherit packages; })
    (import ./rollway.nix { inherit packages; })
    (import ./secretspec.nix { inherit packages; })
    # Each server of the set's that no tool's own module starts, on the PATH
    # of Flume's service, the profiles' and then ~/.local/bin.
    (import ./servers.nix {
      inherit packages pins;
      path = claudePath;
      platform = "nixos";
    })
    (import ./agent-users.nix { platform = "nixos"; })
    (import ./checks-reach.nix { platform = "linux"; })
    ./collector.nix
    ./drive-variables.nix
    (import ./set-versions.nix { inherit packages pins; })
    claudeCode.module
    (caches.module {
      inherit home;
      dir = "${home}/.cache/boomdrive";
      dirText = lib.literalExpression ''"''${config.users.users.''${config.services.boomdrive.user}.home}/.cache/boomdrive"'';
    })
  ];

  options.services.boomdrive.user = lib.mkOption {
    type = lib.types.str;
    example = "alice";
    description = "The user the set is set up for, with the set's switch or without: the one who lingers where `services.boomdrive.enable` is on, so that user's manager runs `flume host`, sluice's daemon and the servers of `services.boomdrive.servers` from boot, and as whom herdr's configuration is written, where they have none, and herdr's plugins are linked, wherever `services.boomdrive.herdr.enable` is on. Without the set's switch, nothing else runs as that user.";
  };

  config = lib.mkMerge [
    # Claude Code's managed transcripts document, wherever Flume is on,
    # whether or not the set's switch is: copied, not linked into the
    # store, as the telemetry document is
    # (the-set-keeps-claude-codes-transcripts-a-year-wherever-it-installs-flume).
    # Where Flume is off, no entry is declared, and NixOS removes the file
    # it wrote.
    {
      environment.etc = lib.mkIf config.services.flume.enable {
        "${claudeCode.nixosFolder}/${claudeCode.transcriptsName}" = {
          text = builtins.toJSON (claudeCode.transcriptsOf cfg.claude-code.cleanupPeriodDays);
          mode = "0644";
        };
      };
    }

    # The set's user, wherever a step runs as them, the set's switch makes
    # them linger or the agents' users' setting gives them a grant. Whether
    # the user is named is read before users.users, so a host that names
    # none is told which option to set; a user only the module names is
    # neither kind.
    (lib.mkIf (cfg.enable || steps != [ ] || cfg.agentUsers.enable) {
      assertions = [
        {
          assertion = named && (account.isNormalUser || account.isSystemUser);
          message =
            if named then
              "services.boomdrive.user is ${user}, whom users.users.${user} does not declare: declare the user the set is set up for."
            else
              "services.boomdrive.user is not set, and the set's user is needed by ${lib.concatStringsSep " and " needing}: set services.boomdrive.user to the user the set is set up for.";
        }
      ];
    })

    # The set's user's steps, in one user activation script, wherever one of
    # them runs, with the set's switch or without: run by every user's
    # nixos-activation.service, inside which a job is never waited for, and
    # by that user's alone. A step that fails says why and stops nothing
    # else. After Flume's own snippet where the install into Claude Code's
    # homes runs, so Flume's status reads the switch's file.
    (lib.mkIf (steps != [ ]) {
      system.userActivationScripts.boomdrive = {
        text = ''
          if [ "$(id -un)" = ${lib.escapeShellArg user} ]; then
          ${lib.concatMapStrings (step: "  ${step}\n") steps}fi
        '';
        deps = lib.optional installing "flume";
      };
    })

    # Each tool's module links its file for the set's user, unless the host
    # names another, wherever the host names the set's user, with the set's
    # switch or without; where it names none, each tool's module asks for
    # its own (the-module-gives-each-tool-the-settings-the-set-knows).
    (lib.mkIf named {
      services = {
        flume.user = lib.mkDefault user;
        sluice.user = lib.mkDefault user;
        timber.user = lib.mkDefault user;
      };
    })

    (lib.mkIf cfg.enable {
      # Claude Code's managed telemetry document, where a collector is
      # named: copied, not linked into the store, as Claude Code's files
      # are
      # (the-set-sends-claude-codes-telemetry-only-to-the-hosts-collector).
      # With none, no entry is declared, and NixOS removes the file it
      # wrote.
      environment.etc = lib.mkIf (telemetry.collector != null) {
        "${claudeCode.nixosFolder}/${claudeCode.name}" = {
          text = builtins.toJSON (claudeCode.documentOf telemetry);
          mode = "0644";
        };
      };

      # The set's user's manager starts at boot, and with it the user units
      # of `flume host`, sluice's daemon and servers.nix, whether or not sluice's own
      # module lingers its user
      # (the-sets-switch-runs-flume-host-and-sluices-daemon-and-no-runner).
      users.users.${user}.linger = true;
    })

    # The host's check caches' two compiler cache servers, each a user
    # service of the set's user, wanted by default.target, so it runs from
    # boot, and restarted always (caches.nix;
    # a-places-checks-share-the-hosts-caches-with-the-merge-queue).
    (lib.mkIf cfg.caches.enable {
      systemd.user.services = lib.mapAttrs (_: server: {
        inherit (server) description environment;
        wantedBy = [ "default.target" ];
        unitConfig.ConditionUser = user;
        script = server.program;
        serviceConfig = {
          Restart = "always";
          RestartSec = "5s";
        };
        startLimitIntervalSec = 0;
      }) (caches.serversOf cfg.caches);
    })

    # The places' server's refresh, a user service of the set's user that
    # runs to its end, started by a user timer of its own every
    # `refreshSeconds`, and never twice at once (caches.nix;
    # the-places-compiler-cache-server-starts-again-when-no-compile-runs-through-it).
    # systemd's own limit on its run ends it at `refreshBound`
    # (interval.nix; each-interval-job-of-the-set-ends-a-run-at-its-bound).
    (lib.mkIf cfg.caches.enable (
      let
        refresh = caches.refreshOf {
          inherit (cfg) caches;
          inherit pkgs;
        };
        every = "${toString caches.refreshSeconds}s";
      in
      {
        systemd.user = {
          services.boomdrive-sccache-places-refresh = {
            inherit (refresh) description;
            unitConfig.ConditionUser = user;
            script = refresh.program;
            serviceConfig = {
              Type = "oneshot";
            }
            // interval.nixosServiceConfig caches.refreshBound;
          };
          timers.boomdrive-sccache-places-refresh = {
            description = "Boomdrive's timer of the places' compiler cache server's refresh";
            wantedBy = [ "timers.target" ];
            unitConfig.ConditionUser = user;
            timerConfig = {
              OnActiveSec = every;
              OnUnitActiveSec = every;
            };
          };
        };
      }
    ))
  ];
}
