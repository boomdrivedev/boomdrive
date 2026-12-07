# The flake's shell, devShells.<system>.default: the set's runner, Flume,
# sluice, crew, timber, boom, herdr, Rex, portless, worktrunk and crew's
# companions on PATH, made with the set's own nixpkgs, and a hook that
# starts herdr on entering. It links no plugin, which the modules do,
# starts no proxy of portless's, and writes no file. portless is in it
# because crew's board reads its routes, worktrunk's `wt` because crew and
# sluice call it, and crew's companions, Pending You, Plannotator and
# plannotator-tui, because crew's sessions run them; Pending You's folder
# is the modules' to write. timber is in it because the person and the
# agents run it in a checkout; its serving process is timber's own to
# start. boom is in it for the same reason, since the person and the agents
# run `boom` in a checkout as they run `timber`; the shell links no plugin
# of boom's, which boom's own module loads where the host turns it on. Rex
# is in it beside herdr, since Flume in the shell drives whichever terminal
# its settings name from the PATH. Ghostty and the launcher are not in it,
# since a person in the shell is in a terminal already. The repository's
# own development shell is devenv's (devenv.nix).
{ pkgs, set }:
pkgs.mkShellNoCC {
  packages = [
    set.boomdrive
    set.flume
    set.sluice
    set.crew
    set.timber
    set.boom
    set.herdr
    set.rex
    set.portless
    set.worktrunk
    set.pendingyou
    set.plannotator
    set.plannotator-tui
  ];
  shellHook = builtins.readFile ./shell-hook.sh;
}
