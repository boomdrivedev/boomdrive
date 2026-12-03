# The family-packages spec's cases on the flake's package set (design
# Decisions 2 and 3), for each system the flake gives.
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
  tags = import ./tags.nix { inherit lib; };
  runnerCrates = import ../packages/git-crates.nix;
  runnerLock = builtins.fromTOML (builtins.readFile ../../Cargo.lock);
  runnerManifest = builtins.fromTOML (builtins.readFile ../../Cargo.toml);

  # A check's failures over each system's packages of a set of outputs.
  eachOf = given: check: lib.concatMap (system: check system given.packages.${system}) systems;
  each = eachOf outputs;

  # The runner's source: this tree's top-level entries, and every file
  # under crates/, each as the source's filter takes it or leaves it.
  # The entries leave out those .gitignore names at the top of the tree:
  # git tracks none of them, so the flake's own tree never holds one, and
  # a task beside the check may make one while it runs, as cargo makes
  # target/. The filter reads the root apart from this listing, and
  # takes an entry its read did not see, so such an entry made between
  # the two reads failed the case.
  ignored = lib.pipe (builtins.readFile ../../.gitignore) [
    (lib.splitString "\n")
    (lib.filter (line: line != "" && !lib.hasPrefix "#" line))
    (map (line: lib.removeSuffix "/" (lib.removePrefix "/" line)))
    (lib.filter (name: !lib.hasInfix "/" name))
  ];
  entries = removeAttrs (builtins.readDir ../..) ignored;
  held = [
    "Cargo.lock"
    "Cargo.toml"
    "crates"
  ];
  crateFiles = map toString (lib.filesystem.listFilesRecursive ../../crates);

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
  # floor (design Decision 1): `pinned` and `herdr` are versions, and
  # `plugins` maps a plugin's name to its manifest's `min_herdr_version`.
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

  # The set's worktrunk against the worktrunk sluice's tree pins (design
  # Decision 1): `pinned` and `worktrunk` are versions.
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
  # `.tar.gz`: `0.1.0-preview.14` of Rex's release's own URL (design
  # Decision 2 of the change the-set-carries-rex-matched-to-flume).
  releaseOf = url: lib.removeSuffix ".tar.gz" (lib.last (lib.splitString "/" url));

  # A system's Rex against the release its URL names: `version` is the
  # package's, read from Rex's flake's sources.json.
  rexRelease =
    system: version: url:
    t.expect (
      version == releaseOf url
    ) "packages.${system}.rex says ${version}, not ${releaseOf url}, the release ${url} names";

  # The Rex flake.nix names and the lock locks, and the one Flume's
  # devenv.lock locks at the tag the lock names for Flume (design Decision
  # 3 of the change the-set-carries-rex-matched-to-flume): `named` is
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
  # was checked against (Flume's statement, C.8; design Decision 2). Flume's
  # tree pins no Ghostty to read, so the constant moves only with a check
  # of Flume's profile.
  checked = "1.4.0";
  ghosttyHeld =
    system: package:
    t.expect (package.version == checked)
      "packages.${system}.ghostty is Ghostty ${package.version}, not ${checked}, the release Flume's window profile was checked against";

  # The set's portless against its tag (design Decision 1): `version` is
  # the package's, read from its tagged tree, and `locked` the lock's tag
  # without the v.
  portlessHeld =
    system: version: locked:
    t.expect (version == locked) "packages.${system}.portless says ${version}, not its tag's ${locked}";

  # Each system's portless.
  portlessOf = system: outputs.packages.${system}.portless;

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
    in
    t.expect (
      toString src.origSrc == self.outPath
    ) "${name}'s source is of ${toString src.origSrc}, not this tree"
    ++ lib.concatLists (
      lib.mapAttrsToList (
        entry: type:
        let
          takes = src.filter "${self.outPath}/${entry}" type;
          holds = builtins.elem entry held;
        in
        t.expect (takes == holds) "${name}'s source ${if takes then "takes" else "leaves out"} ${entry}"
      ) entries
    )
    ++ lib.concatMap (
      file: t.expect (src.filter file "regular") "${name}'s source leaves out ${file}"
    ) crateFiles
  );

  # The runner's version is its tree's, Cargo.toml's under
  # [workspace.package]: 0.0.0 at a commit of main, and the release's at
  # its tag, whose release commit writes it (record 0024, core.48).
  "The runner at its tree's version" = each (
    system: packages:
    let
      inherit (runnerManifest.workspace.package) version;
    in
    t.expect (
      packages.boomdrive.version == version
    ) "packages.${system}.boomdrive says ${packages.boomdrive.version}, not Cargo.toml's ${version}"
  );

  "The runner's git crates" = gitCrates "nix/packages/git-crates.nix" runnerLock runnerCrates;

  "weir moved without its hash" =
    let
      moved = "1111111111111111111111111111111111111111";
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
      builtins.length found == builtins.length (builtins.attrNames runnerCrates)
    ) "a Cargo.lock that moves weir to ${moved} gives ${builtins.toJSON found}"
    ++ lib.concatMap (
      crate:
      t.expect (named crate) "a Cargo.lock that moves weir fails naming neither ${crate} nor both revisions"
    ) (builtins.attrNames runnerCrates);

  # Flume's flake builds Flume's tagged tree, which carries its version
  # (design Decision 3): the set's Flume is that package, unchanged.
  "Flume through its own flake" = each (
    system: packages:
    let
      inherit (packages) flume;
      own = inputs.flume.packages.${system}.flume;
      version = t.lockedVersion "flume";
    in
    t.expect (
      flume.drvPath == own.drvPath
    ) "packages.${system}.flume is not Flume's flake's packages.${system}.flume"
    ++ t.expect (
      flume.version == version
    ) "packages.${system}.flume says ${flume.version}, not its tag's ${version}"
  );

  # sluice's flake builds sluice's tagged tree, which carries its version
  # (sluice's record 0111): the set's sluice is that package, unchanged.
  "sluice through its own flake" = each (
    system: packages:
    let
      inherit (packages) sluice;
      own = inputs.sluice.packages.${system}.default;
      version = t.lockedVersion "sluice";
    in
    t.expect (
      sluice.drvPath == own.drvPath
    ) "packages.${system}.sluice is not sluice's flake's packages.${system}.default"
    ++ t.expect (
      sluice.version == version
    ) "packages.${system}.sluice says ${sluice.version}, not its tag's ${version}"
  );

  # crew's tree carries its version, plugin/release.json, so the set's
  # crew is crew's flake's own package, unchanged, as Flume's is (the
  # change the-sets-crew-pin-takes-its-new-names, design Decision 2).
  "crew through its own flake" = each (
    system: packages:
    let
      inherit (packages) crew;
      own = inputs.crew.packages.${system}.crew;
      version = t.lockedVersion "crew";
    in
    t.expect (
      crew.drvPath == own.drvPath
    ) "packages.${system}.crew is not crew's flake's packages.${system}.crew"
    ++ t.expect (
      crew.version == version
    ) "packages.${system}.crew says ${crew.version}, not its tag's ${version}"
  );

  "herdr through its own flake" = each (
    system: packages:
    let
      inherit (packages) herdr;
      own = inputs.herdr.packages.${system}.herdr;
      version = t.lockedVersion "herdr";
    in
    t.expect (
      herdr.drvPath == own.drvPath
    ) "packages.${system}.herdr is not herdr's flake's packages.${system}.herdr"
    ++ t.expect (
      herdr.version == version
    ) "packages.${system}.herdr says ${herdr.version}, not its tag's ${version}"
  );

  # worktrunk's flake gives its build its commit's short revision as its
  # git describe, and the set gives it its tag, as worktrunk's release
  # build gets it (design Decision 2).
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

  # timber's flake builds timber's tagged tree, which carries its version
  # (timber's record 0031): the set's timber is its flake's `default`,
  # unchanged (the change timber-comes-with-boomdrives-flake, design
  # Decision 2).
  "timber through its own flake" = each (
    system: packages:
    let
      inherit (packages) timber;
      own = inputs.timber.packages.${system}.default;
      version = t.lockedVersion "timber";
      name = "packages.${system}.timber";
      program = timber.meta.mainProgram or "none";
    in
    t.expect (
      timber.drvPath == own.drvPath
    ) "${name} is not timber's flake's packages.${system}.default"
    ++ t.expect (timber.version == version) "${name} says ${timber.version}, not its tag's ${version}"
    ++ t.expect (program == "timber") "${name}'s program is ${program}, not timber"
  );

  # boom's flake builds boom's tagged tree, which carries its version
  # (a-build-takes-its-version-from-its-tree): the set's boom is its
  # flake's own, unchanged (the-flakes-set-is-each-tool-at-a-release-tag;
  # design Decisions 1 and 7 of the change
  # the-set-turns-boom-on-with-its-own-switch).
  "boom through its own flake" = each (
    system: packages:
    let
      inherit (packages) boom;
      own = inputs.boom.packages.${system}.boom;
      version = t.lockedVersion "boom";
      name = "packages.${system}.boom";
      program = boom.meta.mainProgram or "none";
    in
    t.expect (boom.drvPath == own.drvPath) "${name} is not boom's flake's packages.${system}.boom"
    ++ t.expect (boom.version == version) "${name} says ${boom.version}, not its tag's ${version}"
    ++ t.expect (program == "boom") "${name}'s program is ${program}, not boom"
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

  # Rex's flake packages Rex's release binary, its version its release's
  # (design Decision 2 of the change the-set-carries-rex-matched-to-flume):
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

  "portless from its source" = each (
    system: packages:
    let
      inherit (packages) portless;
      source = inputs.portless.outPath;
    in
    t.expect (
      toString portless.src == source
    ) "packages.${system}.portless is of ${toString portless.src}, not ${source}"
    ++
      t.expect ((portless.meta.mainProgram or null) == "portless")
        "packages.${system}.portless's program is ${
          toString (portless.meta.mainProgram or "none")
        }, not portless"
    ++ portlessHeld system portless.version (t.lockedVersion "portless")
  );

  "portless other than its tag" =
    let
      found = portlessHeld "x86_64-linux" "0.17.1" "0.17.0";
    in
    t.expect (
      builtins.length found == 1
      && builtins.all (word: lib.hasInfix word (builtins.head found)) [
        "0.17.1"
        "0.17.0"
      ]
    ) "a portless 0.17.1 under the lock's tag v0.17.0 gives ${builtins.toJSON found}";

  # Under pnpm 11 the fetch holds every platform's optional packages, so
  # its one hash is every system's (design Decision 3).
  "One fetch for every system" =
    let
      fetches = map (system: (portlessOf system).pnpmDeps) systems;
      hashes = lib.unique (map (deps: deps.outputHash) fetches);
    in
    t.expect (
      builtins.length hashes == 1
    ) "portless's fetches have the hashes ${toString hashes}, not one for every system"
    ++ lib.concatMap (
      system:
      let
        deps = (portlessOf system).pnpmDeps;
        major = lib.versions.major deps.pnpm.version;
      in
      t.expect (deps.pnpmWorkspaces == [ "portless" ])
        "packages.${system}.portless fetches ${builtins.toJSON deps.pnpmWorkspaces}, not the package portless alone"
      ++ t.expect (
        major == "11"
      ) "packages.${system}.portless is fetched with pnpm ${deps.pnpm.version}, not pnpm 11"
    ) systems;

  "The flake's Node.js" = lib.concatMap (
    system:
    t.expect
      ((portlessOf system).node.drvPath == inputs.nixpkgs.legacyPackages.${system}.nodejs_24.drvPath)
      "packages.${system}.portless runs on ${(portlessOf system).node.name}, not the flake's nixpkgs' nodejs_24"
  ) systems;

  # git is the host's own (records 0012 and 0023): portless's PATH is
  # given the flake's openssl, procps, which and hostname alone.
  "portless runs the host's git" = lib.concatMap (
    system:
    let
      given = (portlessOf system).runtimeInputs;
      nixpkgs = inputs.nixpkgs.legacyPackages.${system};
      expected = [
        nixpkgs.openssl
        nixpkgs.procps
        nixpkgs.which
        nixpkgs.hostname
      ];
      names = map lib.getName given;
    in
    t.expect (map (p: p.drvPath) given == map (p: p.drvPath) expected)
      "packages.${system}.portless's PATH is given ${toString names}, not the flake's nixpkgs' openssl, procps, which and hostname"
    ++ t.expect (!builtins.elem "git" names) "packages.${system}.portless's PATH is given git"
  ) systems;

  "Flume's plugin moves with Flume" = each (pluginOf "flume");
  "sluice's plugin moves with sluice" = each (pluginOf "sluice");
  "timber's plugin moves with timber" = each (pluginOf "timber");

  # The family-packages spec's "The plugins in one package": linkFarm's
  # entries, each its path under the package and what it links, are the
  # two plugins and nothing else, so no bin is there to clash in a profile.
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
      node = lock.nodes.${lock.root}.inputs.crew;
      named = flake.inputs // {
        crew = flake.inputs.crew // {
          url = "github:boomdrivedev/crew/main";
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
        "crew"
        "main"
      ]
    ) "flake.nix and the lock naming crew by main give ${builtins.toJSON found}";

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

  "portless named by no release tag" =
    let
      inherit (t) lock;
      node = lock.nodes.${lock.root}.inputs.portless;
      named = flake.inputs // {
        portless = flake.inputs.portless // {
          url = "github:vercel-labs/portless/main";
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
        "portless"
        "main"
      ]
    ) "flake.nix and the lock naming portless by main give ${builtins.toJSON found}";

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
}
