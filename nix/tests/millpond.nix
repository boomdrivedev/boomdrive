# The cases on millpond with the set's switch: the set gives millpond
# through its own flake at its release tag
# (the-flakes-set-is-each-tool-at-a-release-tag); the module installs it
# with the set's switch, renders millpond's host configuration from
# services.boomdrive.millpond.settings and links it at millpond's own path
# at each activation, on nix-darwin and on NixOS; with no drive it writes
# no configuration and ticks nothing, a `settings.inbox` fails evaluation,
# and with no package it installs nothing. millpond is
# turned on by a switch of its own, services.boomdrive.millpond.enable, on
# by default with the set's switch, so a host without the set's switch
# takes it by that switch and a host with the set's switch leaves it off
# by it (each-tool-of-the-set-has-a-switch-of-its-own). Where it ticks a
# drive and Flume is on, the module gives Flume's `[host] inbox` and
# `[host] sources`, each a default a host's own wins, and neither where it
# ticks none or Flume is off, each case on nix-darwin and on NixOS, NixOS's
# with the set's user alice
# (a-drive-follows-releases-by-one-choice-and-one-yes; design Decision 8
# of the change the-set-writes-flumes-inbox-and-sources-for-each-drive).
t:
let
  inherit (t) inputs lib outputs;

  each = check: lib.concatMap (system: check system outputs.packages.${system}) t.systems;

  # The host and its secrets, and two drives, `home` and `work`, ticked in
  # that order.
  settings = {
    host = "deneb";
    secrets = "/Users/alice/.local/share/millpond/secrets";
  };
  drives = [
    "home"
    "work"
  ];
  millpond = { inherit settings drives; };

  # The text the module renders for `settings`, with `declarations` as
  # given: none where headwater is off, and with the set's switch the set's
  # headwater plugin's adapter of the platform's system.
  expectedOf = declarations: ''
    # Written by the boomdrive flake's module from services.boomdrive.millpond.settings; a change goes there.
    declarations = ${declarations}
    host = "deneb"
    secrets = "/Users/alice/.local/share/millpond/secrets"
  '';
  expected = expectedOf "[]";
  declared =
    system:
    expectedOf ''["${
      builtins.unsafeDiscardStringContext (toString outputs.packages.${system}.headwater-boomdrive-plugin)
    }/adapter.toml"]'';

  darwin = t.darwinSystem { services.boomdrive = { inherit millpond; }; };
  nixos = t.nixosSystem { services.boomdrive = { inherit millpond; }; };
  bare = t.darwinSystem { };
  none = t.darwinSystem {
    services.boomdrive.millpond = millpond // {
      package = null;
    };
  };

  # Systems without the runner: millpond's switch left as it is, and
  # turned on.
  darwinWithout =
    given:
    t.darwinOf [
      outputs.darwinModules.default
      given
    ];
  nixosWithout =
    given:
    t.nixosOf [
      outputs.nixosModules.default
      { services.boomdrive.user = "alice"; }
      given
    ];
  offWithout = darwinWithout { services.boomdrive = { inherit millpond; }; };
  darwinOn = darwinWithout {
    services.boomdrive.millpond = millpond // {
      enable = true;
    };
  };
  nixosOn = nixosWithout {
    services.boomdrive.millpond = millpond // {
      enable = true;
    };
  };
  offWith = t.darwinSystem {
    services.boomdrive.millpond = millpond // {
      enable = false;
    };
  };

  # The cases on the tick's timer have a millpond with no `millpond host`,
  # whatever the set's pin is; nix/tests/servers.nix holds one that has it.
  timed =
    { pkgs, ... }:
    {
      services.boomdrive.millpond = millpond // {
        enable = true;
        package = pkgs.runCommand "own-millpond" { version = "0.5.0"; } "mkdir -p $out/bin";
      };
    };
  darwinTimed = t.darwinSystem timed;
  nixosTimed = t.nixosSystem timed;

  cfgOf = system: system.config.services.boomdrive;
  textOf = system: (cfgOf system).millpond.text;
  darwinSteps =
    system:
    builtins.unsafeDiscardStringContext system.config.system.activationScripts.postActivation.text;
  nixosSteps =
    system: builtins.unsafeDiscardStringContext system.config.system.userActivationScripts.script;
  installs = system: package: builtins.elem package system.config.environment.systemPackages;
  millpondOf = system: outputs.packages.${system}.millpond;

  # The tick's job on each platform, or null where none is declared, and
  # its program: millpond-tick.sh run by /bin/sh with the installed
  # millpond and the drives `home` and `work`, in order
  # (the-service-manager-ticks-millpond).
  tick = "boomdrive-millpond-tick";
  agentOf = system: system.config.launchd.user.agents.${tick} or null;
  serviceOf = system: system.config.systemd.user.services.${tick} or null;
  timerOf = system: system.config.systemd.user.timers.${tick} or null;
  ticking =
    system:
    builtins.unsafeDiscardStringContext "exec /bin/sh ${../modules/millpond-tick.sh} ${lib.getExe' (cfgOf system).millpond.package "millpond"} home work";
  # Each platform: its system with the set's switch, its system without
  # it, its packages, and flume host's service's PATH, which Flume's
  # module owns.
  platforms = {
    "nix-darwin" = {
      system = t.darwinSystem;
      without = darwinWithout;
      set = outputs.packages.aarch64-darwin;
      flumePath =
        system:
        system.config.launchd.user.agents.flume-host.serviceConfig.EnvironmentVariables.PATH or null;
    };
    NixOS = {
      system = t.nixosSystem;
      without = nixosWithout;
      set = outputs.packages.x86_64-linux;
      flumePath = system: system.config.systemd.user.services.flume-host.environment.PATH or null;
    };
  };
  onEach =
    scenario: check:
    lib.mapAttrs' (platform: host: {
      name = "${scenario} on ${platform}";
      value = check platform host;
    }) platforms;

  # Flume's `[host]` settings of a system, and the failures of one whose
  # inbox and sources are not `inbox` and `sources`.
  hostOf = system: system.config.services.flume.settings.host;
  gives =
    what: system: inbox: sources:
    let
      host = hostOf system;
    in
    t.expect (host.inbox == inbox && host.sources == sources)
      "${what} gives Flume's [host] inbox ${builtins.toJSON host.inbox} and sources ${builtins.toJSON host.sources}, not ${builtins.toJSON inbox} and ${builtins.toJSON sources}";
  givesNeither = what: system: gives what system null null;
  failsNothing =
    what: system: t.expect (t.failures system == [ ]) "${what} fails: ${toString (t.failures system)}";

  noTick =
    what: system:
    t.expect (agentOf system == null) "${what} declares the launchd user agent ${tick}"
    ++ t.expect (
      serviceOf system == null && timerOf system == null
    ) "${what} declares the systemd user service or timer ${tick}";
