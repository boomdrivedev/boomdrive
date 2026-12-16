# The cases on the flake's lists of each system's store paths,
# lib.setLists, which the family's cache's apply holds each system's paths
# to (a-nix-closure-is-one-artifact-naming-its-roots;
# the-familys-nix-cache-is-installations-of-the-flake-that-timber-applies).
# The runner's path names its commit, so the cases call the flake with a
# `self` of their own that names one, as a clean checkout's flake
# evaluation gives it, and with t.outputs' `self`, which names none
# (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree).
# Each case computes the paths and builds nothing.
t:
let
  inherit (t) lib systems;

  # The commit the cases' `self` names.
  rev = "0123456789abcdef0123456789abcdef01234567";

  # The flake's outputs called with the lock's inputs and a `self` of its
  # own fixed point that names the commit `rev`.
  committed = t.flake.outputs (t.inputs // { self = committedSelf; });
  committedSelf = committed // {
    outPath = toString ../..;
    inherit (t) inputs;
    outputs = committed;
    inherit rev;
    shortRev = builtins.substring 0 7 rev;
    _type = "flake";
  };

  lessThan = a: b: a < b;
in
{
  # Each system's text is the distinct outPaths of that system's packages,
  # sorted, one to a line and newline-ended, `default`, Flume's package,
  # adding no line, and its runner's line is that system's runner built at
  # the commit.
  "Each system's list" =
    let
      lists = committed.lib.setLists;
      names = builtins.attrNames lists;
    in
    t.expect (names == systems) "lib.setLists names ${toString names}, not ${toString systems}"
    ++ lib.concatMap (
      system:
      let
        name = "lib.setLists.${system}";
        text = lists.${system};
        split = lib.splitString "\n" text;
        lines = lib.init split;
        packages = committed.packages.${system};
        paths = map (package: package.outPath) (builtins.attrValues packages);
        others = builtins.attrNames (removeAttrs packages [ "default" ]);
        runner = packages.boomdrive;
        uncommitted = t.outputs.packages.${system}.boomdrive;
        stray = builtins.filter (line: !builtins.elem line paths) lines;
        missing = builtins.filter (path: !builtins.elem path lines) paths;
      in
      t.expect (lib.last split == "") "${name} does not end each line with a newline"
      ++ t.expect (!builtins.elem "" lines) "${name} holds an empty line"
      ++ t.expect (lines == lib.sort lessThan lines) "${name} is not sorted"
      ++ t.expect (lines == lib.unique lines) "${name} names a path twice"
      ++ t.expect (stray == [ ]) "${name} names paths that no package has: ${toString stray}"
      ++ t.expect (missing == [ ]) "${name} does not name the packages' paths ${toString missing}"
      ++ t.expect (builtins.elem packages.default.outPath lines) "${name} does not name default's path"
      ++
        t.expect (builtins.length lines == builtins.length others)
          "${name} holds ${toString (builtins.length lines)} lines, not one for each of the ${toString (builtins.length others)} packages but default"
      ++ t.expect (builtins.elem runner.outPath lines) "${name} does not name the runner's path"
      ++ t.expect (lib.hasSuffix "-boomdrive" runner.outPath) "${name}'s runner's path ${runner.outPath} does not end in -boomdrive"
      ++ t.expect (
        (runner.drvAttrs.BOOMDRIVE_REVISION or null) == rev
      ) "${name}'s runner is not built at the commit ${rev}"
      ++ t.expect (
        !builtins.elem uncommitted.outPath lines
      ) "${name} names the runner of a self that names no commit"
    ) systems;

  # A `self` that names no commit has no list, and one that names a
  # commit has one.
  "No commit" =
    let
      uncommitted = builtins.tryEval t.outputs.lib.setLists.x86_64-linux;
      atCommit = builtins.tryEval committed.lib.setLists.x86_64-linux;
    in
    t.expect (
      !uncommitted.success
    ) "lib.setLists.x86_64-linux evaluates where the flake's self names no commit"
    ++ t.expect atCommit.success "lib.setLists.x86_64-linux does not evaluate where the flake's self names a commit";
}
