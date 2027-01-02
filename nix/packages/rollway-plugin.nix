# Rollway's Boomdrive plugin: plugins/boomdrive of `src`, Rollway's tree
# at the tag the set pins, copied whole at `version`, the set's Rollway's,
# so the plugin and its Rollway are one release
# (plugins-come-from-the-tools-flake;
# a-boomdrive-plugin-is-one-flake-across-the-tools; design Decision 1 of
# the change the-host-holds-rollway-and-its-plan-kind). Rollway's flake
# gives no package of the plugin at the set's tag, so the set copies it as
# headwater-plugin.nix copies headwater's. Nothing in it is rewritten: the
# command stages of its kinds name `rollway`, which Flume's service finds
# on its PATH. It holds Flume's kinds under `kinds/`, `plan@<version>`
# among them, which the modules give Flume (nix/modules/rollway.nix).
# `version` is null where the set does not know it (../tool-version.nix),
# and the plugin then names none.
{
  lib,
  stdenvNoCC,
  src,
  version,
}:
stdenvNoCC.mkDerivation (
  import ./named.nix "rollway-boomdrive-plugin" version
  // {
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
      description =
        "Rollway's Boomdrive plugin" + lib.optionalString (version != null) ", at Rollway ${version}";
      homepage = "https://github.com/boomdrivedev/rollway";
    };
  }
)
