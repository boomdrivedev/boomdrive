# The cases on the set's servers (nix/modules/servers.nix): the job that
# keeps timber's and boom's server running for the set's user on each
# platform, on Flume's service's PATH, with its kind of log and its limits
# (the-service-manager-starts-each-resident), none where the tool, the
# server or the set's switch is off, and Rollway's from its first version
# with `rollway host` alone.
t:
let
  inherit (t) inputs lib outputs;

  plain = value: builtins.unsafeDiscardStringContext (toString value);

  platforms = {
    "nix-darwin" = {
      system = t.darwinSystem;
      set = outputs.packages.aarch64-darwin;
      # The set's modules with the tools on and the set's switch off.
      without = t.darwinOf [
        outputs.darwinModules.default
        toolsOn
      ];
      jobsOf = evaluated: evaluated.config.launchd.user.agents;
      # A job's command line, PATH and limits of open files.
      read = job: {
        line = plain (lib.last job.serviceConfig.ProgramArguments);
        path = plain job.serviceConfig.EnvironmentVariables.PATH;
        limits = lib.filterAttrs (
          key: value: lib.hasSuffix "ResourceLimits" key && value != null
        ) job.serviceConfig;
      };
      prefix = "/bin/wait4path /nix/store && exec ";
      # What is wrong with how the job is kept.
      keeps =
        name: job:
        let
          given = job.serviceConfig;
          log = "/Users/alice/Library/Logs/${name}.log";
        in
        t.expect (given.RunAtLoad == true) "${name} is not run at the sign-in"
        ++ t.expect (given.KeepAlive == true) "${name} is not started again whenever it ends"
        ++ t.expect (given.ThrottleInterval == 30) "${name} may start more than twice a minute"
        ++ t.expect (given.ExitTimeOut == 20) "${name} has not 20 seconds to stop"
        ++ t.expect (
          given.StandardOutPath == log && given.StandardErrorPath == log
        ) "${name} does not write ${log}"
        ++
          t.expect
            (
              builtins.attrNames given.EnvironmentVariables == [
                "HOME"
                "PATH"
              ]
              && given.EnvironmentVariables.HOME == "/Users/alice"
            )
            "${name}'s variables are ${toString (builtins.attrNames given.EnvironmentVariables)}, not alice's HOME and PATH alone";
    };
    NixOS = {
      system = t.nixosSystem;
      set = outputs.packages.x86_64-linux;
      without = t.nixosOf [
        outputs.nixosModules.default
        toolsOn
        { services.boomdrive.user = "alice"; }
      ];
      jobsOf = evaluated: evaluated.config.systemd.user.services;
      read = job: {
        line = plain job.serviceConfig.ExecStart;
        # Flume's names alice's home by systemd's own word for it.
        path = builtins.replaceStrings [ "%h" ] [ "/home/alice" ] (plain job.environment.PATH);
        limits = lib.filterAttrs (key: _: lib.hasPrefix "Limit" key) job.serviceConfig;
      };
      prefix = "";
      keeps =
        name: job:
        t.expect (job.wantedBy == [ "default.target" ]) "${name} is not wanted by default.target"
        ++ t.expect (job.unitConfig.ConditionUser == "alice") "${name} is not for alice alone"
        ++ t.expect (job.serviceConfig.Restart == "always") "${name} is not started again whenever it ends"
        ++ t.expect (job.serviceConfig.TimeoutStopSec == "20s") "${name} has not 20 seconds to stop"
        ++ t.expect (job.startLimitIntervalSec == 0) "${name} is given up on after some starts"
        ++ t.expect (
          !(job.serviceConfig ? StandardOutput) && !(job.serviceConfig ? StandardError)
        ) "${name} does not write to the journal, as flume-host does";
    };
  };
  onEach =
    scenario: check:
    lib.mapAttrs' (platform: host: {
      name = "${scenario} on ${platform}";
      value = check platform host;
    }) platforms;

  toolsOn = {
    services = {
      timber.enable = true;
      boom.enable = true;
      boomdrive.rollway.enable = true;
    };
  };

  # The servers' jobs that `evaluated` declares, of the names `names`.
  names = [
    "boom-host"
    "rollway-host"
    "timber-serve"
  ];
  declaredOf =
    host: evaluated: lib.filter (name: builtins.hasAttr name (host.jobsOf evaluated)) names;

  # `evaluated` evaluates and declares the jobs `expected` and no other of
  # the servers'.
  declares =
    host: what: evaluated: expected:
    let
      declared = declaredOf host evaluated;
    in
    t.expect (t.failures evaluated == [ ]) "a system ${what} fails: ${toString (t.failures evaluated)}"
    ++ t.expect (
      declared == expected
    ) "a system ${what} declares the servers' jobs [${toString declared}], not [${toString expected}]";

  # The job `name` runs `command`, kept as the platform keeps it, with the
  # PATH and the limits of Flume's service.
  runs =
    host: evaluated: name: command:
    let
      jobs = host.jobsOf evaluated;
      job = host.read jobs.${name};
      flume = host.read jobs.flume-host;
      expected = host.prefix + plain command;
    in
    if !(jobs ? ${name}) then
      [ "the system declares no ${name}" ]
    else
      t.expect (job.line == expected) "${name} runs `${job.line}`, not `${expected}`"
      ++ t.expect (job.path == flume.path) "${name}'s PATH is ${job.path}, not flume-host's ${flume.path}"
      ++
        t.expect (job.limits == flume.limits)
          "${name}'s limits are ${builtins.toJSON job.limits}, not flume-host's ${builtins.toJSON flume.limits}"
      ++ host.keeps name jobs.${name};

  # A package of no build with the version `version`, or none.
  ownOf =
    name: version: pkgs:
    pkgs.runCommand "own-${name}" (lib.optionalAttrs (version != null) {
      inherit version;
    }) "mkdir -p $out/bin";

  # The commands of the first enum of clap's subcommands in the source
  # `text`, each by its variant.
  commandsOf =
    text:
    let
      parts = lib.splitString "#[derive(Subcommand)]" text;
      enum = lib.head (lib.splitString "\n}" (lib.elemAt parts 1));
      variantOf = builtins.match "    ([A-Z][A-Za-z]*)[ ,({].*";
    in
    if builtins.length parts < 2 then
      [ ]
    else
      lib.concatMap (line: lib.optionals (variantOf line != null) (variantOf line)) (
        lib.splitString "\n" enum
      );
  # The files that hold Rollway's commands, by release.
  rollwaysFiles = lib.filter builtins.pathExists (
    map (file: "${inputs.rollway}/crates/${file}") [
      "rollway-command/src/command.rs"
      "rollway/src/main.rs"
    ]
  );
  rollwaysCommands = lib.concatMap (file: commandsOf (builtins.readFile file)) rollwaysFiles;
