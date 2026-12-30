# A repository's drawing of its structure: the command `check-structure`, LikeC4's
# own command, and LikeC4's viewer, which `devenv up structure` starts.
# `structure/` is the repository's own part. The check works on a copy in the
# temporary folder, with the shared part beside it, and writes nothing in the
# checkout. For the viewer, an editor and the shell alone, devenv's `files` lays the
# shared part in `.structure/boomdrive`: a task of devenv's lays it, and the merge
# queue runs none of devenv's tasks. Each file is a link of its own, since devenv
# can't move a link to a folder when the pin changes. boomdrive itself has no input
# of that name: it holds the shared folder, and its viewer shows `structure-whole/`,
# every repository's part together.
#
# The whole of what a repository writes, beside its drawing in `structure/`:
#
# devenv.yaml, the input, called `boomdrive`: under another name the shared
# part is not taken:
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
  shared = "${inputs.boomdrive}/structure/shared";
  # Each file of the shared part, by its path in the folder. An attribute's name can
  # hold no reference to the store.
  sharedFiles = map (file: builtins.unsafeDiscardStringContext (lib.removePrefix "${shared}/" file)) (
    lib.filesystem.listFilesRecursive shared
  );
  folder = if takesShared then "structure" else "structure-whole";
  check = pkgs.writeShellApplication {
    name = "check-structure";
    runtimeInputs = [
      likec4
      pkgs.coreutils
      pkgs.findutils
      pkgs.git
      pkgs.gnused
    ];
    text = ''
      root="$(git rev-parse --show-toplevel)"
      # LikeC4 passes a folder that holds no drawing.
      if [ ! -d "$root/structure" ] || [ -z "$(find "$root/structure" -name '*.c4' -print -quit)" ]; then
        echo "$root/structure holds no drawing" >&2
        exit 1
      fi
      copy="$(mktemp -d)"
      trap 'rm -rf "$copy"' EXIT
      # LikeC4 prints a file's real path, which the lines below shorten.
      cd "$copy"
      real="$(pwd -P)"
      cp -R "$root/structure" structure
      ${lib.optionalString takesShared ''
        mkdir .structure
        ln -s ${lib.escapeShellArg shared} .structure/boomdrive
      ''}
      likec4_here() {
        likec4 "$@" 2>&1 | sed "s#$real/##g"
      }
      failed=0
      likec4_here validate structure --max-warnings 0 || failed=1
      likec4_here format --check structure || failed=1
      exit "$failed"
    '';
  };
in
{
  packages = [
    likec4
    check
  ];
  files = lib.optionalAttrs takesShared (
    lib.listToAttrs (
      map (file: {
        name = ".structure/boomdrive/${file}";
        value.source = "${shared}/${file}";
      }) sharedFiles
    )
  );
  # An earlier version of this file laid one link to the whole folder. devenv takes
  # it away only where its own list of files still names it.
  tasks = lib.optionalAttrs takesShared {
    "structure:remove-folder-link" = {
      description = "Remove the one link to the shared part's folder";
      exec = ''
        link=${lib.escapeShellArg "${config.devenv.root}/.structure/boomdrive"}
        if [ -L "$link" ] && [[ "$(readlink "$link")" == /nix/store/* ]]; then
          rm "$link"
        fi
      '';
      after = [ "devenv:files:cleanup" ];
      before = [ "devenv:files" ];
    };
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
