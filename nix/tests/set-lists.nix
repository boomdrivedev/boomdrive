# The cases on the flake's lists of each system's store paths,
# lib.setLists, which the family's cache's apply holds each system's paths
# to (a-nix-closure-is-one-artifact-naming-its-roots;
# the-familys-nix-cache-is-installations-of-the-flake-that-timber-applies),
# and on their maker, nix/set-list.nix, which names each package's default
# outputs, the paths that timber's spec nix-cache-target says a list holds.
# A list belongs to a commit, so the cases call the flake with a `self` of
# their own that names one, as a clean checkout's flake evaluation gives
# it, and with t.outputs' `self`, which names none
# (a-gate-check-fails-what-it-cannot-read). The runner's path names the
# root tree of the flake's source, so a `self` that names another commit
# over the same source gives the same runner
# (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree).
# Each case computes the paths and builds nothing. Last, nix/moon.yml,
# read line by line as it is laid out, as publish.nix reads it: the gate
# task nix:set-lists, which writes each list. The runner's path names the
# root tree, which files outside the task's inputs also change, so the
# task's env gives it moon's $vcsRevision, which fixes the tree, and no
# run replays the lists of another tree
# (the-flakes-merge-gate-builds-each-system-and-boots).
t:
let
  inherit (t) lib systems;

  # The commit the cases' `self` names.
  rev = "0123456789abcdef0123456789abcdef01234567";

  # Another commit over the same source.
  otherRev = "fedcba9876543210fedcba9876543210fedcba98";

  # The flake's outputs called with the lock's inputs and a `self` of its
  # own fixed point over this tree that names the commit `at`.
  committedAt =
    at:
    let
      called = t.flake.outputs (t.inputs // { self = fixed; });
      fixed = called // {
        outPath = toString ../..;
        inherit (t) inputs;
        outputs = called;
        rev = at;
        shortRev = builtins.substring 0 7 at;
        _type = "flake";
      };
    in
    called;
  committed = committedAt rev;
  other = committedAt otherRev;

  lessThan = a: b: a < b;

  # The maker's list of `packages`, and the text of a list of `paths`.
  listOf = packages: import ../set-list.nix { inherit lib packages; };
  textOf = paths: lib.concatMapStrings (path: "${path}\n") (lib.sort lessThan paths);

  # The lines of nix/moon.yml's task `name`, after its own line, up to the
  # next line of the tasks' indent or less, a task's or a comment's.
  moon = lib.splitString "\n" (builtins.readFile ../moon.yml);
  taskOf =
    name:
    let
      start = lib.lists.findFirstIndex (l: l == "  ${name}:") null moon;
      after = lib.drop (start + 1) moon;
      end = lib.lists.findFirstIndex (
        l: builtins.match " {0,2}[^ ].*" l != null
      ) (builtins.length after) after;
    in
    if start == null then [ ] else lib.take end after;
  has = re: lib.any (l: builtins.match re l != null);
  # Whether a line of `from` is `text`, after its indent.
  holds = text: has " *${lib.escapeRegex text}";
