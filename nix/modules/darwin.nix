# The set's nix-darwin module, in darwinModules.default. It runs no runner
# (a-host-has-no-runner): `services.boomdrive.enable` is the set's switch,
# which turns on each tool of the set
# (the-sets-switch-runs-flume-host-and-sluices-daemon-and-no-runner). Each
# tool is installed by its own module, which flake.nix imports beside this
# one, and tools.nix sets their options
# (each-tools-module-writes-its-own-file-from-one-option-per-key): with
# the set's switch, Flume's module runs `flume host` as its launchd agent
# `flume-host`, and sluice's runs `sluice daemon`
# (the-service-manager-starts-each-resident), and servers.nix runs timber's
# server and, from its first version with `--managed`, boom's.
# collector.nix turns Flume's and sluice's telemetry on to the collector the host names for its Claude
# Code sessions, with the set's switch on
# (the-module-gives-each-tool-the-settings-the-set-knows), and
# drive-variables.nix gives Flume's agents boom's drive variable,
# `BOOM_DRIVE`, where boom is on, with the set's switch or without
# (flumes-agents-take-booms-drive-variable-where-boom-is-on), and
# set-versions.nix gives Flume's configuration the set's version, from the
# tag `services.boomdrive.version` holds, which the flake that pins the
# set fills with lib.pinnedTag, and each tool's version in `[set]`
# wherever Flume is on and that option holds a tag, with the set's switch
# or without (the-set-gives-flume-its-versions-in-host-set;
# flume-reads-the-sets-versions-from-its-managed-layers-set-table). As the primary
# user, the set's user, with the set's switch or without, the activation
# links millpond's host configuration where millpond is turned on, writes
# herdr's configuration, which starts each pane's shell in login mode,
# where herdr is turned on and their home has none
# (the-set-starts-herdrs-pane-shells-in-login-mode), and links the herdr
# plugins apps.nix lists with herdr's own command where herdr is turned
# on, and writes SecretSpec's user-global file from the provider the host
# names where SecretSpec is turned on and their home has none
# (the-set-writes-secretspecs-provider-only-where-a-user-has-none;
# secretspec.nix); without the set's switch no other step runs as them.
# Where
# the set's switch and Flume, with a package, are on, the activation then
# runs, as the primary user, after Flume's own step and herdr's links,
# activate.sh's `claude` with what sessions.nix gives it, which installs
# the set's marketplace and the plugins of the tools the host installs
# into every Claude Code home of Flume's accounts and the default home by
# Claude Code's own commands
# (the-set-installs-its-plugins-into-claude-code-only-by-claude-codes-own-commands).
# Each activation of a system that imports the module runs, as root and
# before the user's steps, activate.sh's `managed` on Claude Code's managed
# telemetry document, claude-code.nix's: where the set's switch is on and
# `services.boomdrive.claude-code.telemetry` names a collector, it writes
# the document every Claude Code session on the host reads, and otherwise
# it removes the set's own document, since nix-darwin removes no file it
# wrote outside `/etc`
# (the-set-sends-claude-codes-telemetry-only-to-the-hosts-collector). It
# runs the same step again on Claude Code's managed transcripts document,
# claude-code.nix's: where Flume is on, with the set's switch or without,
# it writes the document that keeps every session's transcript
# `services.boomdrive.claude-code.cleanupPeriodDays` days, and otherwise
# it removes the set's own
# (the-set-keeps-claude-codes-transcripts-a-year-wherever-it-installs-flume).
# Wherever Flume's module declares its agent `flume-host`, Flume on with a
# package, with the set's switch or without, each activation runs, as root
# and before nix-darwin loads its agents, activate.sh's `sign`, which
# keeps a copy of the package's flume at
# `/Library/Application Support/Boomdrive/flume` signed with the host's
# own code-signing identity, `Boomdrive runner`, so a person's grant of
# macOS privacy access to `flume host` holds for every later build, with
# the package's `flume.version` beside it, so the copy gives the version
# its package installed
# (a-tool-reads-its-version-from-the-package-that-installed-it), and
# the agent runs that copy where it is of the agent's own package, and the
# package's own flume where it is not; every other key of the agent is
# Flume's module's (on-macos-flume-hosts-service-runs-a-signed-copy).
# With the set's switch and sluice, caches.nix keeps the host's check
# caches under the primary user's home, and the module declares their two
# compiler cache servers as user agents of that login
# (a-places-checks-share-the-hosts-caches-with-the-merge-queue).
# agent-users.nix makes the agents' two users where the host turns on
# `services.boomdrive.agentUsers.enable`, off by default
# (a-persons-own-mac-with-no-cloud-runs-agents-as-the-person;
# agents-run-as-two-users-of-their-own).
{ packages, pins }:
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.services.boomdrive;
  claudeCode = import ./claude-code.nix { inherit lib; };
  sessions = import ./sessions.nix { inherit lib packages; };
  caches = import ./caches.nix { inherit lib; };
  interval = import ./interval.nix;

  # Claude Code's managed telemetry document, written where the set's
  # switch is on and a collector is named, and removed otherwise
  # (the-set-sends-claude-codes-telemetry-only-to-the-hosts-collector).
  telemetry = cfg.claude-code.telemetry;
  managed = lib.escapeShellArg "${claudeCode.darwinFolder}/${claudeCode.name}";
  document = pkgs.writeText claudeCode.name (builtins.toJSON (claudeCode.documentOf telemetry));
  managing =
    if cfg.enable && telemetry.collector != null then
      "/bin/sh ${./activate.sh} managed ${managed} ${document} || true\n"
    else
      "/bin/sh ${./activate.sh} managed ${managed} || true\n";

  # Claude Code's managed transcripts document, written where Flume is on,
  # whether or not the set's switch is, and removed otherwise
  # (the-set-keeps-claude-codes-transcripts-a-year-wherever-it-installs-flume).
  transcriptsPath = lib.escapeShellArg "${claudeCode.darwinFolder}/${claudeCode.transcriptsName}";
  transcripts = pkgs.writeText claudeCode.transcriptsName (
    builtins.toJSON (claudeCode.transcriptsOf cfg.claude-code.cleanupPeriodDays)
  );
  keeping =
    if config.services.flume.enable then
      "/bin/sh ${./activate.sh} managed ${transcriptsPath} ${transcripts} || true\n"
    else
      "/bin/sh ${./activate.sh} managed ${transcriptsPath} || true\n";

  # herdr's configuration, the set's file with login mode, where the module
  # installs herdr: written only where the primary user has none, so a
  # host's own file stays as it is
  # (the-set-starts-herdrs-pane-shells-in-login-mode).
  configuring = cfg.herdr.enable && cfg.herdr.package != null;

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

  # Flume's agent, which Flume's module declares where Flume is on with a
  # package, and its copy signed with the host's own identity, in a folder
  # only root writes, made before the agents load
  # (on-macos-flume-hosts-service-runs-a-signed-copy), with the package's
  # `flume.version` beside it, which the copy reads for its version
  # (a-tool-reads-its-version-from-the-package-that-installed-it).
  flume = config.services.flume;
  hosting = flume.enable && flume.package != null;
  program = lib.getExe' flume.package "flume";
  signedFolder = "/Library/Application Support/Boomdrive";
  signing = lib.escapeShellArgs [
    "sign"
    "/Library/Keychains/System.keychain"
    signedFolder
    program
  ];
  # The agent's line: once the store's volume is mounted, the signed copy
  # where its source names this package's flume, and the package's own
  # flume otherwise, each holding the job's process by exec.
  agentLine =
    "/bin/wait4path /nix/store && "
    + "if [ \"$(/bin/cat ${lib.escapeShellArg "${signedFolder}/flume.source"} 2>/dev/null)\" = ${lib.escapeShellArg program} ]; "
    + "then exec ${lib.escapeShellArg "${signedFolder}/flume"} host; "
    + "else exec ${lib.escapeShellArg program} host; fi";

  user = config.system.primaryUser;
  home = if user == null then null else config.users.users.${user}.home or null;

  # Whether millpond's host configuration is linked: where its switch is on
  # with a package and a drive named (millpond.nix).
  millponding = cfg.millpond.file != null;

  # Whether SecretSpec's file is written: where its switch is on with a
  # package and a provider named (secretspec.nix).
  secretspecing = cfg.secretspec.file != null;

  # The profiles, then the operating system's folders: never a package's
  # own folder, so the set's steps, what Flume launches and a person's
  # shell run one copy of each tool.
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

  # The install into Claude Code's homes, on the profiles' PATH and then
  # ~/.local/bin, where Claude Code's own installer puts `claude`.
  claude = lib.escapeShellArgs ([ "claude" ] ++ sessions.argumentsOf { inherit config pkgs; });
  claudePath = lib.concatStringsSep ":" (path ++ [ "${home}/.local/bin" ]);
