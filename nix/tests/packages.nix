# The cases on the flake's package set, for each system the flake gives
# (the-flakes-set-is-each-tool-at-a-release-tag).
t:
let
  inherit (t)
    flake
    inputs
    lib
    outputs
    self
    systems
    ;
  gitCrates = import ./git-crates.nix { inherit lib; };
  libclang = import ./libclang.nix { inherit lib; };
  tags = import ./tags.nix { inherit lib; };
  fileVersion = import ../file-version.nix;
  runnerCrates = import ../packages/git-crates.nix;
  runnerLock = builtins.fromTOML (builtins.readFile ../../Cargo.lock);

  # The flake's outputs called with the lock's inputs and a `self` of its
  # own fixed point that holds `given`: its source, and what it names of
  # a commit.
  selfOf =
    given:
    let
      called = flake.outputs (inputs // { self = fixed; });
      fixed =
        called
        // {
          inherit inputs;
          outputs = called;
          _type = "flake";
        }
        // given;
    in
    called;

  # A check's failures over each system's packages of a set of outputs.
  eachOf = given: check: lib.concatMap (system: check system given.packages.${system}) systems;
  each = eachOf outputs;

  # The runner's source: the entries of this tree it copies, each under
  # its own name. The case lists no entry of the tree's root, which a task
  # beside the check may make and take away while it runs, as cargo makes
  # target/.
  held = [
    "Cargo.lock"
    "Cargo.toml"
    "crates"
  ];

  # A tool's plugin, held to the lock's tag of the tool.
  pluginOf =
    tool: system: packages:
    let
      plugin = packages."${tool}-herdr-plugin";
      source = "${inputs.${tool}.outPath}/plugins/herdr";
      version = t.lockedVersion tool;
    in
    t.expect (
      toString plugin.src == source
    ) "packages.${system}.${tool}-herdr-plugin is ${toString plugin.src}, not ${source}"
    ++ t.expect (
      plugin.version == version
    ) "packages.${system}.${tool}-herdr-plugin says ${plugin.version}, not ${tool}'s ${version}"
    ++ t.expect (plugin.dontFixup or false
    ) "packages.${system}.${tool}-herdr-plugin rewrites the plugin's files";

  # The set's herdr against the herdr Flume's tree pins and each plugin's
  # floor: `pinned` and `herdr` are versions, and `plugins` maps a
  # plugin's name to its manifest's `min_herdr_version`.
  herdrHeld =
    {
      pinned,
      herdr,
      plugins,
    }:
    t.expect (herdr == pinned)
      "the set's herdr is ${herdr}, and Flume's tree pins ${pinned}, the herdr its terminal profile was checked against"
    ++ lib.concatLists (
      lib.mapAttrsToList (
        name: floor:
        t.expect (
          !lib.versionOlder herdr floor
        ) "${name} asks for herdr ${floor}, and the set's herdr is ${herdr}"
      ) plugins
    );

  # The herdr Flume's devenv.nix pins at the tag the lock names for Flume,
  # `herdrVersion = "<v>";`, or null where no line names one.
  flumesDevenv = "${inputs.flume.outPath}/devenv.nix";
  flumesHerdr =
    let
      found = lib.concatMap (
        line:
        let
          matched = builtins.match ''[[:space:]]*herdrVersion = "([^"]+)";[[:space:]]*'' line;
        in
        lib.optional (matched != null) (builtins.head matched)
      ) (lib.splitString "\n" (builtins.readFile flumesDevenv));
    in
    if builtins.length found == 1 then builtins.head found else null;

  # The set's worktrunk against the worktrunk sluice's tree pins:
  # `pinned` and `worktrunk` are versions.
  worktrunkHeld =
    { pinned, worktrunk }:
    t.expect (worktrunk == pinned)
      "the set's worktrunk is ${worktrunk}, and sluice's tree pins ${pinned}, the worktrunk its worktree driver was checked against";

  # The worktrunk sluice's devenv.nix pins at the tag the lock names for
  # sluice: the `version` of the one block naming worktrunk's repository,
  # read up to the block's first closing line, or null where there is not
  # exactly one such block naming exactly one version.
  sluicesDevenv = "${inputs.sluice.outPath}/devenv.nix";
  sluicesWorktrunk =
    let
      lines = lib.splitString "\n" (builtins.readFile sluicesDevenv);
      matching = pattern: line: builtins.match pattern line != null;
      repos = lib.concatLists (
        lib.imap0 (
          i: line: lib.optional (matching ''[[:space:]]*repo = "max-sixty/worktrunk";[[:space:]]*'' line) i
        ) lines
      );
      rest = lib.drop (builtins.head repos + 1) lines;
      block = lib.take (lib.lists.findFirstIndex (matching "[[:space:]]*};[[:space:]]*")
        (builtins.length rest)
        rest
      ) rest;
      versions = lib.concatMap (
        line:
        let
          matched = builtins.match ''[[:space:]]*version = "([^"]+)";[[:space:]]*'' line;
        in
        lib.optional (matched != null) (builtins.head matched)
      ) block;
    in
    if builtins.length repos == 1 && builtins.length versions == 1 then
      builtins.head versions
    else
      null;

  # The release a Rex URL names, the last part of its path without
  # `.tar.gz`: `0.1.0-preview.14` of Rex's release's own URL.
  releaseOf = url: lib.removeSuffix ".tar.gz" (lib.last (lib.splitString "/" url));

  # A system's Rex against the release its URL names: `version` is the
  # package's, read from Rex's flake's sources.json.
  rexRelease =
    system: version: url:
    t.expect (
      version == releaseOf url
    ) "packages.${system}.rex says ${version}, not ${releaseOf url}, the release ${url} names";

  # The Rex flake.nix names and the lock locks, and the one Flume's
  # devenv.lock locks at the tag the lock names for Flume: `named` is
  # flake.nix's URL, `locked` the lock's node's `locked`, and `flumes`
  # Flume's devenv.lock's node, whose `original` is devenv.yaml's URL.
  setsRex = {
    named = flake.inputs.rex.url;
    inherit (t.lock.nodes.${t.lock.nodes.${t.lock.root}.inputs.rex}) locked;
  };
  flumesLock = "${inputs.flume.outPath}/devenv.lock";
  flumesRex =
    let
      lock = builtins.fromJSON (builtins.readFile flumesLock);
    in
    lock.nodes.${lock.nodes.${lock.root}.inputs.rex or ""} or null;
  rexHeld =
    {
      named,
      locked,
      flumes,
    }:
    t.expect (named == flumes.original.url)
      "flake.nix names Rex by ${named}, and Flume's tree locks ${flumes.original.url}, the Rex its Rex profile was checked against"
    ++
      t.expect (locked.url == flumes.locked.url && locked.narHash == flumes.locked.narHash)
        "flake.lock locks Rex at ${locked.url} (${locked.narHash}), and Flume's tree locks ${flumes.locked.url} (${flumes.locked.narHash})";

  # A Rex release's own URL and a hash, as a lock's node holds them.
  rexAt = release: hash: {
    original.url = "https://pkgs.superlogical.com/rex/nix/preview/${release}.tar.gz";
    locked = {
      url = "https://pkgs.superlogical.com/rex/nix/preview/${release}.tar.gz";
      narHash = "sha256-${hash}";
    };
  };
  preview14 = rexAt "0.1.0-preview.14" "fourteen";
  preview19 = rexAt "0.1.0-preview.19" "nineteen";

  # A system's Ghostty against the release Flume's ghostty window profile
  # was checked against. Flume's tree pins no Ghostty to read, so the
  # constant moves only with a check of Flume's profile.
  checked = "1.4.0";
  ghosttyHeld =
    system: package:
    t.expect (package.version == checked)
      "packages.${system}.ghostty is Ghostty ${package.version}, not ${checked}, the release Flume's window profile was checked against";

  # What a host that runs crew takes from crew's flake, and the set does
  # not hold (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).
  crewsPackages = [
    "crew"
    "pendingyou"
    "pendingyou-herdr-plugin"
    "plannotator"
    "plannotator-herdr-plugin"
    "plannotator-tui"
    "portless"
  ];
  crewsInputs = [
    "crew"
    "pendingyou"
    "llm-agents"
    "herdr-pendingyou"
    "herdr-annotate"
    "portless"
  ];

  # Each system's file of a tool against the tool's source, read from the
  # lock `lock` alone: the address of the input `<tool>-<system>` is that
  # system's file of the tool's release at the version the lock pins the
  # tool's source at. One failure for each system whose file is another, or
  # that has none, naming the tool, both versions and both addresses.
  filesHeld =
    lock: tool:
    let
      roots = lock.nodes.${lock.root}.inputs;
      source = lib.removePrefix "v" lock.nodes.${roots.${tool}}.original.ref;
      held =
        system:
        let
          name = "${tool}-${system}";
          url = lock.nodes.${roots.${name}}.original.url or "no address";
          named = builtins.tryEval (fileVersion lock name);
          version = if named.success then named.value else "no version";
          wanted = "https://github.com/boomdrivedev/${tool}/releases/download/v${source}/${name}.tar.gz";
        in
        if !(roots ? ${name}) then
          [ "the lock holds no input ${name}, ${tool}'s file for ${system}" ]
        else
          t.expect (version == source && url == wanted)
            "the input ${name} is of ${tool} ${version}, ${url}, and the lock pins ${tool}'s source at ${source}, whose file is ${wanted}";
    in
    lib.concatMap held systems;

  # The tree's lock with sluice's file for each system of `versions` at the
  # version it gives.
  sluicesFilesAt =
    versions:
    t.lock
    // {
      nodes =
        t.lock.nodes
        // lib.mapAttrs' (system: version: {
          name = t.lock.nodes.${t.lock.root}.inputs."sluice-${system}";
          value = {
            original.url = "https://github.com/boomdrivedev/sluice/releases/download/v${version}/sluice-${system}.tar.gz";
          };
        }) versions;
    };

  # A tool's package: made of its system's input alone, by one command.
  fileOf =
    tool: system: package:
    let
      name = "packages.${system}.${tool}";
      v = t.lockedVersion tool;
      version = package.version or "none";
      program = package.meta.mainProgram or "none";
      builds = lib.filter (line: line != "") (lib.splitString "\n" (package.buildCommand or ""));
      wanted = [
        "mkdir -p \"$out/bin\""
        "cp ${inputs."${tool}-${system}"}/* \"$out/bin/\""
        "test -x \"$out/bin/${tool}\""
        "printf '%s\\n' '${v}' > \"$out/bin/${tool}.version\""
      ];
    in
    t.expect (version == v) "${name} says ${version}, and the lock pins ${tool}'s source at ${v}"
    ++ t.expect (
      builds == wanted
    ) "${name}'s build is ${builtins.toJSON builds}, not ${builtins.toJSON wanted}"
    ++ t.expect (program == tool) "${name}'s program is ${program}, not ${tool}";

  # Each of the set's herdr plugins' floors, from its manifest.
  floorsOf =
    packages:
    lib.genAttrs [ "flume-herdr-plugin" "sluice-herdr-plugin" "timber-herdr-plugin" ] (
      name:
      (builtins.fromTOML (builtins.readFile "${packages.${name}.src}/herdr-plugin.toml"))
      .min_herdr_version
    );
