# The cases on the tools' own modules
# (each-tools-module-writes-its-own-file-from-one-option-per-key):
# Flume's, sluice's, timber's and boom's modules, each as its
# flake gives it, imported by the platform's Boomdrive module and given
# again beside it, and what the Boomdrive module sets of their options.
# Each case runs on nix-darwin and on NixOS, unless it names a platform.
t:
let
  inherit (t) inputs lib outputs;

  tools = [
    "boom"
    "flume"
    "sluice"
    "timber"
  ];

  # Each tool's file, by the name its module writes it under.
  fileNames = {
    flume = "flume-config.toml";
    sluice = "sluice-config.toml";
    timber = "timber-config.toml";
  };

  # nix-darwin's activation, as text: a regular expression may not hold a
  # store path.
  darwinActivation =
    evaluated:
    builtins.unsafeDiscardStringContext evaluated.config.system.activationScripts.postActivation.text;
  # NixOS's user activation snippets, by name, as the modules define them:
  # the option's value is the one script they make.
  userScripts =
    evaluated: lib.foldl' (a: b: a // b) { } evaluated.options.system.userActivationScripts.definitions;

  platforms = {
    "nix-darwin" = {
      modules = outputs.darwinModules;
      set = outputs.packages.aarch64-darwin;
      system = t.darwinSystem;
      systemOf = t.darwinOf;
      # timber's and boom's flakes' own modules for the platform.
      timber = inputs.timber.darwinModules.timber;
      boom = inputs.boom.darwinModules.boom;
      # A tool's activation: the lines of the system's that name its file.
      activationOf =
        evaluated: tool:
        lib.concatStringsSep "\n" (
          lib.filter (lib.hasInfix fileNames.${tool}) (lib.splitString "\n" (darwinActivation evaluated))
        );
    };
    NixOS = {
      modules = outputs.nixosModules;
      set = outputs.packages.x86_64-linux;
      system = t.nixosSystem;
      systemOf = t.nixosOf;
      timber = inputs.timber.nixosModules.timber;
      boom = inputs.boom.nixosModules.boom;
      # A tool's activation: its user activation snippet's text.
      activationOf =
        evaluated: tool: builtins.unsafeDiscardStringContext ((userScripts evaluated).${tool}.text or "");
    };
  };

  onEach =
    scenario: check:
    lib.mapAttrs' (platform: host: {
      name = "${scenario} on ${platform}";
      value = check platform host;
    }) platforms;

  # The files an option is written in, as nix records each declaration's
  # position whatever `_file` its module carries: sluice's module carries
  # none, so its `declarations` name the file that imports it.
  filesOf = option: map (position: toString position.file) option.declarationPositions;
  # Each option of `services.<tool>` with no declaration in the tool's
  # input, or declared again in a file outside it, by its name and its
  # files.
  outsideOf =
    tool: options:
    let
      source = "${toString inputs.${tool}.outPath}/";
      check =
        option:
        let
          name = lib.showOption option.loc;
          files = filesOf option;
          stray = lib.filter (file: !(lib.hasPrefix source file)) files;
        in
        lib.optional (!lib.any (lib.hasPrefix source) files || stray != [ ]) "${name} in ${toString files}";
    in
    lib.concatMap check (lib.collect lib.isOption options);

  ownOptions =
    platform:
    { system, ... }:
    let
      inherit (system { }) options;
    in
    lib.concatMap (
      tool:
      let
        outside = outsideOf tool options.services.${tool};
      in
      t.expect (options.services ? ${tool}) "the ${platform} system declares no services.${tool}"
      ++ t.expect (
        outside == [ ]
      ) "the ${platform} system declares ${lib.concatStringsSep ", " outside}, outside ${tool}'s input"
    ) tools
    ++ t.expect (!(options.services ? crew)) "the ${platform} system declares services.crew";

  reExported =
    platform:
    { modules, systemOf, ... }:
    let
      names = [
        "boom"
        "boomdrive"
        "default"
        "flume"
        "sluice"
        "timber"
      ];
      inherit (systemOf [ modules.sluice ]) options;
      outside = outsideOf "sluice" options.services.sluice;
    in
    t.expect (
      builtins.attrNames modules == names
    ) "the ${platform} modules are ${toString (builtins.attrNames modules)}, not ${toString names}"
    ++ t.expect (
      options.services ? sluice.enable
    ) "a ${platform} system of sluice's module alone declares no services.sluice.enable"
    ++
      t.expect (outside == [ ])
        "a ${platform} system of sluice's module alone declares ${lib.concatStringsSep ", " outside}, outside sluice's input"
    ++ t.expect (
      !(options.services ? boomdrive)
    ) "a ${platform} system of sluice's module alone declares services.boomdrive";

  # A system of `default` and `boomdrive` both: nix refuses an option
  # declared twice, so it evaluates only where the two are taken once.
  twice =
    platform:
    { modules, system, ... }:
    let
      failures = builtins.tryEval (
        builtins.deepSeq (t.failures (system modules.boomdrive)) (t.failures (system modules.boomdrive))
      );
    in
    t.expect failures.success "a ${platform} system that imports default and boomdrive does not evaluate"
    ++ t.expect (
      !failures.success || failures.value == [ ]
    ) "a ${platform} system that imports default and boomdrive fails: ${toString failures.value}";

  # A system of the runner's, of the platform's `default` and timber's
  # flake's own module both: timber's key takes it once.
  timberBeside =
    platform:
    { system, timber, ... }:
    let
      failures = builtins.tryEval (
        builtins.deepSeq (t.failures (system timber)) (t.failures (system timber))
      );
    in
    t.expect failures.success "a ${platform} system that imports default and timber's own module does not evaluate"
    ++
      t.expect (!failures.success || failures.value == [ ])
        "a ${platform} system that imports default and timber's own module fails: ${toString failures.value}";

  # A system of the runner's with boom on, of the platform's `default` and
  # boom's flake's own module both: boom's key takes it once, and the
  # profile holds the set's boom once.
  boomBeside =
    platform:
    {
      system,
      boom,
      set,
      ...
    }:
    let
      evaluated = system {
        imports = [ boom ];
        services.boom.enable = true;
      };
      failures = builtins.tryEval (builtins.deepSeq (t.failures evaluated) (t.failures evaluated));
      held = lib.filter (path: path == set.boom.outPath) (
        map (p: p.outPath) evaluated.config.environment.systemPackages
      );
    in
    t.expect failures.success "a ${platform} system that imports default and boom's own module does not evaluate"
    ++
      t.expect (!failures.success || failures.value == [ ])
        "a ${platform} system that imports default and boom's own module fails: ${toString failures.value}"
    ++
      t.expect (!failures.success || builtins.length held == 1)
        "a ${platform} system that imports default and boom's own module holds the set's boom ${toString (builtins.length held)} times, not once";

  profileOf = evaluated: map (p: p.outPath) evaluated.config.environment.systemPackages;

  runnerAlone =
    platform:
    { system, ... }:
    let
      evaluated = system { };
      inherit (evaluated.config.services)
        flume
        sluice
        timber
        ;
    in
    t.expect flume.enable "a ${platform} system of the runner alone leaves Flume's module off"
    ++ t.expect sluice.enable "a ${platform} system of the runner alone leaves sluice's module off"
    ++ t.expect sluice.daemon.enable "a ${platform} system of the runner alone leaves sluice's daemon off"
    ++ t.expect timber.enable "a ${platform} system of the runner alone leaves timber's module off"
    ++ t.expect (
      !(evaluated.options.services ? crew)
    ) "a ${platform} system of the runner alone declares services.crew"
    ++ t.expect (
      t.failures evaluated == [ ]
    ) "a ${platform} system of the runner alone fails: ${toString (t.failures evaluated)}";

  # The service that keeps `sluice daemon` running, as sluice's own module
  # declares it on each platform, or null where it declares none.
  daemonOf = {
    "nix-darwin" = evaluated: evaluated.config.launchd.user.agents.sluice or null;
    NixOS = evaluated: evaluated.config.systemd.user.services.sluice or null;
  };

  # The runner's switch turns sluice's daemon on, so sluice's own module
  # keeps `sluice daemon` running and says so in sluice's file; a host's
  # `false` wins, and without the runner the daemon is the host's
  # (the-service-manager-starts-each-resident).
  daemonKept =
    platform:
    { system, ... }:
    let
      evaluated = system { };
      daemon = daemonOf.${platform} evaluated;
      # The daemon's command line: the agent's program on nix-darwin, the
      # unit's ExecStart on NixOS, with systemd's quotes taken out.
      line =
        if daemon == null then
          ""
        else if platform == "nix-darwin" then
          lib.concatStringsSep " " daemon.serviceConfig.ProgramArguments
        else
          builtins.replaceStrings [ "\"" ] [ "" ] daemon.serviceConfig.ExecStart;
    in
    t.expect (
      evaluated.config.services.sluice.settings.daemon.managed == true
    ) "sluice's settings of a ${platform} system of the runner alone do not say [daemon] managed = true"
    ++ t.expect (
      daemon != null
    ) "a ${platform} system of the runner alone declares no service of sluice's daemon"
    ++ t.expect (lib.hasInfix "sluice daemon" line) "the ${platform} service of sluice's daemon runs ${line}, not `sluice daemon`"
    ++ t.expect (
      platform != "NixOS" || evaluated.config.users.users.alice.linger == true
    ) "alice, who runs sluice's daemon on NixOS, does not linger";

  daemonOff =
    platform:
    { system, ... }:
    let
      evaluated = system { services.sluice.daemon.enable = false; };
      inherit (evaluated.config.services) sluice;
    in
    t.expect (
      t.failures evaluated == [ ]
    ) "a ${platform} system that keeps sluice's daemon off fails: ${toString (t.failures evaluated)}"
    ++ t.expect (
      !sluice.daemon.enable
    ) "a ${platform} system that sets services.sluice.daemon.enable = false keeps sluice's daemon on"
    ++ t.expect sluice.enable "a ${platform} system that keeps sluice's daemon off turns sluice's module off"
    ++ t.expect (
      daemonOf.${platform} evaluated == null
    ) "a ${platform} system that keeps sluice's daemon off declares a service of sluice's daemon";

  daemonWithoutRunner =
    platform:
    { systemOf, modules, ... }:
    let
      # On NixOS, sluice's user is the set's, alice.
      evaluated = systemOf (
        [
          modules.default
          { services.sluice.enable = true; }
        ]
        ++ lib.optional (platform == "NixOS") { services.boomdrive.user = "alice"; }
      );
    in
    t.expect (t.failures evaluated == [ ])
      "a ${platform} system of sluice's module without the runner fails: ${toString (t.failures evaluated)}"
    ++ t.expect (
      !evaluated.config.services.sluice.daemon.enable
    ) "a ${platform} system without the runner turns sluice's daemon on"
    ++ t.expect (
      daemonOf.${platform} evaluated == null
    ) "a ${platform} system without the runner declares a service of sluice's daemon";

  setsPackages =
    platform:
    { system, set, ... }:
    let
      evaluated = system { };
      profile = profileOf evaluated;
    in
    t.expect (
      t.failures evaluated == [ ]
    ) "a ${platform} system with the set's switch fails: ${toString (t.failures evaluated)}"
    ++
      lib.concatMap
        (
          name:
          t.expect (builtins.elem set.${name}.outPath
            profile
          ) "the ${platform} system profile holds no set's ${name}"
        )
        [
          "flume"
          "sluice"
          "timber"
        ]
    ++ t.expect (
      !builtins.elem set.boomdrive.outPath profile
    ) "the ${platform} system profile holds the set's boomdrive"
    ++ t.expect (
      !lib.any (p: (p.pname or p.name or "") == "crew") evaluated.config.environment.systemPackages
    ) "the ${platform} system profile holds a crew";

  # The three tools' users on NixOS, and again with sluice's own.
  usersOf =
    given:
    let
      inherit ((t.nixosSystem given).config.services)
        flume
        sluice
        timber
        ;
    in
    {
      flume = flume.user;
      sluice = sluice.user;
      timber = timber.user;
    };
  runnersUsers = usersOf { };
  sluicesUser = usersOf { services.sluice.user = "bob"; };

  # A host's `enable` or `package` of a tool, over the Boomdrive module's.
  ownFlumeFile =
    platform:
    {
      system,
      set,
      activationOf,
      ...
    }:
    let
      evaluated = system { services.flume.enable = false; };
    in
    t.expect (
      t.failures evaluated == [ ]
    ) "a ${platform} system that keeps its own Flume file fails: ${toString (t.failures evaluated)}"
    ++
      t.expect (activationOf evaluated "flume" == "")
        "the ${platform} activation of a host that keeps its own Flume file links Flume's: ${activationOf evaluated "flume"}"
    ++ t.expect (
      !builtins.elem set.flume.outPath (profileOf evaluated)
    ) "the ${platform} system profile of a host that keeps its own Flume file holds the set's Flume";

  # A Flume of the host's own, laid out as a package with a bin: the
  # profile holds it and not the set's, and Flume's activation links the
  # file it links with the set's.
  ownFlume =
    platform:
    {
      system,
      set,
      activationOf,
      ...
    }:
    let
      setOne = system { };
      own = system (
        { pkgs, ... }:
        {
          services.flume.package = pkgs.runCommand "own-flume" { } ''
            mkdir -p "$out/bin"
            touch "$out/bin/flume"
          '';
        }
      );
      profile = profileOf own;
      linked = activationOf own "flume";
    in
    t.expect (
      t.failures own == [ ]
    ) "a ${platform} system with the host's own Flume fails: ${toString (t.failures own)}"
    ++ t.expect (builtins.elem own.config.services.flume.package.outPath profile) "the ${platform} system profile holds no host's own Flume"
    ++ t.expect (
      !builtins.elem set.flume.outPath profile
    ) "the ${platform} system profile holds the set's Flume beside the host's own"
    ++ t.expect (lib.hasInfix fileNames.flume linked) "the ${platform} activation with the host's own Flume links no Flume's file"
    ++
      t.expect (linked == activationOf setOne "flume")
        "the ${platform} activation of Flume's file with the host's own Flume is ${linked}, not ${activationOf setOne "flume"}";

  noSluice =
    platform:
    {
      system,
      set,
      activationOf,
      ...
    }:
    let
      evaluated = system { services.sluice.package = null; };
    in
    t.expect (
      !builtins.elem set.sluice.outPath (profileOf evaluated)
    ) "the ${platform} system profile with no sluice holds the set's sluice"
    ++ t.expect (lib.hasInfix fileNames.sluice (activationOf evaluated "sluice")) "the ${platform} activation with no sluice links no sluice's file";

  # The set's system beside one of the tools' own modules
  # alone: the Boomdrive module adds, on nix-darwin, herdr's plugins'
  # links, the managed telemetry document's step and the managed
  # transcripts document's, each by its path, and the install into Claude
  # Code's homes, activate.sh's `claude`, and nothing else to the tools'
  # activations.
  linesOf = text: lib.filter (line: line != "") (lib.splitString "\n" text);

  darwinRunner = t.darwinSystem { };
  darwinText = darwinActivation darwinRunner;
  pluginsLink = line: lib.hasInfix "-activate.sh plugins " line;
  # herdr's configuration, which the set writes as herdr's module
  # (the-set-starts-herdrs-pane-shells-in-login-mode).
  herdrsConfig = line: lib.hasInfix "-activate.sh herdr " line;
  claudeStep = line: lib.hasInfix "-activate.sh claude " line;
  managedStep =
    name: line:
    lib.hasInfix "-activate.sh managed " line
    && lib.hasInfix "/Library/Application Support/ClaudeCode/managed-settings.d/${name}" line;
  telemetryStep = managedStep "10-boomdrive-telemetry.json";
  transcriptsStep = managedStep "10-boomdrive-transcripts.json";
  darwinRest = lib.filter (
    line:
    !pluginsLink line
    && !herdrsConfig line
    && !claudeStep line
    && !telemetryStep line
    && !transcriptsStep line
  ) (linesOf darwinText);
  darwinTools = linesOf (darwinActivation t.toolsDarwinSystem);

  nixosRunner = userScripts (t.nixosSystem { });
  nixosTools = userScripts t.toolsNixosSystem;
  nixosNames = builtins.attrNames (removeAttrs nixosRunner [ "boomdrive" ]);
  textOf = scripts: tool: builtins.unsafeDiscardStringContext (scripts.${tool}.text or "");

  # The configuration's own module of host-a in the Mac's flake README
  # shows, examples/host-flake.nix
  # (an-example-a-test-checks-is-a-file-of-its-own): its outputs called
  # with a nix-darwin whose darwinSystem gives back its arguments and a
  # set whose module is a marker.
  hostModules =
    ((import ./examples/host-flake.nix).outputs {
      nix-darwin.lib.darwinSystem = arguments: arguments;
      boomdrive.darwinModules.default = "the set's module";
    }).darwinConfigurations.host-a.modules;
  hostModule = lib.elemAt hostModules 1;
