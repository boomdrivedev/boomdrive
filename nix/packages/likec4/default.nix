# LikeC4's command, at the version that package.json names. To bump: the version
# there, `npm install --package-lock-only --ignore-scripts`, then the hash below.
{
  lib,
  buildNpmPackage,
  makeWrapper,
  nodejs_24,
}:
buildNpmPackage {
  pname = "likec4";
  version = (lib.importJSON ./package.json).dependencies.likec4;
  src = lib.fileset.toSource {
    root = ./.;
    fileset = lib.fileset.unions [
      ./package.json
      ./package-lock.json
    ];
  };
  nodejs = nodejs_24;
  npmDepsHash = "sha256-NXyjY71B9rfr7Zajr+C/fFT9OJwPjINU+ebo84zKPpY=";
  # Playwright's browser is fetched by none: only an export to a picture uses one.
  npmFlags = [ "--ignore-scripts" ];
  dontNpmBuild = true;
  nativeBuildInputs = [ makeWrapper ];
  installPhase = ''
    runHook preInstall
    mkdir -p $out/lib $out/bin
    cp -R node_modules $out/lib/node_modules
    makeWrapper ${lib.getExe nodejs_24} $out/bin/likec4 \
      --add-flags $out/lib/node_modules/likec4/bin/likec4.mjs
    runHook postInstall
  '';
  meta = {
    description = "Draws C4 models from text files";
    homepage = "https://likec4.dev";
    license = lib.licenses.mit;
    mainProgram = "likec4";
  };
}