in
{
  "The runner from this tree" = each (
    system: packages:
    let
      inherit (packages.boomdrive) src;
      name = "packages.${system}.boomdrive";
      taken = lib.sort lib.lessThan (map toString (src.paths or [ ]));
      tree = map (entry: "${self.outPath}/${entry}") held;
    in
    t.expect (taken == tree) "${name}'s source is of ${toString taken}, not ${toString tree}"
    ++ lib.concatMap (
      entry:
      let
        stored = /. + "${self.outPath}/${entry}";
        copy = builtins.unsafeDiscardStringContext "cp -R ${stored} \"$out/${entry}\"";
      in
      t.expect (lib.hasInfix copy (
        builtins.unsafeDiscardStringContext (src.buildCommand or "")
      )) "${name}'s source does not copy this tree's ${entry} as ${entry}"
    ) held
  );

  # The runner names no version, since no file of the tree carries one
  # (no-file-of-a-tree-carries-a-version), and its build is given the
  # root tree of the flake's whole source, which the script of the vendored
  # weir-git-tree prints from `self`'s path, and nothing that names a
  # commit, so the flake sets no BOOMDRIVE_TREE while it evaluates
  # (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree).
  "The runner names no version and is given its tree" = each (
    system: packages:
    let
      name = "packages.${system}.boomdrive";
      runner = packages.boomdrive;
      gives = builtins.unsafeDiscardStringContext ''
        BOOMDRIVE_TREE=$(sh "$cargoDeps/weir-git-tree-0.0.0/source-tree.sh" ${self.outPath})
        export BOOMDRIVE_TREE
      '';
      preBuild = builtins.unsafeDiscardStringContext (runner.drvAttrs.preBuild or "");
    in
    t.expect (runner.name == "boomdrive") "${name} is named ${runner.name}, not boomdrive"
    ++ t.expect (!(runner ? version)) "${name} gives the version ${runner.version or ""}"
    ++ t.expect (!(runner ? tree)) "${name} gives a tree of its own"
    ++
      t.expect (!(runner.drvAttrs ? BOOMDRIVE_TREE))
        "${name} sets BOOMDRIVE_TREE ${
          builtins.toJSON runner.drvAttrs.BOOMDRIVE_TREE or null
        } while the flake evaluates"
    ++
      t.expect (preBuild == gives)
        "${name}'s build does not give BOOMDRIVE_TREE what weir's script prints for the flake's source ${self.outPath}, but runs ${preBuild}"
  );

  # Two commits that hold one tree give one runner: the flake called with
  # two `self`s over one source, which name two commits, two dirty
  # revisions and two dates, gives one path of the runner for each system
  # (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree).
  "Two commits over one source give one runner" =
    let
      first = selfOf {
        outPath = toString ../..;
        rev = "0123456789abcdef0123456789abcdef01234567";
        shortRev = "0123456";
        dirtyRev = "0123456789abcdef0123456789abcdef01234567-dirty";
        lastModified = 1765929600;
        lastModifiedDate = "20251217000000";
      };
      second = selfOf {
        outPath = toString ../..;
        rev = "fedcba9876543210fedcba9876543210fedcba98";
        shortRev = "fedcba9";
        dirtyRev = "fedcba9876543210fedcba9876543210fedcba98-dirty";
        lastModified = 1766016000;
        lastModifiedDate = "20251218000000";
      };
    in
    lib.concatMap (
      system:
      let
        one = first.packages.${system}.boomdrive.outPath;
        other = second.packages.${system}.boomdrive.outPath;
      in
      t.expect (one == other)
        "packages.${system}.boomdrive is ${one} at one commit and ${other} at another over the same source"
    ) systems;

  # Another source gives another runner: the flake called with two `self`s
  # that differ in their source alone gives two paths for each system
  # (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree).
  "Another source gives another runner" =
    let
      first = selfOf { outPath = toString ../..; };
      second = selfOf { outPath = toString ../../crates; };
    in
    lib.concatMap (
      system:
      let
        one = first.packages.${system}.boomdrive.outPath;
        other = second.packages.${system}.boomdrive.outPath;
      in
      t.expect (one != other) "packages.${system}.boomdrive is ${one} over two sources"
    ) systems;

  "The runner's git crates" = gitCrates "nix/packages/git-crates.nix" runnerLock runnerCrates;

  # The type check's case on the runner's libclang fails the runner built
  # without bindgen's hook from this tree's Cargo.lock, which locks
  # bindgen, and passes it from a lock that locks none.
  "A runner without libclang" = each (
    system: packages:
    let
      name = "packages.${system}.boomdrive";
      unhooked = packages.boomdrive.overrideAttrs (old: {
        nativeBuildInputs = builtins.filter (
          input: (input.name or "") != "rust-bindgen-hook"
        ) old.nativeBuildInputs;
      });
      found = libclang name runnerLock unhooked;
      noBindgen = runnerLock // {
        package = builtins.filter (locked: locked.name != "bindgen") runnerLock.package;
      };
      foundWithout = libclang name noBindgen unhooked;
    in
    t.expect (
      builtins.length found == 1
      && lib.hasPrefix "${name} builds without bindgen's hook" (builtins.head found)
    ) "the runner without bindgen's hook gives ${builtins.toJSON found}"
    ++
      t.expect (foundWithout == [ ])
        "the runner without bindgen's hook, from a lock that locks no bindgen, gives ${builtins.toJSON foundWithout}"
  );

  "weir moved without its hash" =
    let
      moved = "1111111111111111111111111111111111111111";
      # The runner's crates of weir's, which alone move with weir.
      weirCrates = builtins.filter (lib.hasPrefix "weir-") (builtins.attrNames runnerCrates);
      lock = runnerLock // {
        package = map (
          package:
          if lib.hasPrefix "git+https://github.com/boomdrivedev/weir" (package.source or "") then
            package // { source = "git+https://github.com/boomdrivedev/weir?rev=${moved}#${moved}"; }
          else
            package
        ) runnerLock.package;
      };
      found = gitCrates "nix/packages/git-crates.nix" lock runnerCrates;
      named =
        crate:
        builtins.any (
          line:
          lib.hasPrefix "${crate}: " line
          && lib.hasInfix moved line
          && lib.hasInfix runnerCrates.${crate}.rev line
        ) found;
    in
    t.expect (
      builtins.length found == builtins.length weirCrates
    ) "a Cargo.lock that moves weir to ${moved} gives ${builtins.toJSON found}"
    ++ lib.concatMap (
      crate:
      t.expect (named crate) "a Cargo.lock that moves weir fails naming neither ${crate} nor both revisions"
    ) weirCrates;

  # Flume's flake builds Flume's tagged tree, and its package names no
  # version: the set's Flume is that package given its pin's tag, without
  # the `v`, by Flume's own `withVersion`, which copies the same files and
  # writes bin/flume.version beside the binary, so every installer of the
  # set's Flume installs the version flume reads
  # (a-tool-reads-its-version-from-the-package-that-installed-it; design
  # Decision 2 of the change
  # the-set-writes-flumes-inbox-and-sources-for-each-drive). versions.nix's
  # case "A tool's package names no version but its pin's" holds the same
  # tag (the-set-gives-flume-its-versions-in-host-set).
  "Flume through its own flake" = each (
    system: packages:
    let
      inherit (packages) flume;
      v = t.lockedVersion "flume";
      own = inputs.flume.packages.${system}.flume.withVersion v;
    in
    t.expect (
      flume.drvPath == own.drvPath
    ) "packages.${system}.flume is not Flume's flake's packages.${system}.flume.withVersion ${v}"
    ++
      t.expect ((flume.version or null) == v)
        "packages.${system}.flume says ${toString (flume.version or null)}, not Flume's locked ${v}"
  );

  # sluice's and timber's command lines are each the file of its release
  # for the system, an input that the lock names by its hash, at the
  # version the lock pins the tool's source at, and compiled nowhere: the
  # build is one command that copies the unpacked file's programs and writes
  # the version beside them, and runs no fixup, which would strip or patch
  # them (the-flakes-set-is-each-tool-at-a-release-tag;
  # a-tool-reads-its-version-from-the-package-that-installed-it).
  "sluice is its release's file" = each (system: packages: fileOf "sluice" system packages.sluice);
  "timber is its release's file" = each (system: packages: fileOf "timber" system packages.timber);

  # Each tool's three files and its source are of one version, by the lock.
  "A tool's files are of its source's version" = lib.concatMap (filesHeld t.lock) [
    "sluice"
    "timber"
  ];

  # A tool whose files and whose source name two versions fails for each
  # system, naming the tool and both.
  "Files of another version than the tool's source" =
    let
      source = t.lockedVersion "sluice";
      found = filesHeld (sluicesFilesAt (lib.genAttrs systems (_: "0.141.2"))) "sluice";
    in
    t.expect (
      builtins.length found == builtins.length systems
      && builtins.all (
        line:
        builtins.all (word: lib.hasInfix word line) [
          "sluice"
          source
          "0.141.2"
        ]
      ) found
    ) "sluice's files of 0.141.2 beside sluice's source at ${source} give ${builtins.toJSON found}";

  # A tool whose three files name two versions fails, naming the system
  # whose file is the other one.
  "One file of another version than the tool's others" =
    let
      found = filesHeld (sluicesFilesAt { aarch64-linux = "0.141.2"; }) "sluice";
    in
    t.expect (
      builtins.length found == 1
      && builtins.all (word: lib.hasInfix word (builtins.head found)) [
        "sluice-aarch64-linux"
        "0.141.2"
        (t.lockedVersion "sluice")
      ]
    ) "sluice's aarch64-linux file of 0.141.2 beside its others gives ${builtins.toJSON found}";

  # A file's address moved in flake.nix and not in the lock fails, naming
  # the input and both addresses.
  "A file's address moved without the lock" =
    let
      moved = "https://github.com/boomdrivedev/sluice/releases/download/v0.141.2/sluice-aarch64-darwin.tar.gz";
      found = tags (
        flake.inputs
        // {
          sluice-aarch64-darwin = flake.inputs.sluice-aarch64-darwin // {
            url = moved;
          };
        }
      ) t.lock;
    in
    t.expect (
      builtins.length found == 1
      && builtins.all (word: lib.hasInfix word (builtins.head found)) [
        "sluice-aarch64-darwin"
        moved
        flake.inputs.sluice-aarch64-darwin.url
      ]
    ) "flake.nix's sluice-aarch64-darwin at ${moved} gives ${builtins.toJSON found}";

  # herdr's own flake's package, unchanged, its version its pin's tag, as
  # versions.nix's cases hold.
  "herdr through its own flake" = each (
    system: packages:
    let
      inherit (packages) herdr;
      own = inputs.herdr.packages.${system}.herdr;
    in
    t.expect (
      herdr.drvPath == own.drvPath
    ) "packages.${system}.herdr is not herdr's flake's packages.${system}.herdr"
  );

  # worktrunk's flake gives its build its commit's short revision as its
  # git describe, and the set gives it its tag, as worktrunk's release
  # build gets it.
  "worktrunk through its own flake" = each (
    system: packages:
    let
      inherit (packages) worktrunk;
      own = inputs.worktrunk.packages.${system}.worktrunk;
      version = t.lockedVersion "worktrunk";
      name = "packages.${system}.worktrunk";
      program = worktrunk.meta.mainProgram or "none";
      given = worktrunk.drvAttrs.VERGEN_GIT_DESCRIBE or "nothing";
    in
    t.expect (
      toString worktrunk.src == toString own.src
    ) "${name}'s source is ${toString worktrunk.src}, not worktrunk's flake's ${toString own.src}"
    ++
      t.expect (worktrunk.cargoArtifacts.drvPath == own.cargoArtifacts.drvPath)
        "${name}'s dependencies are ${worktrunk.cargoArtifacts.drvPath}, not worktrunk's flake's ${own.cargoArtifacts.drvPath}"
    ++ t.expect (program == "wt") "${name}'s program is ${program}, not wt"
    ++ t.expect (
      worktrunk.version == version
    ) "${name} says ${worktrunk.version}, not its tag's ${version}"
    ++ t.expect (
      given == "v${version}"
    ) "${name}'s build is given VERGEN_GIT_DESCRIBE ${given}, not its tag v${version}"
  );

  # boom's flake builds boom's tagged tree, and its package names no
  # version: the set's boom is its flake's `boom` given its pin's tag,
  # without the `v`, by boom's own `withVersion`, which copies the same
  # files and writes bin/boom.version beside the binary, as Flume's is
  # (the-flakes-set-is-each-tool-at-a-release-tag;
  # a-tool-reads-its-version-from-the-package-that-installed-it).
  # versions.nix's case "A tool's package names no version but its pin's"
  # holds the same tag (the-set-gives-flume-its-versions-in-host-set).
  "boom through its own flake" = each (
    system: packages:
    let
      inherit (packages) boom;
      v = t.lockedVersion "boom";
      own = inputs.boom.packages.${system}.boom.withVersion v;
      name = "packages.${system}.boom";
      program = boom.meta.mainProgram or "none";
    in
    t.expect (
      boom.drvPath == own.drvPath
    ) "${name} is not boom's flake's packages.${system}.boom.withVersion ${v}"
    ++
      t.expect ((boom.version or null) == v)
        "${name} says ${toString (boom.version or null)}, not boom's locked ${v}"
    ++ t.expect (program == "boom") "${name}'s program is ${program}, not boom"
  );

  # Rollway's flake builds Rollway's tagged tree, fetching each git crate
  # by the hash its own tree holds: the set's rollway is that package,
  # unchanged. Its version is its pin's tag, which versions.nix's case
  # "A tool's package names no version but its pin's" holds
  # (the-set-gives-flume-its-versions-in-host-set;
  # a-tools-flake-takes-each-git-dependency-from-its-lock).
  "Rollway through its own flake" = each (
    system: packages:
    let
      inherit (packages) rollway;
      own = inputs.rollway.packages.${system}.rollway;
      name = "packages.${system}.rollway";
      program = rollway.meta.mainProgram or "none";
    in
    t.expect (
      rollway.drvPath == own.drvPath
    ) "${name} is not Rollway's flake's packages.${system}.rollway"
    ++ t.expect (program == "rollway") "${name}'s program is ${program}, not rollway"
  );

  "Ghostty on each system" = each (
    system: packages:
    let
      nixpkgs = inputs.nixpkgs.legacyPackages.${system};
      own = if lib.hasSuffix "-darwin" system then nixpkgs.ghostty-bin else nixpkgs.ghostty;
      named = if lib.hasSuffix "-darwin" system then "ghostty-bin" else "ghostty";
    in
    t.expect (
      packages.ghostty.drvPath == own.drvPath
    ) "packages.${system}.ghostty is not the flake's nixpkgs' ${named}"
    ++ ghosttyHeld system packages.ghostty
  );

  # SecretSpec is the flake's nixpkgs' own, unchanged, as Ghostty is, so
  # its path is the one the family's cache holds
  # (the-set-reaches-a-host-from-the-familys-cache; design Decision 5 of
  # the change a-host-the-cloud-serves-runs-agents-as-two-users).
  "SecretSpec from the flake's nixpkgs" = each (
    system: packages:
    let
      own = inputs.nixpkgs.legacyPackages.${system}.secretspec;
      name = "packages.${system}.secretspec";
      program = packages.secretspec.meta.mainProgram or "none";
    in
    t.expect (
      packages.secretspec.outPath == own.outPath
    ) "${name} is not the flake's nixpkgs' secretspec"
    ++ t.expect (program == "secretspec") "${name}'s program is ${program}, not secretspec"
  );

  "Ghostty moved with nixpkgs" =
    let
      found = ghosttyHeld "x86_64-linux" { version = "1.5.0"; };
    in
    t.expect (
      builtins.length found == 1
      && builtins.all (word: lib.hasInfix word (builtins.head found)) [
        "x86_64-linux"
        "1.5.0"
        "1.4.0"
      ]
    ) "a Ghostty 1.5.0 gives ${builtins.toJSON found}";

  "herdr is Flume's" =
    if flumesHerdr == null then
      [
        "Flume's pin of herdr could not be read: ${flumesDevenv} holds no one line herdrVersion = \"<version>\";"
      ]
    else
      each (
        _: packages:
        herdrHeld {
          pinned = flumesHerdr;
          herdr = packages.herdr.version;
          plugins = floorsOf packages;
        }
      );

  "herdr other than Flume's" =
    let
      found = herdrHeld {
        pinned = "0.9.6";
        herdr = "0.9.5";
        plugins = { };
      };
    in
    t.expect (
      builtins.length found == 1
      && builtins.all (word: lib.hasInfix word (builtins.head found)) [
        "0.9.6"
        "0.9.5"
      ]
    ) "a herdr 0.9.5 beside Flume's pin of 0.9.6 gives ${builtins.toJSON found}";

  "worktrunk is sluice's" =
    if sluicesWorktrunk == null then
      [
        "sluice's pin of worktrunk could not be read: ${sluicesDevenv} holds no one worktrunk block naming its version"
      ]
    else
      each (
        _: packages:
        worktrunkHeld {
          pinned = sluicesWorktrunk;
          worktrunk = packages.worktrunk.version;
        }
      );

  "worktrunk other than sluice's" =
    let
      found = worktrunkHeld {
        pinned = "0.81.0";
        worktrunk = "0.80.0";
      };
    in
    t.expect (
      builtins.length found == 1
      && builtins.all (word: lib.hasInfix word (builtins.head found)) [
        "0.81.0"
        "0.80.0"
      ]
    ) "a worktrunk 0.80.0 beside sluice's pin of 0.81.0 gives ${builtins.toJSON found}";

  # Rex's flake packages Rex's release binary, its version its release's:
  # the set's Rex is that package, unchanged.
  "Rex through its own flake" = each (
    system: packages:
    let
      inherit (packages) rex;
      own = inputs.rex.packages.${system}.rex;
      program = rex.meta.mainProgram or "none";
    in
    t.expect (
      rex.drvPath == own.drvPath
    ) "packages.${system}.rex is not Rex's flake's packages.${system}.rex"
    ++ t.expect (program == "rex") "packages.${system}.rex's program is ${program}, not rex"
    ++ rexRelease system rex.version setsRex.named
  );

  "Rex other than its URL's release" =
    let
      found = rexRelease "aarch64-darwin" "0.1.0-preview.15" preview14.original.url;
    in
    t.expect (
      builtins.length found == 1
      && builtins.all (word: lib.hasInfix word (builtins.head found)) [
        "0.1.0-preview.15"
        "0.1.0-preview.14"
      ]
    ) "a Rex 0.1.0-preview.15 under the URL of 0.1.0-preview.14 gives ${builtins.toJSON found}";

  "Rex is Flume's" =
    if flumesRex == null then
      [ "Flume's pin of Rex could not be read: ${flumesLock} locks no rex" ]
    else
      rexHeld (setsRex // { flumes = flumesRex; });

  "Rex other than Flume's" =
    let
      found = rexHeld {
        named = preview14.original.url;
        inherit (preview14) locked;
        flumes = preview19;
      };
    in
    t.expect
      (
        builtins.length found == 2
        && builtins.all (
          failure: lib.hasInfix preview14.locked.url failure && lib.hasInfix preview19.locked.url failure
        ) found
      )
      "a set's Rex 0.1.0-preview.14 beside Flume's lock of 0.1.0-preview.19 gives ${builtins.toJSON found}";

  "Rex moved without the lock" =
    let
      found = rexHeld {
        named = preview19.original.url;
        inherit (preview14) locked;
        flumes = preview19;
      };
    in
    t.expect
      (
        builtins.length found == 1
        && builtins.all (url: lib.hasInfix url (builtins.head found)) [
          preview14.locked.url
          preview19.locked.url
        ]
      )
      "flake.nix naming Rex 0.1.0-preview.19 and a lock of 0.1.0-preview.14 gives ${builtins.toJSON found}";

  "A plugin newer than herdr" =
    let
      found = herdrHeld {
        pinned = "0.9.5";
        herdr = "0.9.5";
        plugins.flume-herdr-plugin = "0.9.9";
      };
    in
    t.expect (
      builtins.length found == 1
      && builtins.all (word: lib.hasInfix word (builtins.head found)) [
        "flume-herdr-plugin"
        "0.9.9"
        "0.9.5"
      ]
    ) "a plugin asking for herdr 0.9.9 of a set's 0.9.5 gives ${builtins.toJSON found}";

  "Flume's plugin moves with Flume" = each (pluginOf "flume");
  "sluice's plugin moves with sluice" = each (pluginOf "sluice");
  "timber's plugin moves with timber" = each (pluginOf "timber");

  # The set's herdr plugins in one package: linkFarm's entries, each its
  # path under the package and what it links, are the two plugins and
  # nothing else, so no bin is there to clash in a profile, and it names
  # no version (no-file-of-a-tree-carries-a-version).
  "The set's herdr plugins in one package" = each (
    system: packages:
    let
      name = "packages.${system}.herdr-plugins";
      entries = packages.herdr-plugins.entries or { };
      held = {
        "share/herdr/plugins/flume" = packages.flume-herdr-plugin;
        "share/herdr/plugins/sluice" = packages.sluice-herdr-plugin;
      };
    in
    t.expect (builtins.attrNames entries == builtins.attrNames held)
      "${name} holds ${toString (builtins.attrNames entries)}, not ${toString (builtins.attrNames held)}"
    ++ lib.concatLists (
      lib.mapAttrsToList (
        path: plugin:
        t.expect (
          entries ? ${path} && entries.${path}.drvPath == plugin.drvPath
        ) "${name}'s ${path} is not packages.${system}.${plugin.pname}"
      ) held
    )
    ++ lib.concatMap (
      path:
      t.expect (path != "bin" && !lib.hasPrefix "bin/" path) "${name} holds ${path}, a bin of its own"
    ) (builtins.attrNames entries)
    ++
      t.expect (!(packages.herdr-plugins ? version))
        "${name} gives the version ${packages.herdr-plugins.version or ""}"
  );

  "A tag moved without the lock" =
    let
      inherit (t) lock;
      named = flake.inputs // {
        sluice = flake.inputs.sluice // {
          url = "github:boomdrivedev/sluice/v0.68.0";
        };
      };
      locked = lock // {
        nodes = lock.nodes // {
          sluice = lock.nodes.sluice // {
            original = lock.nodes.sluice.original // {
              ref = "v0.67.0";
            };
          };
        };
      };
      found = tags named locked;
    in
    t.expect (
      builtins.length found == 1
      && builtins.all (word: lib.hasInfix word (builtins.head found)) [
        "sluice"
        "v0.68.0"
        "v0.67.0"
      ]
    ) "flake.nix's sluice v0.68.0 under a lock of v0.67.0 gives ${builtins.toJSON found}";

  "A tool named by no release tag" =
    let
      inherit (t) lock;
      node = lock.nodes.${lock.root}.inputs.flume;
      named = flake.inputs // {
        flume = flake.inputs.flume // {
          url = "github:boomdrivedev/flume/main";
        };
      };
      locked = lock // {
        nodes = lock.nodes // {
          ${node} = lock.nodes.${node} // {
            original = lock.nodes.${node}.original // {
              ref = "main";
            };
          };
        };
      };
      found = tags named locked;
    in
    t.expect (
      builtins.length found == 1
      && builtins.all (word: lib.hasInfix word (builtins.head found)) [
        "flume"
        "main"
      ]
    ) "flake.nix and the lock naming flume by main give ${builtins.toJSON found}";

  "herdr named by no release tag" =
    let
      inherit (t) lock;
      node = lock.nodes.${lock.root}.inputs.herdr;
      named = flake.inputs // {
        herdr = flake.inputs.herdr // {
          url = "github:herdrdev/herdr/main";
        };
      };
      locked = lock // {
        nodes = lock.nodes // {
          ${node} = lock.nodes.${node} // {
            original = lock.nodes.${node}.original // {
              ref = "main";
            };
          };
        };
      };
      found = tags named locked;
    in
    t.expect (
      builtins.length found == 1
      && builtins.all (word: lib.hasInfix word (builtins.head found)) [
        "herdr"
        "main"
      ]
    ) "flake.nix and the lock naming herdr by main give ${builtins.toJSON found}";

  "worktrunk named by no release tag" =
    let
      inherit (t) lock;
      node = lock.nodes.${lock.root}.inputs.worktrunk;
      named = flake.inputs // {
        worktrunk = flake.inputs.worktrunk // {
          url = "github:max-sixty/worktrunk/main";
        };
      };
      locked = lock // {
        nodes = lock.nodes // {
          ${node} = lock.nodes.${node} // {
            original = lock.nodes.${node}.original // {
              ref = "main";
            };
          };
        };
      };
      found = tags named locked;
    in
    t.expect (
      builtins.length found == 1
      && builtins.all (word: lib.hasInfix word (builtins.head found)) [
        "worktrunk"
        "main"
      ]
    ) "flake.nix and the lock naming worktrunk by main give ${builtins.toJSON found}";

  "timber named by no release tag" =
    let
      inherit (t) lock;
      node = lock.nodes.${lock.root}.inputs.timber;
      named = flake.inputs // {
        timber = flake.inputs.timber // {
          url = "github:boomdrivedev/timber/main";
        };
      };
      locked = lock // {
        nodes = lock.nodes // {
          ${node} = lock.nodes.${node} // {
            original = lock.nodes.${node}.original // {
              ref = "main";
            };
          };
        };
      };
      found = tags named locked;
    in
    t.expect (
      builtins.length found == 1
      && builtins.all (word: lib.hasInfix word (builtins.head found)) [
        "timber"
        "main"
      ]
    ) "flake.nix and the lock naming timber by main give ${builtins.toJSON found}";

  "boom named by no release tag" =
    let
      inherit (t) lock;
      node = lock.nodes.${lock.root}.inputs.boom;
      named = flake.inputs // {
        boom = flake.inputs.boom // {
          url = "github:boomdrivedev/boom/main";
        };
      };
      locked = lock // {
        nodes = lock.nodes // {
          ${node} = lock.nodes.${node} // {
            original = lock.nodes.${node}.original // {
              ref = "main";
            };
          };
        };
      };
      found = tags named locked;
    in
    t.expect (
      builtins.length found == 1
      && builtins.all (word: lib.hasInfix word (builtins.head found)) [
        "boom"
        "main"
      ]
    ) "flake.nix and the lock naming boom by main give ${builtins.toJSON found}";

  "headwater named by no release tag" =
    let
      inherit (t) lock;
      node = lock.nodes.${lock.root}.inputs.headwater;
      named = flake.inputs // {
        headwater = flake.inputs.headwater // {
          url = "github:boomdrivedev/headwater/main";
        };
      };
      locked = lock // {
        nodes = lock.nodes // {
          ${node} = lock.nodes.${node} // {
            original = lock.nodes.${node}.original // {
              ref = "main";
            };
          };
        };
      };
      found = tags named locked;
    in
    t.expect (
      builtins.length found == 1
      && builtins.all (word: lib.hasInfix word (builtins.head found)) [
        "headwater"
        "main"
      ]
    ) "flake.nix and the lock naming headwater by main give ${builtins.toJSON found}";

  "Rollway named by no release tag" =
    let
      inherit (t) lock;
      node = lock.nodes.${lock.root}.inputs.rollway;
      named = flake.inputs // {
        rollway = flake.inputs.rollway // {
          url = "github:boomdrivedev/rollway/main";
        };
      };
      locked = lock // {
        nodes = lock.nodes // {
          ${node} = lock.nodes.${node} // {
            original = lock.nodes.${node}.original // {
              ref = "main";
            };
          };
        };
      };
      found = tags named locked;
    in
    t.expect (
      builtins.length found == 1
      && builtins.all (word: lib.hasInfix word (builtins.head found)) [
        "rollway"
        "main"
      ]
    ) "flake.nix and the lock naming rollway by main give ${builtins.toJSON found}";

  # Nothing of crew's, crew's companions' or portless's among the flake's
  # packages
  # (a-host-that-runs-crew-takes-the-boomdrive-crew-flake).
  "Nothing of crew's" = each (
    system: packages:
    lib.concatMap (
      name: t.expect (!(packages ? ${name})) "packages.${system} gives ${name}"
    ) crewsPackages
  );

  # No input of crew's, crew's companions' or portless's in flake.nix or
  # its lock.
  "No input of crew's" = lib.concatMap (
    name:
    t.expect (!(flake.inputs ? ${name})) "flake.nix names the input ${name}"
    ++ t.expect (!(t.lock.nodes.${t.lock.root}.inputs ? ${name})) "flake.lock locks the input ${name}"
  ) crewsInputs;
}
