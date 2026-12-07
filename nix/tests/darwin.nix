# The cases on the module on nix-darwin: the module evaluated in a system
# of aarch64-darwin whose primary user is alice, at /Users/alice, with the
# set's switch on, which runs no runner (a-host-has-no-runner), and the
# system profile.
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