in
onEach "timber's server" (
  _: host:
  let
    evaluated = host.system { };
  in
  # The set's timber's pin says whether it knows `--managed`.
  declares host "of the set's switch alone" evaluated [ "timber-serve" ]
  ++ runs host evaluated "timber-serve" (
    "${host.set.timber}/bin/timber serve"
    + lib.optionalString (lib.versionAtLeast (t.lockedVersion "timber") "0.33.0") " --managed"
  )
)
// onEach "timber's server by its version" (
  _: host:
  lib.concatMap
    (
      { version, words }:
      let
        evaluated = host.system (
          { pkgs, ... }:
          {
            services.timber.package = ownOf "timber" version pkgs;
          }
        );
      in
      runs host evaluated "timber-serve" "${evaluated.config.services.timber.package}/bin/timber ${words}"
    )
    [
      {
        version = "0.32.1";
        words = "serve";
      }
      {
        version = "0.33.0";
        words = "serve --managed";
      }
      {
        version = null;
        words = "serve";
      }
    ]
)
// onEach "boom's server where boom is on" (
  _: host:
  let
    evaluated = host.system { services.boom.enable = true; };
  in
  declares host "with boom on" evaluated [
    "boom-host"
    "timber-serve"
  ]
  ++ runs host evaluated "boom-host" "${host.set.boom}/bin/boom host"
)
// onEach "A server turned off" (
  _: host:
  declares host "with boom on and timber's server off" (host.system {
    services.boom.enable = true;
    services.boomdrive.servers.timber.enable = false;
  }) [ "boom-host" ]
  ++ declares host "with timber off" (host.system { services.timber.enable = false; }) [ ]
  ++ declares host "with no package of timber's" (host.system { services.timber.package = null; }) [ ]
  ++ declares host "with every tool on and the set's switch off" host.without [ ]
)
// onEach "A server with no settings" (
  _: host:
  let
    evaluated = host.system {
      services.boom.enable = true;
      services.timber.settings = lib.mkForce { };
    };
  in
  declares host "with no settings of timber's or boom's" evaluated [
    "boom-host"
    "timber-serve"
  ]
  ++ lib.concatMap (name: host.keeps name (host.jobsOf evaluated).${name}) [
    "boom-host"
    "timber-serve"
  ]
)
# Rollway's job comes on by the one value `since`, never before it, and a
# host that turns it on by hand gets it as the others are.
// onEach "Rollway's server" (
  _: host:
  let
    inherit ((host.system { }).config.services.boomdrive.serversList.rollway) since;
    of =
      version:
      host.system (
        { pkgs, ... }:
        {
          services.boomdrive.rollway.package = ownOf "rollway" version pkgs;
        }
      );
    byHand = host.system { services.boomdrive.servers.rollway.enable = true; };
  in
  declares host "with a Rollway of no version" (of null) [ "timber-serve" ]
  ++ declares host "with the Rollway 0.9.0" (of "0.9.0") [ "timber-serve" ]
  ++ lib.optionals (since != null) (
    declares host "with the Rollway ${since}" (of since) [
      "rollway-host"
      "timber-serve"
    ]
  )
  ++ runs host byHand "rollway-host" "${host.set.rollway}/bin/rollway host"
)
// {
  # The change that moves Rollway's pin to a release with `rollway host`
  # writes that version in servers.nix, or fails here.
  "Rollway's first version with its server" =
    let
      inherit ((t.darwinSystem { }).config.services.boomdrive.serversList.rollway) since;
      hosts = builtins.elem "Host" rollwaysCommands;
      version = t.lockedVersion "rollway";
      starts = since != null && lib.versionAtLeast version since;
    in
    t.expect (
      rollwaysCommands != [ ]
    ) "no file of Rollway ${version} that this case knows holds its commands"
    ++
      t.expect (hosts == starts)
        "the set's Rollway ${version} ${
          if hosts then "has" else "has no"
        } `rollway host`, and nix/modules/servers.nix gives its first version with it as ${builtins.toJSON since}";

  "A command read in a tool's source" =
    let
      found = commandsOf ''
        #[derive(Subcommand)]
        enum Command {
            /// Host is a word here.
            Status,
            Host {
                #[arg(long)]
                Quiet: bool,
            },
            Run(Running),
        }
        #[derive(Subcommand)]
        enum Other {
            Screen,
        }
      '';
    in
    t.expect (
      found == [
        "Status"
        "Host"
        "Run"
      ]
    ) "the commands read are ${toString found}";
}
