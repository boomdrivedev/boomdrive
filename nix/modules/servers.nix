# The set's servers: the resident of each tool whose own module starts
# none, kept running for the set's user from the sign-in on
# (the-service-manager-starts-each-resident), so that no command and no
# check has to start one. A check of the merge queue runs in a sandbox that
# can start no job, so a server that does not run stays down for it.
# Flume's `flume host` and sluice's `sluice daemon` are their own modules',
# and are not here.
#
# `servers` is the one list: a tool with a server is one entry of it, and
# both platforms' jobs come of it. An entry holds `unit`, the job's name;
# `tool`, the tool's own switch and package; `arguments`, what the tool
# runs, given its version; and `since`, where not each version of the tool
# has the server, the first that has it, or null while no release does;
# `also`, where the server runs without the set's switch too; and `again`,
# the exit code by which the server asks to be started again, where it says
# by its exit 0 that it is not to be: a newer one has run, and the service
# manager leaves it at that. A server with no `again` is started again
# whatever its exit.
#
# `--managed` tells a server that the service manager keeps it, by which it
# does not end for being idle and has a command's process give way. timber's
# takes it from the first version that knows it, and an older one ends after
# ten idle minutes and is started again. boom's comes on with it and not
# before: an older `boom host` ends at once beside one that a command
# started, so the service manager would start it again and again.
#
# `millpond host` takes the place of the timer that runs millpond's tick
# (the-service-manager-ticks-millpond). millpond.nix declares that timer
# only where this list runs no `millpond host` and the installed millpond
# has none, so no system has both, and a switch from the one to the other
# ends the timer before it starts the server. The server ticks each drive
# that the host's host.toml files list, and not one that
# `services.boomdrive.millpond.drives` alone names. Where a drive is named
# there, it runs without the set's switch too, as the timer does.
#
# Another server runs only with the set's switch, where its tool is on with a
# package, and a host turns one off alone by
# `services.boomdrive.servers.<tool>.enable = false`. The job names the
# package's own path, so a switch that changes the tool starts its server
# anew once, and one that does not leaves it. Whether a server may take
# another's place is the tool's to say, so no job ends a newer one
# (an-older-client-never-ends-a-newer-resident). None of them ends for want
# of settings: each serves with the tool's defaults.
#
# `path` is Flume's service's PATH, which darwin.nix and nixos.nix give. A
# job has Flume's service's kind of log and, as it, no limit of open files
# of its own. It holds no key and no token: each server reads what it needs
# as the user, whose sign-in opens the macOS keychain, since on nix-darwin
# the job is an agent of that user's own session.
{
  packages,
  pins,
  path,
  platform,
}:
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.services.boomdrive;
  inherit (pkgs.stdenv.hostPlatform) system;
  set = import ./set.nix { inherit lib packages system; };
  versions = import ../versions.nix {
    inherit
      lib
      packages
      pins
      system
      ;
  };

  servers = {
    boom = {
      unit = "boom-host";
      tool = config.services.boom;
      arguments = _: [
        "host"
        "--managed"
      ];
      # The version of boom's first release with `boom host --managed`:
      # nix/tests/servers.nix fails while the set's boom knows the flag and
      # this names no version.
      since = null;
      again = 75;
    };
    millpond = {
      unit = "millpond-host";
      tool = cfg.millpond;
      arguments = _: [ "host" ];
      since = "0.6.0";
      also = cfg.millpond.file != null;
    };
    # `since` is the version of Rollway's first release with `rollway host`:
    # nix/tests/servers.nix fails while the set's Rollway has the command
    # and this names no version.
    rollway = {
      unit = "rollway-host";
      tool = cfg.rollway;
      arguments = _: [ "host" ];
      since = null;
    };
    timber = {
      unit = "timber-serve";
      tool = config.services.timber;
      arguments = version: [ "serve" ] ++ lib.optional (atLeast "0.33.0" version) "--managed";
    };
  };

  atLeast = least: version: version != null && lib.versionAtLeast version least;

  # The version of a tool's package: the set's by its pin's tag, a host's
  # own by what the package says, or null.
  versionOf =
    name:
    let
      inherit (servers.${name}.tool) package;
    in
    if package == null then
      null
    else if package == set.${name} then
      versions.${name}.version
    else
      package.version or null;

  # Whether the tool's version has the server.
  has =
    name:
    let
      server = servers.${name};
    in
    !(server ? since) || (server.since != null && atLeast server.since (versionOf name));

  running = lib.filterAttrs (
    name: server:
    (cfg.enable || server.also or false)
    && server.tool.enable
    && server.tool.package != null
    && cfg.servers.${name}.enable
  ) servers;

  commandOf =
    name: server:
    lib.escapeShellArgs (
      [ (lib.getExe' server.tool.package name) ] ++ server.arguments (versionOf name)
    );

  # How long a server has to answer what it has begun and shut its stores.
  stopSeconds = 20;

  jobOf =
    if platform == "darwin" then
      name: server:
      let
        user = config.system.primaryUser;
        home = toString (config.users.users.${toString user}.home or null);
        log = "${home}/Library/Logs/${server.unit}.log";
      in
      {
        serviceConfig = {
          ProgramArguments = [
            "/bin/sh"
            "-c"
            "/bin/wait4path /nix/store && exec ${commandOf name server}"
          ];
          EnvironmentVariables = {
            HOME = home;
            PATH = path;
          };
          RunAtLoad = true;
          KeepAlive = if server ? again then { SuccessfulExit = false; } else true;
          # A server that ends at its start is started again no more than
          # twice a minute.
          ThrottleInterval = 30;
          ExitTimeOut = stopSeconds;
          # A command or a check waits for each answer, which a background
          # job's limits would slow.
          ProcessType = "Interactive";
          StandardOutPath = log;
          StandardErrorPath = log;
        };
      }
    else
      name: server: {
        description = "${name}'s server, kept running for the set's user";
        wantedBy = [ "default.target" ];
        unitConfig.ConditionUser = cfg.user;
        # In place of the unit's PATH of its own, as Flume's service has it.
        environment.PATH = lib.mkForce path;
        serviceConfig = {
          ExecStart = commandOf name server;
          Restart = if server ? again then "on-failure" else "always";
          RestartSec = "5s";
          TimeoutStopSec = "${toString stopSeconds}s";
        }
        # The code starts it again, and a stop that ends in it is no failure.
        // lib.optionalAttrs (server ? again) {
          RestartForceExitStatus = server.again;
          SuccessExitStatus = server.again;
        };
        startLimitIntervalSec = 0;
      };

  jobs = lib.mapAttrs' (name: server: lib.nameValuePair server.unit (jobOf name server)) running;

  # The timer that `millpond host` takes the place of.
  tick = "boomdrive-millpond-tick";

  # Ends that timer on nix-darwin, and waits up to 20 seconds for a tick
  # that runs to be gone. nix-darwin removes the job's file itself.
  endTick =
    let
      user = config.system.primaryUser;
      as = lib.escapeShellArg (toString user);
      home = toString (config.users.users.${toString user}.home or null);
      label = "${config.launchd.labelPrefix}.${tick}";
      plist = lib.escapeShellArg "${home}/Library/LaunchAgents/${label}.plist";
      launchctl = ''launchctl asuser "$(id -u -- ${as})" sudo --user=${as} -- launchctl'';
    in
    ''
      if [ -e ${plist} ]; then
        ${launchctl} unload ${plist} || true
        for _ in 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20; do
          ${launchctl} list ${lib.escapeShellArg label} >/dev/null 2>&1 || break
          sleep 1
        done
      fi
    '';
in
{
  # The list, which a case reads.
  options.services.boomdrive.serversList = lib.mkOption {
    type = lib.types.raw;
    readOnly = true;
    internal = true;
    default = lib.mapAttrs (name: server: {
      inherit (server) unit;
      since = server.since or "0";
      has = has name;
      runs = running ? ${name};
    }) servers;
    description = "Each tool with a server of the set's: its job's name, the first version of the tool that has the server, null while no release does, whether the installed one has it, and whether this system runs it.";
  };

  options.services.boomdrive.servers = lib.mapAttrs (name: _: {
    enable = lib.mkOption {
      type = lib.types.bool;
      default = has name;
      defaultText = lib.literalMD "whether the installed ${name} has the server";
      description = "Whether the service manager keeps ${name}'s server running for the set's user, as `${servers.${name}.unit}`, where `services.boomdrive.enable` and ${name} are on. `true` is for a ${name} of the host's own that has the server and names no version. `false` leaves it to a service of the host's own, or to the first command that needs it.";
    };
  }) servers;

  config =
    if platform == "darwin" then
      {
        launchd.user.agents = jobs;
        # nix-darwin loads its new agents before it ends one that is gone,
        # so the timer is ended here, before any agent loads.
        system.activationScripts.extraActivation.text = lib.mkIf (running ? millpond) endTick;
      }
    else
      {
        systemd.user.services = lib.mkMerge [
          jobs
          # systemd ends the timer and its run before it starts this.
          (lib.mkIf (running ? millpond) {
            ${servers.millpond.unit} = rec {
              conflicts = [
                "${tick}.timer"
                "${tick}.service"
              ];
              after = conflicts;
            };
          })
        ];
      };
}
