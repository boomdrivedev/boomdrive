# A repository's drawing of its structure: the command `check-structure`, LikeC4's
# own command, and LikeC4's viewer, which `devenv up structure` starts.
# `structure/` is the repository's own part. The shared part lies beside it, in
# `.structure/boomdrive`, which .gitignore holds as `/.structure/`, and which the
# check and the viewer lay, since the merge queue enters no shell. boomdrive itself
# has no input of that name: it holds the shared folder, and its viewer shows
# `structure-whole/`, every repository's part together.
#
# The task that a repository copies into its root's moon.yml. devenv.lock names the
# version of the shared part, so a new one runs the check anew:
#
#   lint-structure:
#     command: 'check-structure'
#     inputs: ['/structure/**/*', '/devenv.nix', '/devenv.yaml', '/devenv.lock']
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
  coreutils = "${pkgs.coreutils}/bin";
  site = "${config.devenv.state}/structure";
  takesShared = inputs ? boomdrive;
  folder = if takesShared then "structure" else "structure-whole";
  # A link into the store, made aside and renamed into place, so a second check in
  # the same checkout sees the old link or the new one, and never none.
  lay = lib.optionalString takesShared ''
    shared=${lib.escapeShellArg "${inputs.boomdrive}/structure/shared"}
    laid=.structure/boomdrive
    if [ "$(${coreutils}/readlink "$laid" || true)" != "$shared" ]; then
      if [ -d "$laid" ] && [ ! -L "$laid" ]; then
        echo "$PWD/$laid is a folder, where a link to the shared part belongs: remove it" >&2
        exit 1
      fi
      ${coreutils}/mkdir -p .structure
      aside="$(${coreutils}/mktemp -d .structure/lay.XXXXXX)"
      ${coreutils}/ln -s "$shared" "$aside/boomdrive"
      ${coreutils}/mv -fT "$aside/boomdrive" "$laid"
      ${coreutils}/rmdir "$aside"
    fi
  '';
  # From the checkout that it is called in, which DEVENV_ROOT need not name.
  check = pkgs.writeShellApplication {
    name = "check-structure";
    text = ''
      root="$(${lib.getExe pkgs.git} rev-parse --show-toplevel)"
      cd "$root"
      ${lay}
      ${lib.getExe likec4} validate structure --max-warnings 0
      ${lib.getExe likec4} format --check structure
    '';
  };
in
{
  packages = [
    likec4
    check
  ];
  # `likec4 start` writes a cache into its own folder, which the Nix store
  # refuses. So the viewer is built, served on a free port that LikeC4 picks
  # from 62001, and built again when a drawing changes. The build copies files
  # of the store, which are read-only, so each one starts with no folder.
  processes.structure = {
    exec = ''
      ${lay}
      rm -rf ${lib.escapeShellArg site}
      ${lib.getExe likec4} build ${folder} --output ${lib.escapeShellArg site}
      exec ${lib.getExe likec4} preview ${folder} --output ${lib.escapeShellArg site} --listen 127.0.0.1
    '';
    watch.paths = [ (config.devenv.root + "/structure") ];
    start.enable = false;
  };
}
