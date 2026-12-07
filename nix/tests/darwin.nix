# The cases on the module on nix-darwin: the module evaluated in a system
# of aarch64-darwin whose primary user is alice, at /Users/alice, with the
# set's switch on, which runs no runner (a-host-has-no-runner), Flume's
# agent's line and the signing of its copy
# (on-macos-flume-hosts-service-runs-a-signed-copy), and the system
# profile.
t:
let
  inherit (t) lib;
  set = t.outputs.packages.aarch64-darwin;

  base = t.darwinSystem { };

  profileOf = evaluated: map (p: p.outPath) evaluated.config.environment.systemPackages;
  installs =
    evaluated: name: package:
    t.expect (builtins.elem package.outPath (profileOf evaluated)) "the system profile holds no ${name}";
  installsNo =
    evaluated: name: package:
    t.expect (
      !builtins.elem package.outPath (profileOf evaluated)
    ) "the system profile holds the set's ${name}";

  noHome = t.darwinSystem { users.users.alice.home = lib.mkForce null; };
  saysNoHome = words: lib.hasInfix words (toString (t.failures noHome));

  own = t.darwinSystem {
    services.flume.package = null;
    services.sluice.package = null;
  };
  gone = t.darwinSystem { services.boomdrive.tools = [ ]; };
  saysGone = words: lib.hasInfix words (toString (t.failures gone));

  # Compared as text: a regular expression may not hold a store path.
  activation = builtins.unsafeDiscardStringContext base.config.system.activationScripts.script.text;

  # Flume's agent's program and line, and the words of the line's `then`
  # and `else` branches after their exec, or "" where it has no such
  # branch.
  agentOf = evaluated: evaluated.config.launchd.user.agents.flume-host.serviceConfig or { };
  programOf = evaluated: (agentOf evaluated).ProgramArguments or [ ];
  lineOf = evaluated: builtins.unsafeDiscardStringContext (lib.last ([ "" ] ++ programOf evaluated));
  thenOf =
    line:
    let
      parts = lib.splitString "; then exec " line;
    in
    if lib.length parts != 2 then "" else lib.head (lib.splitString "; else exec " (lib.last parts));
  elseOf =
    line:
    let
      parts = lib.splitString "; else exec " line;
    in
    if lib.length parts != 2 || !lib.hasSuffix "; fi" (lib.last parts) then
      ""
    else
      lib.removeSuffix "; fi" (lib.last parts);
  flume = builtins.unsafeDiscardStringContext "${set.flume}/bin/flume";

  extraActivationOf =
    evaluated:
    builtins.unsafeDiscardStringContext evaluated.config.system.activationScripts.extraActivation.text;
  postActivationOf =
    evaluated:
    builtins.unsafeDiscardStringContext evaluated.config.system.activationScripts.postActivation.text;
  # As root, with the operating system's folders alone on PATH, the System
  # keychain, the signed copy's folder and the package's flume.
  signing = "/usr/bin/env PATH=/usr/bin:/bin:/usr/sbin:/sbin /bin/sh ${builtins.unsafeDiscardStringContext "${../modules/activate.sh}"} sign /Library/Keychains/System.keychain '/Library/Application Support/Boomdrive' ${flume} || true";
  signs = text: lib.hasInfix "activate.sh sign" text;
  # A system that imports the module and leaves Flume off, and one with
  # the set's switch and no package of Flume's.
  flumeOff = t.darwinOf [ t.outputs.darwinModules.default ];
  noFlume = t.darwinSystem { services.flume.package = null; };

  # A system of the set's switch and the runner's option `name`, which
  # fails evaluation by nix's own words, since no module declares it.
  runnersOption =
    name: value:
    let
      evaluated = t.darwinSystem { services.boomdrive.${name} = value; };
      read = builtins.tryEval (builtins.deepSeq (t.failures evaluated) (t.failures evaluated));
    in
    t.expect (!read.success) "a system that sets services.boomdrive.${name} evaluates"
    ++ t.expect (
      !(base.options.services.boomdrive ? ${name})
    ) "the system declares services.boomdrive.${name}, so setting it names no option it lacks";