in
{
  # Each system's text is the maker's list of that system's packages,
  # sorted, one to a line and newline-ended, each line a path of an output
  # of one of them, `default`, Flume's package, adding no line, and its
  # runner's line is that system's runner of the commit's tree, the one
  # that another commit over the same source also gives.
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
        outputs = lib.concatMap (
          package: map (output: package.${output}.outPath) (package.outputs or [ "out" ])
        ) (builtins.attrValues packages);
        runner = packages.boomdrive;
        otherRunner = other.packages.${system}.boomdrive;
        stray = builtins.filter (line: !builtins.elem line outputs) lines;
      in
      t.expect (lib.last split == "") "${name} does not end each line with a newline"
      ++ t.expect (!builtins.elem "" lines) "${name} holds an empty line"
      ++ t.expect (lines == lib.sort lessThan lines) "${name} is not sorted"
      ++ t.expect (lines == lib.unique lines) "${name} names a path twice"
      ++ t.expect (stray == [ ]) "${name} names paths that no package's output has: ${toString stray}"
      ++ t.expect (
        text == listOf packages
      ) "${name} is not nix/set-list.nix's list of the system's packages"
      ++ t.expect (
        text == listOf (removeAttrs packages [ "default" ])
      ) "${name} holds a line for default that no other package gives"
      ++ t.expect (builtins.elem runner.outPath lines) "${name} does not name the runner's path"
      ++ t.expect (lib.hasSuffix "-boomdrive" runner.outPath) "${name}'s runner's path ${runner.outPath} does not end in -boomdrive"
      ++ t.expect (builtins.elem otherRunner.outPath lines) "${name} does not name ${otherRunner.outPath}, the runner of another commit over the same source"
    ) systems;

  # A package's list names each of its default outputs, the paths that
  # `nix build` prints for it, and none of its other outputs. nixpkgs'
  # stdenv names `bin` and `man` of `bin`, `out`, `man` and `dev` as the
  # outputs to install, so a list of the first output alone would leave
  # `man` out. A package that names one output by `outputSpecified`, as
  # nixpkgs' `drv.dev` does, gives that one, and a bare derivation, which
  # names neither, gives `out`, as Nix 2.34's `nix build --dry-run --json`
  # answers for the three.
  "A package's default outputs" =
    let
      pkgs = t.inputs.nixpkgs.legacyPackages.x86_64-linux;
      several = pkgs.stdenvNoCC.mkDerivation {
        name = "several";
        outputs = [
          "bin"
          "out"
          "man"
          "dev"
        ];
        dontUnpack = true;
        installPhase = "mkdir $bin $out $man $dev";
      };
      bare = derivation {
        name = "bare";
        system = "x86_64-linux";
        builder = "/bin/sh";
        outputs = [
          "lib"
          "out"
        ];
      };
      text = listOf { inherit several; };
      lines = lib.splitString "\n" text;
    in
    t.expect
      (
        several.meta.outputsToInstall == [
          "bin"
          "man"
        ]
      )
      "nixpkgs' stdenv names ${toString several.meta.outputsToInstall} as several's outputs to install, not bin and man"
    ++ t.expect (builtins.elem several.bin.outPath lines) "the list of several does not name its default output bin"
    ++ t.expect (builtins.elem several.man.outPath lines) "the list of several does not name its default output man"
    ++ t.expect (
      text == textOf [
        several.bin.outPath
        several.man.outPath
      ]
    ) "the list of several names outputs other than bin and man: ${text}"
    ++ t.expect (
      listOf { inherit (several) dev; } == textOf [ several.dev.outPath ]
    ) "the list of several.dev is not its output dev alone"
    ++ t.expect (
      listOf { inherit bare; } == textOf [ bare.out.outPath ]
    ) "the list of a bare derivation is not its output out alone";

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

  # nix:set-lists writes each system's lib.setLists to dist/set-<system>,
  # unchanged, by nix's own evaluation of the flake, with nix's caches in a
  # scratch folder it removes, reading the flake's files and the runner's
  # source; its env gives moon's $vcsRevision, so its key names the
  # commit, which fixes the tree; it is tagged check-static and runs from the workspace root by
  # moon's system toolchain alone.
  "The task" =
    let
      task = taskOf "set-lists";
    in
    if task == [ ] then
      [ "moon declares no task set-lists" ]
    else
      t.expect (holds "script: 'mkdir -p dist && cache=$(mktemp -d) && trap ''rm -rf \"$cache\"'' EXIT && for system in x86_64-linux aarch64-linux aarch64-darwin; do XDG_CACHE_HOME=$cache nix eval --raw \".#lib.setLists.$system\" > \"dist/set-$system\" || exit 1; done'" task) "the task set-lists does not write each system's lib.setLists to dist/set-<system>"
      ++ t.expect (holds "env: {BOOMDRIVE_LISTS_REVISION: '$vcsRevision'}" task) "the task set-lists does not give its env moon's $vcsRevision"
      ++ t.expect (holds "inputs: ['/flake.nix', '/flake.lock', '/nix/**/*', '/Cargo.toml', '/Cargo.lock', '/.prototools', '/crates/**/*']" task) "the task set-lists does not read the flake's files and the runner's source"
      ++ t.expect (holds "outputs: ['/dist/set-x86_64-linux', '/dist/set-aarch64-linux', '/dist/set-aarch64-darwin']" task) "the task set-lists does not declare the three dist/set-<system> files as its outputs"
      ++ t.expect (holds "tags: [check-static]" task) "the task set-lists is not tagged check-static alone"
      ++ t.expect (holds "toolchains: ['system']" task) "the task set-lists does not run by moon's system toolchain alone"
      ++ t.expect (holds "options: {runFromWorkspaceRoot: true}" task) "the task set-lists does not run from the workspace root";
}