in
{
  # millpond's own flake's package, its git crates fetched by the hashes
  # nix/packages/millpond-git-crates.nix holds, each at the revision
  # millpond's Cargo.lock names at the set's tag. The package names no
  # version, as headwater's and Rollway's name none, so the set's version
  # of millpond is its pin's tag, which versions.nix's case "A tool's
  # package names no version but its pin's" holds
  # (the-set-gives-flume-its-versions-in-host-set).
  "millpond through its own flake" =
    each (
      system: packages:
      let
        inherit (packages) millpond;
        own = inputs.millpond.packages.${system}.millpond;
        name = "packages.${system}.millpond";
        program = millpond.meta.mainProgram or "none";
      in
      t.expect (
        millpond.name == own.name && toString millpond.src == toString own.src
      ) "${name} is not built from millpond's flake's package"
      ++
        t.expect (!(millpond ? version))
          "${name} says ${toString (millpond.version or null)}, and millpond's package names no version"
      ++ t.expect (program == "millpond") "${name}'s program is ${program}, not millpond"
    )
    ++ (
      let
        lock = builtins.fromTOML (builtins.readFile "${inputs.millpond}/Cargo.lock");
        git = builtins.filter (package: lib.hasPrefix "git+" (package.source or "")) lock.package;
        held = import ../packages/millpond-git-crates.nix;
        revOf = package: lib.last (lib.splitString "#" package.source);
        wrong = builtins.filter (
          package: (held."${package.name}-${package.version}".rev or null) != revOf package
        ) git;
      in
      t.expect (wrong == [ ] && builtins.length git == builtins.length (builtins.attrNames held))
        "millpond's git crates are not held at its Cargo.lock's revisions: ${
          toString (map (package: package.name) wrong)
        }"
    );

  "millpond's host configuration" =
    t.expect (
      textOf darwin == declared "aarch64-darwin"
    ) "nix-darwin renders ${builtins.toJSON (textOf darwin)}"
    ++ t.expect (
      textOf nixos == declared "x86_64-linux"
    ) "NixOS renders ${builtins.toJSON (textOf nixos)}"
    ++ t.expect (installs darwin (millpondOf "aarch64-darwin")) "nix-darwin does not install the set's millpond"
    ++ t.expect (installs nixos (millpondOf "x86_64-linux")) "NixOS does not install the set's millpond"
    ++ t.expect (t.failures darwin == [ ]) "nix-darwin fails: ${toString (t.failures darwin)}"
    ++ t.expect (t.failures nixos == [ ]) "NixOS fails: ${toString (t.failures nixos)}";

  "millpond's host configuration linked at each activation" =
    let
      named = system: builtins.unsafeDiscardStringContext (toString (cfgOf system).millpond.file);
    in
    t.expect (lib.hasInfix "activate.sh millpond ${named darwin}" (darwinSteps darwin)) "nix-darwin's activation links no millpond configuration: ${darwinSteps darwin}"
    ++ t.expect (lib.hasInfix "activate.sh millpond ${named nixos}" (nixosSteps nixos)) "NixOS's activation links no millpond configuration: ${nixosSteps nixos}";

  "No drive, no configuration" =
    t.expect (
      (cfgOf bare).millpond.file == null
    ) "a system naming no drive renders millpond's configuration"
    ++ t.expect (
      !(lib.hasInfix "activate.sh millpond" (darwinSteps bare))
    ) "a system naming no drive links millpond's configuration"
    ++ t.expect (installs bare (millpondOf "aarch64-darwin")) "the set's system does not install the set's millpond";

  "No millpond, nothing of it" =
    t.expect ((cfgOf none).millpond.file == null) "a system with no millpond renders its configuration"
    ++ t.expect (
      !(installs none (millpondOf "aarch64-darwin"))
    ) "a system with no millpond installs the set's";

  "millpond's own switch" =
    t.expect (
      !(cfgOf offWithout).millpond.enable
    ) "a nix-darwin system without the runner turns millpond on by default"
    ++ t.expect (
      (cfgOf offWithout).millpond.file == null && !(installs offWithout (millpondOf "aarch64-darwin"))
    ) "a nix-darwin system without the runner, millpond's switch untouched, installs or writes millpond"
    ++ t.expect (
      textOf darwinOn == expected
    ) "nix-darwin without the runner, millpond on, renders ${builtins.toJSON (textOf darwinOn)}"
    ++ t.expect (installs darwinOn (millpondOf "aarch64-darwin")) "nix-darwin without the runner, millpond on, does not install the set's millpond"
    ++ t.expect (lib.hasInfix "activate.sh millpond" (darwinSteps darwinOn)) "nix-darwin without the runner, millpond on, links no millpond configuration: ${darwinSteps darwinOn}"
    ++ t.expect (
      t.failures darwinOn == [ ]
    ) "nix-darwin without the runner, millpond on, fails: ${toString (t.failures darwinOn)}"
    ++ t.expect (
      textOf nixosOn == expected
    ) "NixOS without the runner, millpond on, renders ${builtins.toJSON (textOf nixosOn)}"
    ++ t.expect (installs nixosOn (millpondOf "x86_64-linux")) "NixOS without the runner, millpond on, does not install the set's millpond"
    ++ t.expect (lib.hasInfix "activate.sh millpond" (nixosSteps nixosOn)) "NixOS without the runner, millpond on, links no millpond configuration: ${nixosSteps nixosOn}"
    ++ t.expect (
      t.failures nixosOn == [ ]
    ) "NixOS without the runner, millpond on, fails: ${toString (t.failures nixosOn)}"
    ++ t.expect (
      (cfgOf offWith).millpond.file == null
      && !(installs offWith (millpondOf "aarch64-darwin"))
      && !(lib.hasInfix "activate.sh millpond" (darwinSteps offWith))
    ) "a system with the runner and millpond's switch off installs, writes or links millpond";

  "A drive named twice" =
    let
      twice = t.darwinSystem {
        services.boomdrive.millpond.drives = [
          "home"
          "home"
        ];
      };
    in
    t.expect (lib.any (lib.hasInfix "names a drive more than once") (t.failures twice)) "a drive named twice fails nothing: ${toString (t.failures twice)}";

  # millpond's host configuration names no inbox, which millpond refuses,
  # so a host's `settings.inbox` fails evaluation naming the move to
  # `drives`.
  "An inbox in millpond's settings" =
    let
      named = t.darwinSystem {
        services.boomdrive.millpond = millpond // {
          settings = settings // {
            inbox = [
              {
                name = "home";
                repository = "boomdrivedev/strategy";
              }
            ];
          };
        };
      };
      failures = t.failures named;
    in
    t.expect (lib.any
      (
        failure:
        lib.hasInfix "services.boomdrive.millpond.settings.inbox" failure
        && lib.hasInfix "services.boomdrive.millpond.drives" failure
      )
      failures
    ) "an inbox in millpond's settings fails nothing naming the move to drives: ${toString failures}";

  "The tick on nix-darwin" =
    let
      agent = (agentOf darwinTimed).serviceConfig or { };
      line = builtins.unsafeDiscardStringContext (lib.last ([ "" ] ++ agent.ProgramArguments or [ ]));
    in
    t.expect (agentOf darwinTimed != null) "nix-darwin declares no launchd user agent ${tick}"
    ++
      t.expect
        (
          lib.take 2 (agent.ProgramArguments or [ ]) == [
            "/bin/sh"
            "-c"
          ]
        )
        "${tick}'s program is ${
          builtins.toJSON (agent.ProgramArguments or null)
        }, not /bin/sh -c and its line"
    ++
      t.expect (line == "/bin/wait4path /nix/store && ${ticking darwinTimed}")
        "${tick}'s line is ${line}, not one that waits for /nix/store and ticks the drives home, then work"
    ++
      t.expect
        (
          lib.sublist 2 4 (agent.ProgramArguments or [ ]) == [
            (builtins.readFile ../modules/interval-bound.sh)
            tick
            "600"
            "10"
          ]
        )
        "${tick}'s line is not run by the bound's lines with its name, 600 and 10 (each-interval-job-of-the-set-ends-a-run-at-its-bound)"
    ++
      t.expect (agent.StartInterval or null == 60)
        "${tick} starts every ${builtins.toJSON (agent.StartInterval or null)}, not 60 seconds"
    ++ t.expect (
      !(agent.KeepAlive or false) && !(agent.RunAtLoad or false)
    ) "${tick} is kept alive or run at load";

  "The tick on NixOS" =
    let
      service = serviceOf nixosTimed;
      timer = timerOf nixosTimed;
    in
    t.expect (
      service != null && timer != null
    ) "NixOS declares no systemd user service and timer ${tick}"
    ++
      t.expect ((service.serviceConfig.Type or null) == "oneshot")
        "${tick}'s service is of type ${builtins.toJSON (service.serviceConfig.Type or null)}, not oneshot"
    ++
      t.expect
        (
          (service.serviceConfig.TimeoutStartSec or null) == "600s"
          && (service.serviceConfig.TimeoutStopSec or null) == "10s"
        )
        "${tick}'s run is not ended at 600s with a grace of 10s (each-interval-job-of-the-set-ends-a-run-at-its-bound)"
    ++
      t.expect (builtins.unsafeDiscardStringContext (service.script or "") == ticking nixosTimed)
        "${tick}'s service runs ${
          builtins.unsafeDiscardStringContext (service.script or "")
        }, not the tick of home, then work"
    ++ t.expect (
      (service.unitConfig.ConditionUser or null) == "alice"
      && (timer.unitConfig.ConditionUser or null) == "alice"
    ) "${tick}'s service and timer are not alice's alone"
    ++
      t.expect ((timer.wantedBy or [ ]) == [ "timers.target" ])
        "${tick}'s timer is wanted by ${builtins.toJSON (timer.wantedBy or null)}, not timers.target"
    ++ t.expect (
      (timer.timerConfig.OnUnitActiveSec or null) == "60s"
      && (timer.timerConfig.OnActiveSec or null) == "60s"
    ) "${tick}'s timer is ${builtins.toJSON (timer.timerConfig or null)}, not every 60s";

  "No drive, no tick" =
    noTick "a nix-darwin system naming no drive" bare
    ++ noTick "a NixOS system naming no drive" (t.nixosSystem { })
    ++ noTick "a nix-darwin system with millpond's switch off" offWith
    ++ noTick "a NixOS system with millpond's switch off" (
      t.nixosSystem {
        services.boomdrive.millpond = millpond // {
          enable = false;
        };
      }
    )
    ++ noTick "a system with no millpond" none
    ++ noTick "a nix-darwin system without the set's switch, millpond's switch untouched" offWithout
    ++ t.expect (
      agentOf (darwinWithout timed) != null
    ) "nix-darwin without the set's switch, millpond on, declares no ${tick}"
    ++ t.expect (
      serviceOf (nixosWithout timed) != null
    ) "NixOS without the set's switch, millpond on, declares no ${tick}";

  # The tick runs with the system profile's programs first on its PATH, so
  # an adapter's bare command starts the program the host installs
  # (the-service-manager-ticks-millpond).
  "The tick's PATH on nix-darwin" =
    let
      given = ((agentOf darwinTimed).serviceConfig or { }).EnvironmentVariables.PATH or null;
      expected = "/run/current-system/sw/bin:/usr/bin:/bin:/usr/sbin:/sbin";
    in
    t.expect (given == expected) "${tick}'s PATH is ${builtins.toJSON given}, not ${expected}";

  "The tick's PATH on NixOS" =
    let
      given = (serviceOf nixosTimed).environment.PATH or "";
      first = builtins.head (lib.splitString ":" (builtins.unsafeDiscardStringContext given));
    in
    t.expect (first == "/run/current-system/sw/bin")
      "${tick}'s PATH starts with ${first}, not /run/current-system/sw/bin: ${builtins.unsafeDiscardStringContext given}";
}
// onEach "The inbox and sources with the set's switch" (
  platform:
  { system, ... }:
  let
    evaluated = system { services.boomdrive = { inherit millpond; }; };
    what = "a ${platform} system with the set's switch naming home and work";
  in
  gives what evaluated "millpond" drives ++ failsNothing what evaluated
)
// onEach "The inbox and sources without the set's switch" (
  platform:
  { without, ... }:
  let
    evaluated = without {
      services = {
        flume.enable = true;
        boomdrive.millpond = millpond // {
          enable = true;
          drives = [ "home" ];
        };
      };
    };
    what = "a ${platform} system without the set's switch, Flume and millpond on, naming home";
  in
  gives what evaluated "millpond" [ "home" ] ++ failsNothing what evaluated
)
# The system profile holds the set's millpond, and flume host's service
# runs with the system profile's programs on its PATH, which Flume's
# module owns and the set adds nothing to, so flume host's inbox runs
# the set's `millpond settings`
# (flume-hosts-service-path-ends-with-the-users-local-bin).
// onEach "flume host finds the set's millpond" (
  platform:
  {
    system,
    set,
    flumePath,
    ...
  }:
  let
    evaluated = system {
      services.boomdrive.millpond = millpond // {
        drives = [ "home" ];
      };
    };
    path = flumePath evaluated;
    profile = "/run/current-system/sw/bin";
  in
  t.expect (installs evaluated set.millpond) "the ${platform} system profile holds no set's millpond"
  ++
    t.expect
      (
        path != null
        && builtins.elem profile (lib.splitString ":" (builtins.unsafeDiscardStringContext path))
      )
      "flume host's service on ${platform} has the PATH ${builtins.toJSON path}, which holds no ${profile}"
)
// onEach "No drive, no inbox" (
  platform:
  { system, ... }:
  givesNeither "a ${platform} system with the set's switch naming no drive" (system { })
)
// onEach "No millpond, no inbox" (
  platform:
  { system, ... }:
  givesNeither "a ${platform} system with millpond's switch off" (system {
    services.boomdrive.millpond = millpond // {
      drives = [ "home" ];
      enable = false;
    };
  })
  ++ givesNeither "a ${platform} system with no millpond" (system {
    services.boomdrive.millpond = millpond // {
      drives = [ "home" ];
      package = null;
    };
  })
)
// onEach "No Flume, no inbox" (
  platform:
  { system, ... }:
  givesNeither "a ${platform} system with Flume off" (system {
    services = {
      flume.enable = false;
      boomdrive.millpond = millpond // {
        drives = [ "home" ];
      };
    };
  })
)
// onEach "A host's own sources" (
  platform:
  { system, ... }:
  let
    evaluated = system {
      services = {
        boomdrive = { inherit millpond; };
        flume.settings.host.sources = [ "work" ];
      };
    };
    what = "a ${platform} system naming home and work, its own sources work";
  in
  gives what evaluated "millpond" [ "work" ] ++ failsNothing what evaluated
)
// onEach "A host that runs no drive's sources" (
  platform:
  { system, ... }:
  let
    evaluated = system {
      services = {
        boomdrive.millpond = millpond // {
          drives = [ "home" ];
        };
        flume.settings.host.sources = [ ];
      };
    };
    what = "a ${platform} system naming home, its own sources none";
  in
  gives what evaluated "millpond" [ ] ++ failsNothing what evaluated
)
