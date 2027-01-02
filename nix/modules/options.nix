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
# `version` is the set's version tag, a beta's with its prerelease, which
# the flake that pins the set fills with lib.pinnedTag of its own lock,
# since a flake knows its revision and never its tag, and no file of the
# tree carries one (the-set-gives-flume-its-versions-in-host-set;
# no-file-of-a-tree-carries-a-version); set-versions.nix gives Flume's
# `[set]` from it.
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

  options.services.boomdrive.version = lib.mkOption {
    type = lib.types.nullOr (lib.types.strMatching "v[0-9]+\\.[0-9]+\\.[0-9]+(-[0-9A-Za-z.-]+)?");
    default = null;
    example = lib.literalExpression ''boomdrive.lib.pinnedTag ./flake.lock "boomdrive"'';
    description = "The set's version tag, `v<major>.<minor>.<patch>`, or a beta's with its prerelease, `v<major>.<minor>.<patch>-<pre>`, which the flake that pins the set fills with `boomdrive.lib.pinnedTag ./flake.lock \"boomdrive\"`, so no one types it. Flume's `[set]` takes the set's version from it, without its `v`; where it is null, as for a set that a flake pins by a revision, the modules give Flume no `[set]`.";
  };

  options.services.boomdrive.enable = lib.mkEnableOption "the set's switch, which runs no runner and turns on by default each tool of the set: Flume's module, whose service runs `flume host`, sluice's module with its daemon, timber's module, each server of `services.boomdrive.servers` whose tool is on, and each switch of the Boomdrive module's, `herdr`, `ghostty`, `headwater`, `launcher`, `millpond`, `rex`, `rollway`, `secretspec` and `worktrunk`, and on NixOS makes `services.boomdrive.user` linger; without it, a host turns on each tool it wants by its own switch";
}
