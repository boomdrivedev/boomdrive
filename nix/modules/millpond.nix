# millpond, by a switch of its own, `services.boomdrive.millpond.enable`,
# which the set's switch turns on by default
# (each-tool-of-the-set-has-a-switch-of-its-own): the Boomdrive module
# installs millpond and writes millpond's host configuration from
# `services.boomdrive.millpond.settings`, so each inbox is named once,
# here. millpond gives no module of its own. Its package is the set's for
# the host's system by default, so it is the path the family's cache holds
# (the-set-reaches-a-host-from-the-familys-cache); a host's own replaces
# it, and `null` installs none and writes no configuration. The
# configuration file is rendered at evaluation (toml.nix), and darwin.nix
# and nixos.nix link it at millpond's own path,
# `~/.config/millpond/config.toml`, at each activation (activate.sh
# `millpond`). It holds no secret: `secrets` names the folder millpond
# reads them from. Wherever the configuration is written, the service
# manager ticks each inbox it names once a minute, in order, by
# millpond-tick.sh, in one job of the set's user,
# `boomdrive-millpond-tick`, never run twice at once: on nix-darwin
# (`platform` "darwin") a launchd user agent of the primary user's login
# that launchd starts every 60 seconds, neither kept alive nor run at
# load, whose line waits for /nix/store; on NixOS (`platform` "nixos") a
# oneshot user service of `services.boomdrive.user`, started by a user
# timer of its own every 60 seconds (the-service-manager-ticks-millpond).
# The job runs with the system profile's programs,
# `/run/current-system/sw/bin`, first on its `PATH`, ahead of the service
# manager's own, on both platforms and whatever adapters the configuration
# declares: millpond starts an adapter by its declaration's command, found
# on millpond's own `PATH`, and a declaration names a bare command, as
# headwater's names `headwater`, so the tick starts the program the host
# installs (the-service-manager-ticks-millpond; design Decision 6,
# the-set-gives-headwaters-plugin-to-millpond-and-flume-and-locks-no-kind).
# Each run is ended at its bound, by interval.nix's lines on nix-darwin
# and by systemd's own limit on NixOS
# (each-interval-job-of-the-set-ends-a-run-at-its-bound).
{ packages, platform }:
{
  config,
  lib,
  pkgs,
  ...
}:
let
  inherit (lib) mkOption types;
  cfg = config.services.boomdrive;

  set = import ./set.nix {
    inherit lib packages;
    inherit (pkgs.stdenv.hostPlatform) system;
  };
  toml = (pkgs.formats.toml { }).type;
  interval = import ./interval.nix;

  inbox = types.submodule {
    options = {
      name = mkOption {
        type = types.strMatching ".+";
        description = "The inbox's name, which millpond's commands name it by.";
      };
      repository = mkOption {
        type = types.strMatching ".+";
        description = "The inbox's repository: a local repository's path, or a remote's address.";
      };
      branch = mkOption {
        type = types.strMatching ".+";
        default = "inbox";
        description = "The inbox's branch, millpond's `inbox` by default.";
      };
    };
  };

  render = import ./toml.nix {
    inherit lib;
    root = "services.boomdrive.millpond.settings";
    header = "# Written by the boomdrive flake's module from services.boomdrive.millpond.settings; a change goes there.";
  };

  names = map (entry: entry.name) cfg.millpond.settings.inbox;
  writing = cfg.millpond.enable && cfg.millpond.package != null;

  # The tick's job, by its name, every `every` seconds, and its program.
  tick = "boomdrive-millpond-tick";
  every = 60;

  # The tick's bound (interval.nix): ten minutes, far above an ordinary
  # tick, each of whose calls to a remote weir-bounded ends at thirty
  # seconds (no-try-of-a-git-call-to-a-remote-runs-past-thirty-seconds),
  # and below millpond's default stale age of a lock, an hour. Ending a
  # tick is safe by millpond's own contract: every write to an inbox is
  # one commit, landed only on the tip it was formed on; the per-host
  # state is written whole by replacing it; a run that is not complete
  # moves no cursor and keeps what it took; and a lock its holder left
  # is broken once stale. TERM first, as weir-bounded asks git, which
  # then removes the lock files it holds in the repository, with the
  # grace for it.
  bound = {
    seconds = 600;
    grace = 10;
  };
  # The tick's PATH: the system profile's programs, then launchd's own on
  # nix-darwin; on NixOS, the profile's folder ahead of the service's
  # default path, which NixOS appends after it. The bound's lines name each
  # program by its full path, so the PATH changes none of them.
  profile = "/run/current-system/sw";
  darwinPath = lib.concatStringsSep ":" [
    "${profile}/bin"
    "/usr/bin"
    "/bin"
    "/usr/sbin"
    "/sbin"
  ];

  program = lib.escapeShellArgs (
    [
      "exec"
      "/bin/sh"
      "${./millpond-tick.sh}"
      (lib.getExe' cfg.millpond.package "millpond")
    ]
    ++ names
  );
in
{
  options.services.boomdrive.millpond = {
    # On by default with the set's switch, a host's own value winning, with
    # the set's switch or without, as each tool's switch is (apps.nix).
    enable = mkOption {
      type = types.bool;
      default = cfg.enable;
      defaultText = lib.literalExpression "config.services.boomdrive.enable";
      description = "Whether to install millpond, its `package`, and write its host configuration, with the set's switch or without: on by default where `services.boomdrive.enable` is, so a host without the set's switch turns it on here, and off installs none of it.";
    };

    package = mkOption {
      type = types.nullOr types.package;
      default = set.millpond;
      defaultText = lib.literalExpression "boomdrive.packages.\${pkgs.stdenv.hostPlatform.system}.millpond";
      description = "millpond, installed where `services.boomdrive.millpond.enable` is on (record 0033); a host's own replaces it, and `null` installs none and writes no configuration.";
    };

    settings = mkOption {
      type = types.submodule {
        freeformType = toml;
        options = {
          host = mkOption {
            type = types.nullOr types.str;
            default = null;
            description = "This machine's name in millpond's pointers and settings; its short hostname where unset.";
          };
          secrets = mkOption {
            type = types.nullOr types.str;
            default = null;
            description = "The folder holding one file per secret millpond's adapters read, outside the Nix store; none where unset.";
          };
          declarations = mkOption {
            type = types.listOf types.str;
            default = [ ];
            description = "The adapters' declaration files this host can run.";
          };
          inbox = mkOption {
            type = types.listOf inbox;
            default = [ ];
            description = "Each inbox this host keeps, in order: its name, repository and branch.";
          };
        };
      };
      default = { };
      description = "millpond's host configuration, `~/.config/millpond/config.toml`, each key named as millpond names it, rendered at evaluation.";
    };

    text = mkOption {
      type = types.nullOr types.str;
      readOnly = true;
      internal = true;
      default =
        if writing && cfg.millpond.settings.inbox != [ ] then render cfg.millpond.settings else null;
      description = "millpond's host configuration's text as the module renders it at evaluation; none where millpond is not installed or no inbox is named.";
    };

    file = mkOption {
      type = types.nullOr types.path;
      readOnly = true;
      internal = true;
      default =
        if cfg.millpond.text == null then null else pkgs.writeText "millpond-config.toml" cfg.millpond.text;
      description = "millpond's host configuration as the module renders it, which each activation links at millpond's own path; none where millpond is not installed or no inbox is named.";
    };
  };

  config = lib.mkMerge [
    (lib.mkIf writing {
      assertions = [
        {
          assertion = lib.unique names == names;
          message = "services.boomdrive.millpond.settings.inbox names an inbox more than once: ${lib.concatStringsSep ", " names}.";
        }
        {
          assertion = !lib.hasPrefix builtins.storeDir (toString cfg.millpond.settings.secrets);
          message = "services.boomdrive.millpond.settings.secrets lies in the Nix store, which every user reads: name millpond's secrets by a folder outside it.";
        }
      ];
      environment.systemPackages = [ cfg.millpond.package ];
    })

    # The tick of each inbox, where the configuration is written. Each
    # platform's job is declared only on its platform, whose module system
    # declares its options.
    (lib.mkIf (cfg.millpond.file != null) (
      if platform == "darwin" then
        {
          launchd.user.agents.${tick}.serviceConfig =
            let
              user = config.system.primaryUser;
              home = if user == null then null else config.users.users.${user}.home or null;
            in
            {
              ProgramArguments = interval.darwinArguments {
                name = tick;
                inherit bound;
                line = "/bin/wait4path /nix/store && ${program}";
              };
              EnvironmentVariables.PATH = darwinPath;
              StartInterval = every;
              RunAtLoad = false;
              KeepAlive = false;
              StandardOutPath = "${toString home}/Library/Logs/${tick}.log";
              StandardErrorPath = "${toString home}/Library/Logs/${tick}.log";
            };
        }
      else
        {
          systemd.user = {
            services.${tick} = {
              description = "Boomdrive's tick of each inbox millpond's host configuration names";
              unitConfig.ConditionUser = cfg.user;
              path = [ profile ];
              script = program;
              serviceConfig = {
                Type = "oneshot";
              }
              // interval.nixosServiceConfig bound;
            };
            timers.${tick} = {
              description = "Boomdrive's timer of millpond's tick";
              wantedBy = [ "timers.target" ];
              unitConfig.ConditionUser = cfg.user;
              timerConfig = {
                OnActiveSec = "${toString every}s";
                OnUnitActiveSec = "${toString every}s";
              };
            };
          };
        }
    ))
  ];
}
