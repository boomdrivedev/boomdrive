# A repository's drawing of its structure: the command `check-structure`, LikeC4's
# own command, and LikeC4's viewer, which `devenv up structure` starts.
# `structure/` is the repository's own part. The shared part lies beside it, in
# `.structure/boomdrive`, which .gitignore holds as `/.structure/`. One program lays
# it, for the check, the viewer and the entry of a shell, and no `files` of devenv's
# does, since the merge queue enters no shell. boomdrive itself has no input of that
# name: it holds the shared folder, and its viewer shows `structure-whole/`, every
# repository's part together.
#
# The task that a repository copies into its root's moon.yml. devenv.lock names the
# version of the shared part, so a new one runs the check anew:
#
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
      mkdir -p .structure
      aside="$(mktemp -d .structure/lay.XXXXXX)"
      ln -s "$shared" "$aside/boomdrive"
      mv -fT "$aside/boomdrive" "$laid"
      rmdir "$aside"
    '';
  };
  check = pkgs.writeShellApplication {
    name = "check-structure";
    runtimeInputs = [
      likec4
      pkgs.git
    ];
    text = ''
      root="$(git rev-parse --show-toplevel)"
      cd "$root"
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
