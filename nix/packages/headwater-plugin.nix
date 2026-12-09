# headwater's Boomdrive plugin: plugins/boomdrive of the source of the
# set's headwater, its tagged tree, copied whole with headwater's version,
# so the plugin and its headwater are one release
# (plugins-come-from-the-tools-flake;
# a-boomdrive-plugin-is-one-flake-across-the-tools). headwater's flake
# gives no package of the plugin at the set's tag, so the set copies it as
# herdr-plugin.nix copies a tool's herdr plugin. Nothing in it is
# rewritten: its adapter's declaration names `headwater`, which millpond's
# tick finds on its PATH. It holds millpond's adapter, `adapter.toml`
# beside its schema, and Flume's kinds under `kinds/`, which the modules
# give millpond and Flume (nix/modules/headwater.nix).
{
  stdenvNoCC,
  headwater,
}:
stdenvNoCC.mkDerivation {
  pname = "headwater-boomdrive-plugin";
  inherit (headwater) version;
  src = "${headwater.src}/plugins/boomdrive";
  dontConfigure = true;
  dontBuild = true;
  installPhase = ''
    runHook preInstall
    cp -R . "$out"
    runHook postInstall
  '';
  dontFixup = true;
  meta = {
    description = "headwater's Boomdrive plugin, at headwater ${headwater.version}";
    inherit (headwater.meta) homepage;
  };
}
