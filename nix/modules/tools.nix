# What the Boomdrive module sets of Flume's, sluice's, crew's, timber's
# and boom's own modules, which each tool's flake gives and flake.nix
# imports beside the runner's (the change
# the-flake-configures-each-tool-by-its-own-module, design Decision 5;
# record 0023 and its amendment of 2026-11-15, core.18, core.46). Each
# tool's package is the set's for the host's system by default, whether or
# not the runner is enabled, so it is the path the family's cache holds
# (core.47); a host's own, or `null` where the tool's module takes one,
# wins. boom's plugin is the set's too, beside its package, so the two are
# of one release, and the set's win over the defaults of a boom module a
# host imports from boom's flake at another tag (design Decision 5 of the
# change the-set-turns-boom-on-with-its-own-switch). With the runner
# enabled, Flume's, sluice's and timber's modules are turned on, since the
# runner runs Flume and sluice, and timber comes with the runner whether
# or not crew is on, a host's `enable = false` winning; sluice's daemon is
# turned on too, so sluice's own module keeps `sluice daemon` running and
# Flume reads each submission from a sluice host that answers, since
# where Boomdrive runs the service manager starts each resident
# (the-service-manager-starts-each-resident; design Decision 1 of the
# change a-runner-host-keeps-sluices-daemon-running), a host's
# `daemon.enable = false` winning, and without the runner the daemon is
# the host's to turn on, as sluice's own default leaves it; crew's is the
# host's to turn on, with its `host`, its drives and its hosts. boom's is
# the host's to turn on too, with the runner or without: a tool that joins
# the set joins by its own switch alone, since
# each-tool-of-the-set-has-a-switch-of-its-own no longer has the runner's
# switch turn its tools on and a-host-has-no-runner retires the runner's
# service, and boom needs nothing of the runner's, reading its own store
# alone (design Decision 3 of the change
# the-set-turns-boom-on-with-its-own-switch). Without the runner, none of
# the five modules is turned on, and a host turns on each it wants by that
# tool's own `enable`, its package the set's (record 0023 as amended on
# 2026-11-18; design Decision 2 of the change
# boomdrives-tools-install-on-a-machine-without-the-runner). nixos.nix
# gives each tool but boom, which has none, the set's user wherever the
# host names it. Nothing else: no key of a tool's `settings`, crew's
# `hosts`, `runs` and `review` and every binding of timber's among them,
# and no file, link or activation of theirs, which each tool's module
# writes from its own `settings` (the change
# the-set-takes-timbers-own-module, design Decisions 2, 3 and 5).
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
