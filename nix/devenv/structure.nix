# A repository's drawing of its structure: the command `check-structure`, LikeC4's
# own command, and LikeC4's viewer, which `devenv up structure` starts.
# `structure/` is the repository's own part. The shared part lies beside it, in
# `.structure/boomdrive`. One program lays it, for the check, the viewer and the
# entry of a shell, and no `files` of devenv's does: a task of devenv's lays those,
# and the merge queue runs none of devenv's tasks. boomdrive itself has no input of
# that name: it holds the shared folder, and its viewer shows `structure-whole/`,
# every repository's part together.
#
# The whole of what a repository writes, beside its drawing in `structure/`:
#
# devenv.yaml, the input, called `boomdrive`: under another name nothing is laid:
#   boomdrive:
#     url: github:boomdrivedev/boomdrive/<commit>
#     flake: false
# devenv.nix:
#   imports = [ "${inputs.boomdrive}/nix/devenv/structure.nix" ];
# structure/likec4.config.json:
#   { "name": "boomdrive", "include": { "paths": ["../.structure"] } }
# .gitignore:
#   /.structure/
# The root's moon.yml, where devenv.lock names the version of the shared part, so a
# new one runs the check anew:
#   lint-structure:
#     script: 'check-structure'
#     inputs: ['/structure/**/*', '/devenv.nix', '/devenv.lock']
#     tags: [check-static]
#     options: {runFromWorkspaceRoot: true}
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
  # Into the checkout that it is called in, which DEVENV_ROOT need not name, and
  # only where that holds a drawing. The link is made aside and renamed into place,
  # so a second check in the same checkout sees the old link or the new one, and
  # never none.
  lay = pkgs.writeShellApplication {
    name = "lay-structure";
    runtimeInputs = [
      pkgs.coreutils
      pkgs.git
    ];
    text = ''
      root="$(git rev-parse --show-toplevel)"
      cd "$root"
      [ -d structure ] || exit 0
      shared=${lib.escapeShellArg "${inputs.boomdrive}/structure/shared"}
      laid=.structure/boomdrive
      if [ "$(readlink "$laid" || true)" = "$shared" ]; then
        exit 0
      fi
      if [ -e "$laid" ] && [ ! -L "$laid" ]; then
        echo "$root/$laid is no link to the drawing's shared part: move it away" >&2
        exit 1
      fi
      # LikeC4 enters no folder of this name, so it reads nothing that a killed run
      # leaves there.
      mkdir -p .structure/node_modules
      aside="$(mktemp -d .structure/node_modules/lay.XXXXXX)"
      ln -s "$shared" "$aside/boomdrive"
      mv -fT "$aside/boomdrive" "$laid"
      rmdir "$aside"
    '';
  };
  check = pkgs.writeShellApplication {
    name = "check-structure";
    runtimeInputs = [
      likec4
      pkgs.findutils
      pkgs.git
    ];
    text = ''
      root="$(git rev-parse --show-toplevel)"
      cd "$root"
      # LikeC4 passes a folder that holds no drawing.
      if [ ! -d structure ] || [ -z "$(find structure -name '*.c4' -print -quit)" ]; then
        echo "$root/structure holds no drawing" >&2
        exit 1
      fi
      ${lib.optionalString takesShared (lib.getExe lay)}
      likec4 validate structure --max-warnings 0
      likec4 format --check structure
    '';
  };
in
{
  packages = [
    likec4
    check
  ];
  # A folder that can't be laid is named, and the shell opens all the same.
  enterShell = lib.optionalString takesShared "${lib.getExe lay} || true";
  # `likec4 start` writes a cache into its own folder, which the Nix store
  # refuses. So the viewer is built, served on a free port that LikeC4 picks
  # from 62001, and built again when a drawing changes. The build copies files
  # of the store, which are read-only, so each one starts with no folder.
  processes.structure = {
    exec = ''
      ${lib.optionalString takesShared "${lib.getExe lay} || exit"}
      rm -rf ${lib.escapeShellArg site}
      ${lib.getExe likec4} build ${folder} --output ${lib.escapeShellArg site}
      exec ${lib.getExe likec4} preview ${folder} --output ${lib.escapeShellArg site} --listen 127.0.0.1
    '';
    watch.paths = [ (config.devenv.root + "/structure") ];
    start.enable = false;
  };
}