in
{
  "The set's switch alone on nix-darwin" =
    t.expect (t.failures base == [ ]) "the system fails: ${toString (t.failures base)}"
    ++ installsNo base "runner" set.boomdrive
    ++ t.expect (
      !base.config.launchd.user.agents ? boomdrive
    ) "the system declares the launchd user agent boomdrive"
    ++ t.expect (
      !lib.hasInfix ".config/boomdrive" activation && !lib.hasInfix "boomdrive-config.toml" activation
    ) "the activation links the runner's file: ${activation}";

  "An option of the runner's on nix-darwin" =
    runnersOption "accounts" { own.drives.home.repositories.example = [ "alpha" ]; }
    ++ runnersOption "settings" { fetch_interval = "5m"; };

  "The agent runs the copy of its own package" =
    let
      line = lineOf base;
      own = removeAttrs (agentOf t.toolsDarwinSystem) [ "ProgramArguments" ];
      given = removeAttrs (agentOf base) [ "ProgramArguments" ];
    in
    t.expect (
      lib.take 2 (programOf base) == [
        "/bin/sh"
        "-c"
      ]
      && lib.length (programOf base) == 3
    ) "flume-host's program is ${builtins.toJSON (programOf base)}, not /bin/sh -c and its line"
    ++ t.expect (lib.hasPrefix "/bin/wait4path /nix/store && " line) "flume-host's line does not wait for /nix/store: ${line}"
    ++ t.expect (lib.hasInfix "if [ \"$(/bin/cat '/Library/Application Support/Boomdrive/flume.source' 2>/dev/null)\" = ${flume} ]; " line) "flume-host's line does not compare flume.source with the package's bin/flume: ${line}"
    ++
      t.expect (thenOf line == "'/Library/Application Support/Boomdrive/flume' host")
        "flume-host's line runs ${thenOf line}, not the signed copy's host, where flume.source names its package"
    ++
      t.expect (elseOf line == "${flume} host")
        "flume-host's line runs ${elseOf line}, not the package's bin/flume host, where flume.source does not name its package"
    ++
      t.expect (given == own)
        "flume-host's other keys are ${builtins.toJSON given}, not Flume's module's own ${builtins.toJSON own}";

  "The step runs before the agents load" =
    t.expect (lib.hasInfix signing (extraActivationOf base)) "extraActivation runs no `${signing}`: ${extraActivationOf base}"
    ++ t.expect (
      !signs (postActivationOf base)
    ) "postActivation runs activate.sh sign: ${postActivationOf base}";

  "No signing without Flume" = lib.concatLists (
    lib.mapAttrsToList
      (
        what: evaluated:
        t.expect (t.failures evaluated == [ ]) "a system ${what} fails: ${toString (t.failures evaluated)}"
        ++ t.expect (
          !signs (extraActivationOf evaluated)
        ) "extraActivation runs activate.sh sign ${what}: ${extraActivationOf evaluated}"
        ++ t.expect (
          !signs (postActivationOf evaluated)
        ) "postActivation runs activate.sh sign ${what}: ${postActivationOf evaluated}"
      )
      {
        "with Flume off" = flumeOff;
        "with no package of Flume's" = noFlume;
      }
  );

  "No home for the primary user" =
    t.expect (t.failures noHome != [ ]) "the module evaluates for a primary user with no home"
    ++
      lib.concatMap
        (
          words: t.expect (saysNoHome words) "the failure names no ${words}: ${toString (t.failures noHome)}"
        )
        [
          "alice"
          "users.users.alice.home"
        ];

  "The set's tools on nix-darwin" =
    installs base "Flume" set.flume
    ++ installs base "sluice" set.sluice
    ++ installsNo base "runner" set.boomdrive;

  "A host's own tools on nix-darwin" =
    installsNo own "Flume" set.flume
    ++ installsNo own "sluice" set.sluice
    ++ installsNo own "runner" set.boomdrive;

  "The tools option is gone on nix-darwin" =
    t.expect (t.failures gone != [ ]) "services.boomdrive.tools = [ ] evaluates"
    ++
      lib.concatMap
        (
          words:
          t.expect (saysGone words) "the failure of services.boomdrive.tools names no ${words}: ${toString (t.failures gone)}"
        )
        [
          "services.flume.package"
          "services.sluice.package"
        ];
}
