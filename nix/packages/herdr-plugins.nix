# The set's herdr plugins in one package a Nix profile holds, each at
# share/herdr/plugins/<tool>, from which herdr's own `herdr plugin link`
# links it. Each plugin package is its tool's plugins/herdr at its top,
# and each has bin/open.sh there, so one profile cannot hold the two side
# by side. It names no version, since no file of the tree carries one
# (no-file-of-a-tree-carries-a-version).
{
  lib,
  linkFarm,
  flume-herdr-plugin,
  sluice-herdr-plugin,
}:
(linkFarm "herdr-plugins" {
  "share/herdr/plugins/flume" = flume-herdr-plugin;
  "share/herdr/plugins/sluice" = sluice-herdr-plugin;
}).overrideAttrs
  (old: {
    meta = (old.meta or { }) // {
      description = "The Boomdrive set's herdr plugins, Flume's and sluice's, in one package";
      homepage = "https://github.com/boomdrivedev/boomdrive";
      license = with lib.licenses; [
        asl20
        mit
      ];
    };
  })
