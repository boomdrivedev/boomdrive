# A tool's herdr plugin: plugins/herdr of `source`, the tool's input at
# the tag the set's lock pins, copied whole with the tool's version, so a
# plugin and its tool are one release (plugins-come-from-the-tools-flake).
# Nothing in it is rewritten, its scripts' interpreters among them: they
# find the tool on the user's PATH. The modules link it into the runner's
# user's herdr at each activation with herdr's own command, `herdr plugin
# link`.
{
  stdenvNoCC,
  tool,
  source,
}:
stdenvNoCC.mkDerivation {
  pname = "${tool.pname}-herdr-plugin";
  inherit (tool) version;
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
    description = "${tool.pname}'s herdr plugin, at ${tool.pname} ${tool.version}";
    inherit (tool.meta) homepage;
  };
}
