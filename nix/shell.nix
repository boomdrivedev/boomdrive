# The flake's shell, devShells.<system>.default (record 0023; design
# Decision 4 of the change
# herdr-and-ghostty-come-with-the-flake-and-an-app-opens-the-agents): the
# set's runner, Flume, sluice, crew, timber, boom, herdr, Rex, portless,
# worktrunk and crew's companions on PATH, made with the set's own
# nixpkgs, and a hook that starts herdr on entering. It links no plugin,
# which the modules do, starts no proxy of portless's, and writes no file.
# portless is in it because crew's board reads its routes (design Decision
# 7 of the change portless-comes-with-the-flake), worktrunk's `wt` because
# crew and sluice call it (design Decision 4 of the change
# worktrunk-comes-with-the-flake), and crew's companions, Pending You,
# Plannotator and plannotator-tui, because crew's sessions run them
# (design Decision 10 of the change crews-companions-come-with-the-flake);
# Pending You's folder is the modules' to write. timber is in it because
# the person and the agents run it in a checkout (design Decision 8 of the
# change timber-comes-with-boomdrives-flake); its serving process is
# timber's own to start. boom is in it for the same reason, since the
# person and the agents run `boom` in a checkout as they run `timber`; the
# shell links no plugin of boom's, which boom's own module loads where the
# host turns it on (design Decision 6 of the change
# the-set-turns-boom-on-with-its-own-switch). Rex is in it beside herdr,
# since Flume in the shell drives whichever terminal its settings name from
# the PATH (design Decision 5 of the change
# the-set-carries-rex-matched-to-flume). Ghostty and the launcher are not
# in it, since a person in the shell is in a terminal already. The
# repository's own development shell is devenv's (devenv.nix).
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
