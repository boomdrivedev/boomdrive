# The flake's shell, devShells.<system>.default: the set's Flume, sluice,
# timber, boom, herdr, Rex and worktrunk on PATH, and no runner
# (a-host-has-no-runner), made with the set's own nixpkgs, and a hook that
# starts herdr on entering. It links no plugin, which the modules do, and
# writes no file. worktrunk's `wt` is in it because sluice's worktree
# driver calls it. timber is in it because the person and the agents run
# it in a checkout; its serving process is timber's own to start. boom is
# in it for the same reason, since the person and the agents run `boom` in
# a checkout as they run `timber`; the shell links no plugin of boom's,
# which boom's own module loads where the host turns it on. Rex is in it
# beside herdr, since Flume in the shell drives whichever terminal its
# settings name from the PATH. Ghostty and the launcher are not in it,
# since a person in the shell is in a terminal already. The repository's
# own development shell is devenv's (devenv.nix).
{ pkgs, set }:
pkgs.mkShellNoCC {
  packages = [
    set.flume
    set.sluice
    set.timber
    set.boom
    set.herdr
    set.rex
    set.worktrunk
  ];
  shellHook = builtins.readFile ./shell-hook.sh;
}
