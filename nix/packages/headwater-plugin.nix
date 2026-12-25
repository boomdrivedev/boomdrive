# headwater's Boomdrive plugin: plugins/boomdrive of `src`, headwater's
# tree at the tag the set pins, copied whole at `version`, the set's
# headwater's, so the plugin and its headwater are one release
# (plugins-come-from-the-tools-flake;
# a-boomdrive-plugin-is-one-flake-across-the-tools). headwater's package
# names its revision and no version, so `version` is the tag the set's
# lock pins headwater at, as rollway-plugin.nix's is Rollway's.
# headwater's flake gives no package of the plugin at the set's tag, so
# the set copies it as herdr-plugin.nix copies a tool's herdr plugin.
# Nothing in it is rewritten: its adapter's declaration names `headwater`,
# which millpond's tick finds on its PATH. It holds millpond's adapter,
# `adapter.toml` beside its schema, and Flume's kinds under `kinds/`,
# which the modules give millpond and Flume (nix/modules/headwater.nix).
{
  stdenvNoCC,
  src,
  version,
}:
stdenvNoCC.mkDerivation {
  pname = "headwater-boomdrive-plugin";
  inherit version;
  src = "${src}/plugins/boomdrive";
  dontConfigure = true;
  dontBuild = true;
  installPhase = ''
    runHook preInstall
    cp -R . "$out"
    runHook postInstall
  '';
  dontFixup = true;
  meta = {
    description = "headwater's Boomdrive plugin, at headwater ${version}";
    homepage = "https://github.com/boomdrivedev/headwater";
  };
}