in
onEach "Each tool's options are its own flake's" ownOptions
// onEach "The tools' modules re-exported" reExported
// onEach "Imported twice" twice
// onEach "timber's own module beside the set's" timberBeside
// onEach "boom's own module beside the set's" boomBeside
// onEach "A host with the runner alone" runnerAlone
// onEach "sluice's daemon kept with the runner" daemonKept
// onEach "A host that keeps sluice's daemon off" daemonOff
// onEach "sluice's daemon without the runner" daemonWithoutRunner
// onEach "The set's packages" setsPackages
// onEach "A host that keeps its own Flume file" ownFlumeFile
// onEach "A host's own Flume package" ownFlume
// onEach "No sluice of the set's" noSluice
// {
  # The Mac's flake README shows turns the set's switch on, and sets no
  # option of the runner's and nothing of crew's.
  "The host flake's set" =
    let
      named = builtins.attrNames (hostModule.services.boomdrive or { });
    in
    t.expect (
      lib.head hostModules == "the set's module"
    ) "examples/host-flake.nix's host-a takes no darwinModules.default first"
    ++ t.expect (hostModule.services.boomdrive.enable or false
    ) "examples/host-flake.nix does not turn services.boomdrive on"
    ++ t.expect (
      named == [ "enable" ]
    ) "examples/host-flake.nix sets services.boomdrive's ${toString named}, not its switch alone"
    ++ t.expect (!(hostModule.services ? crew)) "examples/host-flake.nix sets services.crew";

  # The set's user given to the tools a host without the runner turns on.
  "The tools' user without the runner" =
    let
      evaluated = t.nixosOf [
        outputs.nixosModules.default
        {
          services = {
            boomdrive.user = "alice";
            flume.enable = true;
            sluice.enable = true;
          };
        }
      ];
      users = {
        flume = evaluated.config.services.flume.user;
        sluice = evaluated.config.services.sluice.user;
      };
    in
    t.expect (
      t.failures evaluated == [ ]
    ) "the NixOS system without the runner fails: ${toString (t.failures evaluated)}"
    ++ t.expect (
      users == {
        flume = "alice";
        sluice = "alice";
      }
    ) "Flume's and sluice's users without the runner are ${builtins.toJSON users}, not alice's";

  "The tools' user on NixOS" =
    t.expect (
      runnersUsers == {
        flume = "alice";
        sluice = "alice";
        timber = "alice";
      }
    ) "the tools' users of alice's runner are ${builtins.toJSON runnersUsers}, not alice's"
    ++ t.expect (sluicesUser.sluice == "bob") "sluice's user, set to bob, is ${sluicesUser.sluice}"
    ++ t.expect (
      sluicesUser.flume == "alice" && sluicesUser.timber == "alice"
    ) "Flume's and timber's users, beside sluice's bob, are ${builtins.toJSON sluicesUser}";

  "The tools' activation is their own on nix-darwin" =
    t.expect (t.failures t.toolsDarwinSystem == [ ])
      "the nix-darwin system of the tools' own modules fails: ${toString (t.failures t.toolsDarwinSystem)}"
    ++ t.expect (
      builtins.length (lib.filter pluginsLink (linesOf darwinText)) == 1
    ) "the nix-darwin activation links herdr's plugins other than once: ${darwinText}"
    ++ t.expect (
      builtins.length (lib.filter herdrsConfig (linesOf darwinText)) == 1
    ) "the nix-darwin activation writes herdr's configuration other than once: ${darwinText}"
    ++ t.expect (
      builtins.length (lib.filter claudeStep (linesOf darwinText)) == 1
    ) "the nix-darwin activation runs activate.sh claude other than once: ${darwinText}"
    ++
      t.expect (builtins.length (lib.filter telemetryStep (linesOf darwinText)) == 1)
        "the nix-darwin activation runs the managed telemetry document's step other than once: ${darwinText}"
    ++
      t.expect (builtins.length (lib.filter transcriptsStep (linesOf darwinText)) == 1)
        "the nix-darwin activation runs the managed transcripts document's step other than once: ${darwinText}"
    ++
      t.expect (darwinRest == darwinTools)
        "the nix-darwin activation less herdr's configuration's, the plugins', activate.sh claude's and the managed telemetry and transcripts documents' steps is ${builtins.toJSON darwinRest}, not the tools' own ${builtins.toJSON darwinTools}";

  "The tools' activation is their own on NixOS" =
    t.expect (
      t.failures t.toolsNixosSystem == [ ]
    ) "the NixOS system of the tools' own modules fails: ${toString (t.failures t.toolsNixosSystem)}"
    ++ t.expect (nixosRunner ? boomdrive) "the NixOS user activation has no runner's snippet"
    ++
      t.expect (nixosNames == builtins.attrNames nixosTools)
        "the NixOS user activation's snippets less the runner's are ${toString nixosNames}, not the tools' own ${toString (builtins.attrNames nixosTools)}"
    ++
      lib.concatMap
        (
          tool:
          t.expect (textOf nixosRunner tool != "" && textOf nixosRunner tool == textOf nixosTools tool)
            "the NixOS user activation's ${tool} is ${textOf nixosRunner tool}, not the tool's own ${textOf nixosTools tool}"
        )
        [
          "flume"
          "sluice"
          "timber"
        ];
}
