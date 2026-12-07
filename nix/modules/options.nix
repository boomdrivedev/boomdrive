# services.boomdrive's switch, which both modules share: `enable`, the
# set's switch, turns on by default each tool of the set, by that tool's
# own switch, and runs no runner (a-host-has-no-runner;
# the-sets-switch-runs-flume-host-and-sluices-daemon-and-no-runner), so a
# host without it takes only the tools it turns on
# (each-tool-of-the-set-has-a-switch-of-its-own). Each tool of the set is
# installed by its own module, its package the set's unless the host gives
# its own (tools.nix), timber's among them, so `tools` and `timber.package`
# are gone, and setting either fails evaluation, naming what replaces it.
# The runner's options, `package`, `accounts`, `settings`, `logFile`,
# `dataDir` and `cloneDirs`, are not declared, and no module holds their
# paths, so a host that sets one fails evaluation by nix's own words, which
# name it, and crew's flake declares them again in the runner's module it
# carries (the-sets-switch-runs-flume-host-and-sluices-daemon-and-no-runner).
{ lib, ... }:
{
  imports = [
    (lib.mkRemovedOptionModule
      [
        "services"
        "boomdrive"
        "tools"
      ]
      "Each tool's own module installs its package, the set's unless the host gives its own: set services.flume.package or services.sluice.package to the host's own package, or to null for none, or set services.flume.enable or services.sluice.enable to false to keep that tool's file the host's own."
    )
    (lib.mkRemovedOptionModule
      [
        "services"
        "boomdrive"
        "timber"
        "package"
      ]
      "timber's own module installs timber, the set's unless the host gives its own: set services.timber.package to the host's own package, or to null for none, or set services.timber.enable to false to keep timber's file, ~/.config/timber/config.toml, the host's own."
    )
  ];

  options.services.boomdrive.enable = lib.mkEnableOption "the set's switch, which runs no runner and turns on by default each tool of the set: Flume's module, whose service runs `flume host`, sluice's module with its daemon, timber's module, and each switch of the Boomdrive module's, `herdr`, `ghostty`, `launcher`, `millpond`, `rex` and `worktrunk`, and on NixOS makes `services.boomdrive.user` linger; without it, a host turns on each tool it wants by its own switch";
}
