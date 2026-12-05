# The runner's nix-darwin module, in darwinModules.default: services.boomdrive
# as a launchd agent of the primary user's login (design Decision 10),
# since nix-darwin installs user agents for that user alone, with the
# runner in the system profile and the service's PATH the profiles' (design
# Decision 11). Each tool of the set is installed by its own module, which
# flake.nix imports beside this one, and tools.nix sets their options
# (record 0023); drives.nix gives Flume's module each drive's stream (record
# 0028), sources.nix declares crew's source to Flume's module (record
# 0034), crew-drives.nix gives crew's module each drive's machine and its
# account's state repository (record 0032), and collector.nix turns
# Flume's and sluice's telemetry on to the collector the host names for its
# Claude Code sessions, with the runner on (record 0013 as amended on
# 2026-11-15). Once the Nix store is mounted, the agent runs
# `boomdrive run --config` with the file rendered from `accounts` and
# `settings` (design Decision 9), so nix-darwin reloads it when the package
# or the file changes, and leaves it running when neither does. The
# activation links the file at the runner's own path, as the primary user,
# for the commands a person runs by hand. As the same user, with the runner
# or without, it writes Pending You's folder where Pending You is turned on
# (record 0044, point 7), and links the herdr plugins apps.nix lists with
# herdr's own command where herdr is turned on (record 0023): the primary
# user is the set's user, and without the runner no other step runs as
# them and no agent is declared (record 0023 as amended on 2026-11-18;
# design Decision 4 of the change
# boomdrives-tools-install-on-a-machine-without-the-runner). Where the
# runner and Flume, with a package, are on, the activation then runs, as
# the primary user, after Flume's own step, Pending You's folder and
# herdr's links, activate.sh's `claude` with what sessions.nix gives it,
# which installs the set's marketplace and the plugins of the tools the
# host installs, with Pending You's server, into every Claude Code home of
# Flume's accounts and the default home by Claude Code's own commands
# (record 0044, point 3, and its amendments of 2026-11-18; design Decision
# 3 of the change every-claude-code-session-has-boomdrives-plugins).
# Beside `logFile`, the agent's log, the module declares `dataDir`, the
# runner's data folder by the runner's own rule (data-dir.nix) from the
# primary user's home and the agent's own `XDG_DATA_HOME`, and clones.nix
# declares `cloneDirs`, each kept repository's clone folder in it: each
# read-only, read wherever a host names the folder or a clone's, and set
# by none (record 0036 as amended on 2026-11-11). With crew's module on,
# the module gives crew's kept repositories,
# `services.crew.settings.repositories`, one entry for each address of
# `cloneDirs`, its `dir` the clone's folder and its `checkout` the
# runner's view under the primary user's home (kept.nix), at the module's
# own priority, so a host writes none (record 0036 as amended a third
# time on 2026-11-11). Each activation of a system that imports the
# module runs, as root and before the user's steps, activate.sh's
# `managed` on Claude Code's managed telemetry document, claude-code.nix's:
# where the runner is on and `services.boomdrive.claude-code.telemetry`
# names a collector, it writes the document every Claude Code session on
# the host reads, and otherwise it removes the set's own document, since
# nix-darwin removes no file it wrote outside `/etc` (record 0013 as
# amended on 2026-11-12). It runs the same step again on Claude Code's
# managed transcripts document, claude-code.nix's: where Flume is on, with
# the runner or without, it writes the document that keeps every
# session's transcript `services.boomdrive.claude-code.cleanupPeriodDays`
# days, and otherwise it removes the set's own (record 0046). Where the
# runner is on, each activation runs, as root and before nix-darwin loads
# its agents, activate.sh's `sign`, which keeps a copy of the package's
# runner at `/Library/Application Support/Boomdrive/boomdrive` signed with
# the host's own code-signing identity, so a person's grant of macOS
# privacy access holds for every later build, and the agent runs that
# copy (record 0047). With the runner and sluice, caches.nix keeps the
# host's check caches under the primary user's home, and the module
# declares their two compiler cache servers as user agents of that login
# (a-places-checks-share-the-hosts-caches-with-the-merge-queue).
{ packages }:
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.services.boomdrive;
  render = import ./toml.nix { inherit lib; };
  inherit (import ./accounts.nix { inherit lib; }) fileOf;
  dataDirOf = import ./data-dir.nix { inherit lib; };
  keptOf = import ./kept.nix { inherit lib; };
  claudeCode = import ./claude-code.nix { inherit lib; };
  sessions = import ./sessions.nix { inherit lib packages; };
  caches = import ./caches.nix { inherit lib; };
  file = pkgs.writeText "boomdrive-config.toml" (render (fileOf cfg));

  # Claude Code's managed telemetry document, written where the runner is
  # on and a collector is named, and removed otherwise (the change
  # every-claude-code-session-exports-to-the-hosts-collector, design
  # Decisions 6 and 8).
  telemetry = cfg.claude-code.telemetry;
  managed = lib.escapeShellArg "${claudeCode.darwinFolder}/${claudeCode.name}";
  document = pkgs.writeText claudeCode.name (builtins.toJSON (claudeCode.documentOf telemetry));
  managing =
    if cfg.enable && telemetry.collector != null then
      "/bin/sh ${./activate.sh} managed ${managed} ${document} || true\n"
    else
      "/bin/sh ${./activate.sh} managed ${managed} || true\n";

  # Claude Code's managed transcripts document, written where Flume is on,
  # whether or not the runner is, and removed otherwise (the change
  # the-set-keeps-claude-codes-transcripts-a-year, design Decisions 2 and
  # 6).
  transcriptsPath = lib.escapeShellArg "${claudeCode.darwinFolder}/${claudeCode.transcriptsName}";
  transcripts = pkgs.writeText claudeCode.transcriptsName (
    builtins.toJSON (claudeCode.transcriptsOf cfg.claude-code.cleanupPeriodDays)
  );
  keeping =
    if config.services.flume.enable then
      "/bin/sh ${./activate.sh} managed ${transcriptsPath} ${transcripts} || true\n"
    else
      "/bin/sh ${./activate.sh} managed ${transcriptsPath} || true\n";

  # herdr's own link of each plugin, where herdr is turned on and a herdr
  # and a plugin are given (apps.nix; record 0023 as amended on
  # 2026-11-18).
  linking = cfg.herdr.enable && cfg.herdr.package != null && cfg.herdr.plugins != [ ];
  plugins = lib.escapeShellArgs (
    [
      "plugins"
      (lib.getExe' cfg.herdr.package "herdr")
    ]
    ++ map toString cfg.herdr.plugins
  );

  # The runner's copy signed with the host's own identity, in a folder only
  # root writes, made before the agents load (record 0047; the change
  # the-runners-macos-grant-outlasts-a-new-build, design Decisions 3 and 6).
  runner = "${cfg.package}/bin/boomdrive";
  signedFolder = "/Library/Application Support/Boomdrive";
  signing = lib.escapeShellArgs [
    "sign"
    "/Library/Keychains/System.keychain"
    signedFolder
    runner
  ];
  # The agent's line: once the store's volume is mounted, the signed copy
  # where its source names this package's runner, and the package's own
  # runner otherwise, each holding the job's process by exec (design
  # Decision 5).
  running = [
    "run"
    "--config"
    "${file}"
  ];
  agentLine =
    "/bin/wait4path /nix/store && "
    + "if [ \"$(/bin/cat ${lib.escapeShellArg "${signedFolder}/boomdrive.source"} 2>/dev/null)\" = ${lib.escapeShellArg runner} ]; "
    + "then exec ${lib.escapeShellArgs ([ "${signedFolder}/boomdrive" ] ++ running)}; "
    + "else exec ${lib.escapeShellArgs ([ runner ] ++ running)}; fi";

  user = config.system.primaryUser;
  home = if user == null then null else config.users.users.${user}.home or null;

  # Pending You's folder, where Pending You is turned on and its package is
  # given (companions.nix; record 0044, point 7, as amended on 2026-11-18).
  writingFolder = cfg.pendingyou.enable && cfg.pendingyou.package != null;

  # Whether millpond's host configuration is linked: where its switch is on
  # with a package and an inbox named (millpond.nix).
  millponding = cfg.millpond.file != null;
  folder = pkgs.callPackage ./pendingyou-folder.nix {
    inherit home;
    inherit (cfg.pendingyou) package;
  };

  # The profiles, then the operating system's folders: never a package's
  # own folder, so the runner, what Flume launches and a person's shell run
  # one copy of each tool.
  path = [
    "/etc/profiles/per-user/${user}/bin"
    "${home}/.nix-profile/bin"
    "${home}/.local/state/nix/profile/bin"
    "/run/current-system/sw/bin"
    "/nix/var/nix/profiles/default/bin"
    "/usr/local/bin"
    "/usr/bin"
    "/bin"
    "/usr/sbin"
    "/sbin"
  ];

  # The install into Claude Code's homes, on the service's PATH and then
  # ~/.local/bin, where Claude Code's own installer puts `claude` (design
  # Decision 3 of the change every-claude-code-session-has-boomdrives-plugins).
  claude = lib.escapeShellArgs (
    [ "claude" ]
    ++ sessions.argumentsOf {
      inherit config pkgs folder;
      writing = writingFolder;
    }
  );
  claudePath = lib.concatStringsSep ":" (path ++ [ "${home}/.local/bin" ]);
in
{
  imports = [
    (import ./options.nix { inherit packages; })
    (import ./tools.nix { inherit packages; })
    (import ./apps.nix { inherit packages; })
    (import ./companions.nix { inherit packages; })
    (import ./millpond.nix { inherit packages; })
    ./drives.nix
    ./clones.nix
    ./sources.nix
    ./crew-drives.nix
    ./collector.nix
    claudeCode.module
    sessions.module
    # The check caches, from the primary user's home and the caches' folder
    # under it; a primary user with no home fails evaluation by the
    # assertion below, naming it.
    (caches.module {
      home = toString home;
      dir = "${toString home}/Library/Caches/boomdrive";
      dirText = lib.literalExpression ''"''${config.users.users.''${config.system.primaryUser}.home}/Library/Caches/boomdrive"'';
    })
  ];

  options.services.boomdrive.logFile = lib.mkOption {
    type = lib.types.path;
    default = "${home}/Library/Logs/boomdrive.log";
    defaultText = lib.literalExpression ''"''${config.users.users.''${config.system.primaryUser}.home}/Library/Logs/boomdrive.log"'';
    description = "The file the agent's standard output and standard error go to.";
  };

  # The agent's own XDG_DATA_HOME, or null where the agent has none or
  # the runner is not enabled (the change
  # the-set-names-the-runners-data-folder, design Decisions 1 and 3).
  options.services.boomdrive.dataDir = lib.mkOption {
    type = lib.types.path;
    readOnly = true;
    default = dataDirOf {
      inherit home;
      dataHome =
        config.launchd.user.agents.boomdrive.serviceConfig.EnvironmentVariables.XDG_DATA_HOME or null;
    };
    defaultText = lib.literalMD ''
      `$XDG_DATA_HOME/boomdrive` where the runner's agent is given an absolute
      `XDG_DATA_HOME` in `launchd.user.agents.boomdrive.serviceConfig.EnvironmentVariables`,
      else `.local/share/boomdrive` under the primary user's home,
      `users.users.''${config.system.primaryUser}.home`
    '';
    description = ''
      The runner's data folder, where it keeps its clones, its lock and its
      report, by the runner's own rule: `$XDG_DATA_HOME/boomdrive` where the
      agent's own environment gives an absolute `XDG_DATA_HOME`, else
      `~/.local/share/boomdrive` under the primary user's home. It is
      read-only: a host reads it wherever it names the folder, a clone's
      folder in it being `services.boomdrive.cloneDirs`'s, and sets it
      nowhere. An `XDG_DATA_HOME` the agent takes from
      outside its declaration, such as launchd's user domain, is not seen:
      a host that moves the runner's data gives the agent its own
      `XDG_DATA_HOME` in `launchd.user.agents.boomdrive.serviceConfig.EnvironmentVariables`.
    '';
  };

  config = lib.mkMerge [
    # Run as root, before the user's steps, whether or not the runner is
    # on, one step for each document: a failure says why and stops nothing
    # else.
    { system.activationScripts.postActivation.text = lib.mkBefore (managing + keeping); }

    # The primary user's home, wherever a step of the set's runs as them,
    # with the runner or without (design Decision 4 of the change
    # boomdrives-tools-install-on-a-machine-without-the-runner).
    (lib.mkIf (cfg.enable || millponding || writingFolder || linking) {
      assertions = [
        {
          assertion = user == null || home != null;
          message = "The set's steps run as nix-darwin's primary user ${toString user}, whose home users.users.${toString user}.home is not set: set it, as the home the runner's agent, its log, herdr's plugins and Pending You's folder are set up under.";
        }
      ];
    })

    (lib.mkIf cfg.enable {
      environment.systemPackages = [ cfg.package ];

      # crew's kept repositories, where crew's module is on and the runner
      # keeps a repository (design Decisions 1, 4 and 6).
      services.crew.settings.repositories =
        lib.mkIf (config.services.crew.enable && cfg.cloneDirs != { })
          (keptOf {
            inherit (cfg) cloneDirs;
            inherit home;
            root = cfg.settings.repository_root;
          });

      launchd.user.agents.boomdrive = {
        # The line waits for /nix/store, so an agent loaded at boot before
        # the store's volume is mounted waits for it, and the runner then
        # holds the job's own process by exec, which a stop's signal
        # reaches. It names the package and the file, so nix-darwin reloads
        # the agent for a new build or a new file and for nothing else. It
        # is declared here with no `command`, whose line nix-darwin makes
        # leaves no room for the choice of the signed copy.
        serviceConfig = {
          ProgramArguments = [
            "/bin/sh"
            "-c"
            agentLine
          ];
          RunAtLoad = true;
          KeepAlive = true;
          # An exit 2 is tried again no more than twice a minute.
          ThrottleInterval = 30;
          ProcessType = "Interactive";
          # A stop ends the runner alone: a `flume launch` in flight runs to
          # its end.
          AbandonProcessGroup = true;
          EnvironmentVariables = {
            HOME = home;
            PATH = lib.concatStringsSep ":" path;
          };
          StandardOutPath = cfg.logFile;
          StandardErrorPath = cfg.logFile;
        };
      };

      system = {
        requiresPrimaryUser = [ "services.boomdrive.enable" ];

        # Run as root before nix-darwin loads its agents, so a new build's
        # agent starts from its signed copy, with the operating system's own
        # security, codesign and openssl; a copy that cannot be signed says
        # why and stops nothing, the agent running the package's own runner.
        activationScripts.extraActivation.text = ''
          /usr/bin/env PATH=/usr/bin:/bin:/usr/sbin:/sbin /bin/sh ${./activate.sh} ${signing} || true
        '';

        # Activation runs as root, with root's HOME, so the link is made as the
        # primary user under their own home. A link that fails says why and
        # stops nothing else: the agent reads its own --config either way.
        activationScripts.postActivation.text = ''
          sudo --user=${lib.escapeShellArg user} -- /usr/bin/env HOME=${lib.escapeShellArg home} \
            /bin/sh ${./activate.sh} link ${file} || true
        '';
      };
    })

    # The set's user's steps, wherever each one's tool is on, with the runner
    # or without, after the runner's link where the runner is on (record
    # 0023 as amended on 2026-11-18; design Decision 4 of the change
    # boomdrives-tools-install-on-a-machine-without-the-runner). Each runs
    # as the primary user under their own home, as the link is. millpond's
    # host configuration is linked first (record 0033), then Pending
    # You's folder is written before the plugins, so Pending You for Herdr
    # finds its launcher at its first link; the plugins are linked the same
    # way, each refusal said and stopping none.
    (lib.mkIf (millponding || writingFolder || linking) {
      system = {
        requiresPrimaryUser =
          lib.optional millponding "services.boomdrive.millpond.enable"
          ++ lib.optional linking "services.boomdrive.herdr.enable"
          ++ lib.optional writingFolder "services.boomdrive.pendingyou.enable";

        activationScripts.postActivation.text =
          lib.optionalString millponding ''
            sudo --user=${lib.escapeShellArg user} -- /usr/bin/env HOME=${lib.escapeShellArg home} \
              /bin/sh ${./activate.sh} millpond ${cfg.millpond.file} || true
          ''
          + lib.optionalString writingFolder ''
            sudo --user=${lib.escapeShellArg user} -- /usr/bin/env HOME=${lib.escapeShellArg home} /bin/sh ${./activate.sh} pendingyou ${folder} ${lib.escapeShellArg folder.folder} || true
          ''
          + lib.optionalString linking ''
            sudo --user=${lib.escapeShellArg user} -- /usr/bin/env HOME=${lib.escapeShellArg home} /bin/sh ${./activate.sh} ${plugins} || true
          '';
      };
    })

    # The host's check caches' two compiler cache servers, each a user agent
    # of the primary user's login kept alive as the runner's is, whose line
    # waits for /nix/store as the runner's does (caches.nix; design
    # Decision 3 of the change
    # an-agents-checks-share-the-hosts-caches-with-the-merge-queue). Each
    # runs as an interactive job, as the runner does, since the server runs
    # the compiles of its clients, which a background job's limits would
    # slow.
    (lib.mkIf cfg.caches.enable {
      launchd.user.agents = lib.mapAttrs (name: server: {
        serviceConfig = {
          ProgramArguments = [
            "/bin/sh"
            "-c"
            "/bin/wait4path /nix/store && ${server.program}"
          ];
          RunAtLoad = true;
          KeepAlive = true;
          ProcessType = "Interactive";
          EnvironmentVariables = server.environment;
          StandardOutPath = "${home}/Library/Logs/${name}.log";
          StandardErrorPath = "${home}/Library/Logs/${name}.log";
        };
      }) (caches.serversOf cfg.caches);
    })

    # The places' server's refresh, a user agent of the same login that
    # launchd starts every `refreshSeconds`, never keeps alive and never
    # runs twice at once, whose line waits for /nix/store as the servers'
    # do (caches.nix; Decision 1 of the change
    # the-places-cache-server-sees-the-queues-writes). It runs as an
    # interactive job, as the servers do, since each compile through the
    # places' server waits for it while it holds the places' lock.
    (lib.mkIf cfg.caches.enable (
      let
        name = "boomdrive-sccache-places-refresh";
        refresh = caches.refreshOf {
          inherit (cfg) caches;
          inherit pkgs;
        };
      in
      {
        launchd.user.agents.${name}.serviceConfig = {
          ProgramArguments = [
            "/bin/sh"
            "-c"
            "/bin/wait4path /nix/store && ${refresh.program}"
          ];
          StartInterval = caches.refreshSeconds;
          ProcessType = "Interactive";
          StandardOutPath = "${home}/Library/Logs/${name}.log";
          StandardErrorPath = "${home}/Library/Logs/${name}.log";
        };
      }
    ))

    # The install into every Claude Code home, where the runner and Flume,
    # with a package, are on: after every other step of the primary user's,
    # Flume's own link of its file among them, so Flume's status reads the
    # switch's file. It says one line for each thing it could not do, and
    # stops nothing.
    (lib.mkIf (sessions.runs config) {
      system.activationScripts.postActivation.text = lib.mkAfter ''
        sudo --user=${lib.escapeShellArg user} -- /usr/bin/env HOME=${lib.escapeShellArg home} PATH=${lib.escapeShellArg claudePath} /bin/sh ${./activate.sh} ${claude} || true
      '';
    })
  ];
}
