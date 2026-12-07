# What the Boomdrive module sets of Flume's, sluice's, crew's, timber's
# and boom's own modules, which each tool's flake gives and flake.nix
# imports beside the set's
# (each-tools-module-writes-its-own-file-from-one-option-per-key). Each
# tool's package is the set's for the host's system by default, whether or
# not the set's switch is on, so it is the path the family's cache holds
# (the-set-reaches-a-host-from-the-familys-cache); a host's own, or `null`
# where the tool's module takes one, wins. boom's plugin is the set's too,
# beside its package, so the two are of one release, and the set's win
# over the defaults of a boom module a host imports from boom's flake at
# another tag. With the set's switch on, Flume's, sluice's and timber's
# modules are turned on, so Flume's module runs `flume host`, a host's
# `enable = false` winning; sluice's daemon is turned on too, so sluice's
# own module keeps `sluice daemon` running and Flume reads each submission
# from a sluice host that answers, since where the set runs the service
# manager starts each resident (the-service-manager-starts-each-resident;
# the-sets-switch-runs-flume-host-and-sluices-daemon-and-no-runner), a
# host's `daemon.enable = false` winning, and without the set's switch the
# daemon is the host's to turn on, as sluice's own default leaves it.
# crew's is the host's to turn on, with its `host`, its drives and its
# hosts. boom's is the host's to turn on too, with the set's switch or
# without: a tool that joins the set joins by its own switch alone
# (each-tool-of-the-set-has-a-switch-of-its-own), and boom reads its own
# store alone. Without the set's switch, none of the five modules is
# turned on, and a host turns on each it wants by that tool's own
# `enable`, its package the set's. nixos.nix gives each tool but boom,
# which has none, the set's user wherever the host names it. Nothing else:
# no key of a tool's `settings`, crew's `hosts`, `runs` and `review` and
# every binding of timber's among them, and no file, link or activation of
# theirs, which each tool's module writes from its own `settings`
# (a-tools-file-is-written-only-by-its-own-module-by-hand-or-by-a-local-layer).
{ packages }:
{
  config,
  lib,
  pkgs,
  ...
}:
let
  set = import ./set.nix {
    inherit lib packages;
    inherit (pkgs.stdenv.hostPlatform) system;
  };
in
{
  config = lib.mkMerge [
    {
      services = {
        flume.package = lib.mkDefault set.flume;
        sluice.package = lib.mkDefault set.sluice;
        crew.package = lib.mkDefault set.crew;
        timber.package = lib.mkDefault set.timber;
        boom = {
          package = lib.mkDefault set.boom;
          plugin = lib.mkDefault set.boom-claude-plugin;
        };
      };
    }
    (lib.mkIf config.services.boomdrive.enable {
      services = {
        flume.enable = lib.mkDefault true;
        sluice = {
          enable = lib.mkDefault true;
          daemon.enable = lib.mkDefault true;
        };
        timber.enable = lib.mkDefault true;
      };
    })
  ];
}