in
{
  imports = [
    ./options.nix
    (import ./tools.nix { inherit packages; })
    (import ./apps.nix { inherit packages; })
    (import ./millpond.nix {
      inherit packages;
      platform = "darwin";
    })
    (import ./headwater.nix { inherit packages; })
    (import ./rollway.nix { inherit packages; })
    (import ./secretspec.nix { inherit packages; })
    # Each server of the set's that no tool's own module starts, on the PATH
    # of Flume's service, the profiles' and then ~/.local/bin.
    (import ./servers.nix {
      inherit packages pins;
      path = claudePath;
      platform = "darwin";
    })
    (import ./agent-users.nix { platform = "darwin"; })
    (import ./checks-reach.nix { platform = "darwin"; })
    ./collector.nix
    ./drive-variables.nix
    (import ./set-versions.nix { inherit packages pins; })
    claudeCode.module
    # The check caches, from the primary user's home and the caches' folder
    # under it; a primary user with no home fails evaluation by the
    # assertion below, naming it.
    (caches.module {
      home = toString home;
      dir = "${toString home}/Library/Caches/boomdrive";
      dirText = lib.literalExpression ''"''${config.users.users.''${config.system.primaryUser}.home}/Library/Caches/boomdrive"'';
    })
  ];

  config = lib.mkMerge [
    # Run as root, before the user's steps, whether or not the set's switch
    # is on, one step for each document: a failure says why and stops
    # nothing else.
    { system.activationScripts.postActivation.text = lib.mkBefore (managing + keeping); }

    # The primary user's home, wherever a step of the set's runs as them,
    # with the set's switch or without.
    (lib.mkIf (cfg.enable || millponding || configuring || secretspecing) {
      assertions = [
        {
          assertion = user == null || home != null;
          message = "The set's steps run as nix-darwin's primary user ${toString user}, whose home users.users.${toString user}.home is not set: set it, as the home the set's steps and herdr's plugins are set up under.";
        }
      ];
    })

    # The set's switch runs the set's steps as the primary user.
    (lib.mkIf cfg.enable { system.requiresPrimaryUser = [ "services.boomdrive.enable" ]; })

    # Flume's agent runs its signed copy, its line given over Flume's
    # module's own, wherever that module declares it. The copy is signed as
    # root before nix-darwin loads its agents, so a new build's agent
    # starts from it, with the operating system's own security, codesign
    # and openssl, and keeps the package's `flume.version` beside it, so it
    # gives the version its package installed
    # (a-tool-reads-its-version-from-the-package-that-installed-it); a
    # copy that cannot be signed, or whose version file cannot be kept,
    # says why and stops nothing, the agent running the package's own
    # flume.
    (lib.mkIf hosting {
      launchd.user.agents.flume-host.serviceConfig.ProgramArguments = lib.mkForce [
        "/bin/sh"
        "-c"
        agentLine
      ];
      system.activationScripts.extraActivation.text = ''
        /usr/bin/env PATH=/usr/bin:/bin:/usr/sbin:/sbin /bin/sh ${./activate.sh} ${signing} || true
      '';
    })

    # The set's user's steps, wherever each one's tool is on, with the set's
    # switch or without. Each runs as the primary user under their own
    # home, since activation runs as root, with root's HOME. millpond's host
    # configuration is linked first, then herdr's configuration is written
    # where the home has none, then the plugins are linked, then
    # SecretSpec's file is written where the home has none, each refusal
    # said and stopping none.
    (lib.mkIf (millponding || configuring || secretspecing) {
      system = {
        requiresPrimaryUser =
          lib.optional millponding "services.boomdrive.millpond.enable"
          ++ lib.optional configuring "services.boomdrive.herdr.enable"
          ++ lib.optional secretspecing "services.boomdrive.secretspec.provider";

        activationScripts.postActivation.text =
          lib.optionalString millponding ''
            sudo --user=${lib.escapeShellArg user} -- /usr/bin/env HOME=${lib.escapeShellArg home} \
              /bin/sh ${./activate.sh} millpond ${cfg.millpond.file} || true
          ''
          + lib.optionalString configuring ''
            sudo --user=${lib.escapeShellArg user} -- /usr/bin/env HOME=${lib.escapeShellArg home} /bin/sh ${./activate.sh} herdr ${./herdr-config.toml} || true
          ''
          + lib.optionalString linking ''
            sudo --user=${lib.escapeShellArg user} -- /usr/bin/env HOME=${lib.escapeShellArg home} /bin/sh ${./activate.sh} ${plugins} || true
          ''
          + lib.optionalString secretspecing ''
            sudo --user=${lib.escapeShellArg user} -- /usr/bin/env HOME=${lib.escapeShellArg home} /bin/sh ${./activate.sh} secretspec ${cfg.secretspec.file} || true
          '';
      };
    })

    # The host's check caches' two compiler cache servers, each a user agent
    # of the primary user's login kept alive, whose line waits for
    # /nix/store (caches.nix;
    # a-places-checks-share-the-hosts-caches-with-the-merge-queue). Each
    # runs as an interactive job, since the server runs the compiles of its
    # clients, which a background job's limits would slow.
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
    # do (caches.nix;
    # the-places-compiler-cache-server-starts-again-when-no-compile-runs-through-it),
    # each run ended at `refreshBound` by interval.nix's lines
    # (each-interval-job-of-the-set-ends-a-run-at-its-bound). It runs as an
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
          ProgramArguments = interval.darwinArguments {
            inherit name;
            bound = caches.refreshBound;
            line = "/bin/wait4path /nix/store && ${refresh.program}";
          };
          StartInterval = caches.refreshSeconds;
          ProcessType = "Interactive";
          StandardOutPath = "${home}/Library/Logs/${name}.log";
          StandardErrorPath = "${home}/Library/Logs/${name}.log";
        };
      }
    ))

    # The install into every Claude Code home, where the set's switch and
    # Flume, with a package, are on: after every other step of the primary
    # user's, Flume's own link of its file among them, so Flume's status
    # reads the switch's file. It says one line for each thing it could not
    # do, and stops nothing.
    (lib.mkIf (sessions.runs config) {
      system.activationScripts.postActivation.text = lib.mkAfter ''
        sudo --user=${lib.escapeShellArg user} -- /usr/bin/env HOME=${lib.escapeShellArg home} PATH=${lib.escapeShellArg claudePath} /bin/sh ${./activate.sh} ${claude} || true
      '';
    })
  ];
}
