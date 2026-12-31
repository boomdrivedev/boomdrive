# The cases on the set's servers (nix/modules/servers.nix): the job that
# keeps timber's server running for the set's user on each platform, on
# Flume's service's PATH, with its kind of log and its limits
# (the-service-manager-starts-each-resident), none where the tool, the
# server or the set's switch is off, and boom's, Rollway's and millpond's
# from the first version that has one alone, boom's started again but where
# it says by its exit that a newer one runs, millpond's in the place of the
# timer of its tick, never beside it (the-service-manager-ticks-millpond).
t:
let
  inherit (t) inputs lib outputs;

  plain = value: builtins.unsafeDiscardStringContext (toString value);

  # `system` with millpond off, whose version alone says whether it has a
  # server, for the cases on the other servers.
  noMillpond =
    system: given:
    system {
      imports = [ given ];
      services.boomdrive.millpond.enable = false;
    };

  # The servers that ask by the exit code 75 to be started again, and by 0
  # not to be.
  asks = name: name == "boom-host";

  platforms = {
    "nix-darwin" = {
      system = noMillpond t.darwinSystem;
      whole = t.darwinSystem;
      withoutSwitch =
        given:
        t.darwinOf [
          outputs.darwinModules.default
          given
        ];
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
        ++ (
          if asks name then
            t.expect (
              (given.KeepAlive.SuccessfulExit or null) == false
            ) "${name} is not started again after each exit but 0 alone"
          else
            t.expect (given.KeepAlive == true) "${name} is not started again whenever it ends"
        )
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
      system = noMillpond t.nixosSystem;
      whole = t.nixosSystem;
      withoutSwitch =
        given:
        t.nixosOf [
          outputs.nixosModules.default
          { services.boomdrive.user = "alice"; }
          given
        ];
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
        ++ (
          if asks name then
            t.expect (
              job.serviceConfig.Restart == "on-failure"
              && toString (job.serviceConfig.RestartForceExitStatus or "") == "75"
              && toString (job.serviceConfig.SuccessExitStatus or "") == "75"
            ) "${name} is not started again after each exit but 0 alone, with 75 no failure"
          else
            t.expect (job.serviceConfig.Restart == "always") "${name} is not started again whenever it ends"
        )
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

  # Settings with boom on and its server turned on by hand, whatever the
  # version that has it.
  boomByHand = {
    services.boom.enable = true;
    services.boomdrive.servers.boom.enable = true;
  };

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
    "millpond-host"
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

  # Settings with the millpond `version`, and a drive named where `named`.
  millpondOf =
    version: named:
    { pkgs, ... }:
    {
      services.boomdrive.millpond = {
        enable = true;
        package = ownOf "millpond" version pkgs;
        drives = lib.optional named "home";
      };
    };
  # `evaluated` runs `millpond host` where `hosts`, and has the timer of
  # millpond's tick where `timed`.
  millpondRuns =
    host: what: evaluated: hosts: timed:
    let
      tick = "boomdrive-millpond-tick";
      timer =
        builtins.hasAttr tick (host.jobsOf evaluated)
        || builtins.hasAttr tick (evaluated.config.systemd.user.timers or { });
    in
    t.expect (t.failures evaluated == [ ]) "a system ${what} fails: ${toString (t.failures evaluated)}"
    ++
      t.expect (builtins.hasAttr "millpond-host" (host.jobsOf evaluated) == hosts)
        "a system ${what} ${if hosts then "does not run" else "runs"} millpond host"
    ++
      t.expect (timer == timed)
        "a system ${what} ${if timed then "has no" else "has the"} timer of millpond's tick";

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

  # Whether clap's subcommand `Host` in the source `text` takes `--managed`,
  # or null where the text holds no such subcommand.
  hostIsManaged =
    text:
    let
      after = marker: lib.splitString marker text;
      fields = lib.head (lib.splitString "\n    }" (lib.elemAt (after "\n    Host {") 1));
    in
    if builtins.length (after "\n    Host {") > 1 then
      lib.hasInfix "\n        managed: bool" fields
    else if builtins.length (after "\n    Host,") > 1 then
      false
    else
      null;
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
# boom's job comes on by the one value `since`, never before it, since an
# older boom ends at once beside a `boom host` that a command started.
// onEach "boom's server" (
  _: host:
  let
    inherit ((host.system { }).config.services.boomdrive.serversList.boom) since;
    of =
      version:
      host.system (
        { pkgs, ... }:
        {
          services.boom = {
            enable = true;
            package = ownOf "boom" version pkgs;
          };
        }
      );
    managed = host.system boomByHand;
    both = [
      "boom-host"
      "timber-serve"
    ];
  in
  declares host "with a boom of no version" (of null) [ "timber-serve" ]
  ++ declares host "with the boom 0.48.1" (of "0.48.1") [ "timber-serve" ]
  ++ declares host "with the boom 0.52.0" (of "0.52.0") [ "timber-serve" ]
  ++ lib.optionals (since != null) (declares host "with the boom ${since}" (of since) both)
  ++ declares host "with boom's server turned on by hand" managed both
  ++ runs host managed "boom-host" "${host.set.boom}/bin/boom host --managed"
)
// onEach "A server turned off" (
  _: host:
  declares host "with boom's server on and timber's off" (host.system {
    imports = [ boomByHand ];
    services.boomdrive.servers.timber.enable = false;
  }) [ "boom-host" ]
  ++ declares host "with boom's server on and boom off" (host.system {
    services.boomdrive.servers.boom.enable = true;
  }) [ "timber-serve" ]
  ++ declares host "with timber off" (host.system { services.timber.enable = false; }) [ ]
  ++ declares host "with no package of timber's" (host.system { services.timber.package = null; }) [ ]
  ++ declares host "with every tool on and the set's switch off" host.without [ ]
)
// onEach "A server with no settings" (
  _: host:
  let
    evaluated = host.system {
      imports = [ boomByHand ];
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
// onEach "millpond's server in the place of its timer" (
  _: host:
  let
    hosted = host.whole (millpondOf "0.6.0" true);
    byHand = host.whole {
      imports = [ (millpondOf "0.5.0" true) ];
      services.boomdrive.servers.millpond.enable = true;
    };
    off = host.whole {
      imports = [ (millpondOf "0.6.0" true) ];
      services.boomdrive.servers.millpond.enable = false;
    };
  in
  millpondRuns host "with the millpond 0.6.0 and a drive" hosted true false
  ++
    runs host hosted "millpond-host"
      "${hosted.config.services.boomdrive.millpond.package}/bin/millpond host"
  ++ millpondRuns host "with the millpond 0.6.0 and no drive" (host.whole (
    millpondOf "0.6.0" false
  )) true false
  ++ millpondRuns host "with the millpond 0.5.0 and a drive" (host.whole (
    millpondOf "0.5.0" true
  )) false true
  ++ millpondRuns host "with a millpond of no version and a drive" (host.whole (
    millpondOf null true
  )) false true
  ++ millpondRuns host "with millpond's server turned off" off false false
  ++ millpondRuns host "with an old millpond's server turned on by hand" byHand true false
  ++
    millpondRuns host "without the set's switch, with the millpond 0.6.0 and a drive"
      (host.withoutSwitch (millpondOf "0.6.0" true))
      true
      false
  ++
    millpondRuns host "without the set's switch, with the millpond 0.6.0 and no drive"
      (host.withoutSwitch (millpondOf "0.6.0" false))
      false
      false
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
  # The change that moves boom's pin to a release with `boom host --managed`
  # writes that version in servers.nix, or fails here.
  "boom's first version with its managed server" =
    let
      inherit ((t.darwinSystem { }).config.services.boomdrive.serversList.boom) since;
      managed = hostIsManaged (builtins.readFile "${inputs.boom}/crates/boom/src/cli.rs");
      version = t.lockedVersion "boom";
      starts = since != null && lib.versionAtLeast version since;
    in
    t.expect (managed != null) "boom ${version} has no `boom host` where this case reads it"
    ++
      t.expect (managed == null || managed == starts)
        "the set's boom ${version} ${
          if managed == true then "knows" else "does not know"
        } `boom host --managed`, and nix/modules/servers.nix gives its first version with it as ${builtins.toJSON since}";

  "The flag of boom host read in its source" =
    let
      read = map hostIsManaged [
        "enum Command {\n    Host,\n    Page {\n        managed: bool,\n    },\n}"
        "enum Command {\n    Host {\n        #[arg(long)]\n        managed: bool,\n    },\n}"
        "enum Command {\n    Host {\n        quiet: bool,\n    },\n    Page {\n        managed: bool,\n    },\n}"
        "enum Command {\n    Page,\n}"
      ];
    in
    t.expect (
      read == [
        false
        true
        false
        null
      ]
    ) "the flags read are ${builtins.toJSON read}";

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

  # nix-darwin runs extraActivation before it loads an agent.
  "The timer of the tick ends first on nix-darwin" =
    let
      textOf =
        version:
        plain (t.darwinSystem (millpondOf version true))
          .config.system.activationScripts.extraActivation.text;
      ended = "launchctl unload /Users/alice/Library/LaunchAgents/org.nixos.boomdrive-millpond-tick.plist";
    in
    t.expect (lib.hasInfix ended (textOf "0.6.0")) "extraActivation does not end the timer of the tick: ${textOf "0.6.0"}"
    ++ t.expect (
      !(lib.hasInfix "boomdrive-millpond-tick" (textOf "0.5.0"))
    ) "extraActivation ends the timer of a millpond with no millpond host";

  "The timer of the tick ends first on NixOS" =
    let
      unit = (t.nixosSystem (millpondOf "0.6.0" true)).config.systemd.user.services.millpond-host;
      ended = [
        "boomdrive-millpond-tick.timer"
        "boomdrive-millpond-tick.service"
      ];
    in
    t.expect (lib.all (name: builtins.elem name unit.conflicts && builtins.elem name unit.after) ended)
      "millpond-host conflicts with ${toString unit.conflicts} and starts after ${toString unit.after}, not ${toString ended}";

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
