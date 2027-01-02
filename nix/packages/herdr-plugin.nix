# A tool's herdr plugin: plugins/herdr of `source`, the tool's input at
# the tag the set's lock pins, copied whole with the tool's version, so a
# plugin and its tool are one release (plugins-come-from-the-tools-flake).
# Nothing in it is rewritten, its scripts' interpreters among them: they
# find the tool on the user's PATH. The modules link it into the runner's
# user's herdr at each activation with herdr's own command, `herdr plugin
# link`. Where the tool's package names no version, as where the set does
# not know it (../tool-version.nix), neither does the plugin.
{
  lib,
  stdenvNoCC,
  tool,
  source,
}:
let
  name = lib.getName tool;
  version = tool.version or null;
in
stdenvNoCC.mkDerivation (
  import ./named.nix "${name}-herdr-plugin" version
  // {
    src = "${source}/plugins/herdr";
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
        "${name}'s herdr plugin" + lib.optionalString (version != null) ", at ${name} ${version}";
      inherit (tool.meta) homepage;
    };
  }
)
