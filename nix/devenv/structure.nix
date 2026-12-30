# A repository's drawing of its structure: LikeC4's command, the shared folder beside
# the repository's own, and LikeC4's viewer, which `devenv up structure` starts.
# `structure/` is the repository's own part, and `.structure/` is in .gitignore.
# boomdrive itself has no input of that name: it holds the shared folder, and its
# viewer shows `structure-whole/`, every repository's part together.
{
  config,
  lib,
  pkgs,
  inputs,
  ...
}:
let
  likec4 = pkgs.callPackage ../packages/likec4 { };
  site = "${config.devenv.state}/structure";
  takesShared = inputs ? boomdrive;
  folder = if takesShared then "structure" else "structure-whole";
in
{
  packages = [ likec4 ];
  files = lib.optionalAttrs takesShared {
    ".structure/boomdrive".source = "${inputs.boomdrive}/structure/shared";
  };
  # `likec4 start` writes a cache into its own folder, which the Nix store
  # refuses. So the viewer is built, served on a free port that LikeC4 picks
  # from 62001, and built again when a drawing changes. The build copies files
  # of the store, which are read-only, so each one starts with no folder.
  processes.structure = {
    exec = ''
      rm -rf ${lib.escapeShellArg site}
      ${lib.getExe likec4} build ${folder} --output ${lib.escapeShellArg site}
      exec ${lib.getExe likec4} preview ${folder} --output ${lib.escapeShellArg site} --listen 127.0.0.1
    '';
    watch.paths = [ (config.devenv.root + "/structure") ];
    start.enable = false;
  };
}
