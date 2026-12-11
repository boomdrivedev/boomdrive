# The cases on the module on NixOS: the module evaluated in a system of
# x86_64-linux whose normal users are alice, the set's, and bob, with the
# set's switch on, which runs no runner (a-host-has-no-runner): alice's
# lingering, the user activation, and the system profile.
t:
let
  inherit (t) lib;
  set = t.outputs.packages.x86_64-linux;

  base = t.nixosSystem { };

  profileOf = evaluated: map (p: p.outPath) evaluated.config.environment.systemPackages;
  installs =
    evaluated: name: package:
    t.expect (builtins.elem package.outPath (profileOf evaluated)) "the system profile holds no ${name}";
  installsNo =
    evaluated: name: package:
    t.expect (
      !builtins.elem package.outPath (profileOf evaluated)
    ) "the system profile holds the set's ${name}";

  own = t.nixosSystem {
    services.flume.package = null;
    services.sluice.package = null;
  };
  gone = t.nixosSystem { services.boomdrive.tools = [ ]; };
  saysGone = words: lib.hasInfix words (toString (t.failures gone));
  noUser = t.nixosSystem { services.boomdrive.user = lib.mkForce "carol"; };
  saysNoUser = words: lib.hasInfix words (toString (t.failures noUser));

  # alice not lingering, with Flume's module and herdr turned on by their
  # own switches and the set's switch off.
  withoutSwitch = t.nixosOf [
    t.outputs.nixosModules.default
    {
      services = {
        boomdrive = {
          user = "alice";
          herdr.enable = true;
        };
        flume.enable = true;
      };
    }
  ];

  # Compared as text: a regular expression may not hold a store path.
  activation = builtins.unsafeDiscardStringContext base.config.system.userActivationScripts.script;
  activate = ../modules/activate.sh;
  inherit (base.pkgs) runtimeShell;
  # The profiles' PATH, then ~/.local/bin, where Claude Code's own installer
  # puts `claude`.
  claudePath = lib.concatStringsSep ":" [
    "/etc/profiles/per-user/alice/bin"
    "/home/alice/.nix-profile/bin"
    "/home/alice/.local/state/nix/profile/bin"
    "/run/wrappers/bin"
    "/run/current-system/sw/bin"
    "/nix/var/nix/profiles/default/bin"
    "/home/alice/.local/bin"
  ];
  # alice's alone: herdr's configuration, where alice's home has none, and the
  # set's herdr plugins' links with the set's herdr (apps.nix), then the
  # install into Claude Code's homes of every plugin of the set's
  # marketplace (sessions.nix).
  steps = builtins.unsafeDiscardStringContext ''
    if [ "$(id -un)" = alice ]; then
      ${runtimeShell} ${activate} herdr ${../modules/herdr-config.toml} || true
      ${runtimeShell} ${activate} plugins ${set.herdr}/bin/herdr ${set.flume-herdr-plugin} ${set.sluice-herdr-plugin} ${set.timber-herdr-plugin} || true
      PATH=${claudePath} ${runtimeShell} ${activate} claude ${set.flume}/bin/flume ${lib.getExe base.pkgs.jq} ${set.boomdrive-claude-plugins} timber flume sluice sluice-board worktrunk -- || true
    fi
  '';

  # A system of the set's switch and the runner's option `name`, which
  # fails evaluation by nix's own words, since no module declares it.
  runnersOption =
    name: value:
    let
      evaluated = t.nixosSystem { services.boomdrive.${name} = value; };
      read = builtins.tryEval (builtins.deepSeq (t.failures evaluated) (t.failures evaluated));
    in
    t.expect (!read.success) "a system that sets services.boomdrive.${name} evaluates"
    ++ t.expect (
      !(base.options.services.boomdrive ? ${name})
    ) "the system declares services.boomdrive.${name}, so setting it names no option it lacks";
in
{
  "The set's switch alone on NixOS" =
    t.expect (t.failures base == [ ]) "the system fails: ${toString (t.failures base)}"
    ++ installsNo base "runner" set.boomdrive
    ++ t.expect (
      !base.config.systemd.user.services ? boomdrive
    ) "the system declares the systemd user service boomdrive"
    ++ t.expect (
      !lib.hasInfix ".config/boomdrive" activation && !lib.hasInfix "boomdrive-config.toml" activation
    ) "the user activation links the runner's file: ${activation}";

  "An option of the runner's on NixOS" =
    runnersOption "accounts" { own.drives.home.repositories.example = [ "alpha" ]; }
    ++ runnersOption "settings" { fetch_interval = "5m"; };

  "The set's user lingers" =
    t.expect (base.config.users.users.alice.linger == true) "alice does not linger"
    ++ t.expect (base.config.users.users.bob.linger != true) "bob lingers"
    ++ t.expect (
      base.config.systemd.user.services ? flume-host
    ) "the system declares no user service flume-host"
    ++ t.expect (
      base.config.systemd.user.services ? sluice
    ) "the system declares no user service sluice";

  "No lingering without the set's switch" =
    t.expect (
      t.failures withoutSwitch == [ ]
    ) "the system without the set's switch fails: ${toString (t.failures withoutSwitch)}"
    ++ t.expect (
      withoutSwitch.config.users.users.alice.linger != true
    ) "alice lingers on the system without the set's switch";

  "No such user on NixOS" =
    t.expect (t.failures noUser != [ ]) "the module evaluates for a user users.users does not declare"
    ++
      lib.concatMap
        (
          words: t.expect (saysNoUser words) "the failure names no ${words}: ${toString (t.failures noUser)}"
        )
        [
          "services.boomdrive.user"
          "users.users.carol"
        ];

  "The set's tools on NixOS" =
    installs base "Flume" set.flume
    ++ installs base "sluice" set.sluice
    ++ installsNo base "runner" set.boomdrive;

  "A host's own tools on NixOS" =
    installsNo own "Flume" set.flume
    ++ installsNo own "sluice" set.sluice
    ++ installsNo own "runner" set.boomdrive;

  "The tools option is gone on NixOS" =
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

  "The user activation on NixOS" =
    t.expect (lib.hasInfix steps activation) "the user activation is not `${steps}`: ${activation}";
}
