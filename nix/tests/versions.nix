# The cases on each tool's version and least version
# (each-release-names-each-tools-least-version): the flake's lib.versions
# of each system against the set's packages and nix/least-versions.nix.
# Each case reads the packages' versions and builds nothing.
t:
let
  inherit (t) lib outputs;

  # The tools of the set whose versions a release's notes name: every
  # package of the set but the runner, its plugins, its launcher and its
  # marketplace. A tool that joins the set joins this list, the least
  # versions and nix/tests/typecheck.nix's set in one change.
  tools = [
    "boom"
    "flume"
    "ghostty"
    "headwater"
    "herdr"
    "millpond"
    "rex"
    "sluice"
    "timber"
    "worktrunk"
  ];
  least = import ../least-versions.nix;

  # A check's failures over each system's versions.
  each = check: lib.concatMap (system: check system outputs.lib.versions.${system}) t.systems;

  # A version: digits and dots, with a suffix of `-` and letters, digits
  # and dots, as Rex's `0.1.0-preview.14` has.
  isVersion =
    given:
    builtins.isString given && builtins.match "[0-9]+(\\.[0-9]+)*(-[A-Za-z0-9.]+)?" given != null;

  # The least versions against the set: `names` the set's tools, `versions`
  # each tool's version in the set and `least` the least versions. One
  # failure for a tool of the set with no least version, a least version of
  # a name the set does not hold, a least version that is not a version,
  # and a least version newer than the set's, each naming the tool and what
  # it found.
  leastHeld =
    {
      names,
      versions,
      least,
    }:
    lib.concatMap (
      tool: t.expect (least ? ${tool}) "${tool} is a tool of the set, and has no least version"
    ) names
    ++ lib.concatMap (
      tool:
      let
        given = least.${tool};
        version = versions.${tool} or null;
      in
      if !(builtins.elem tool names) then
        [ "the least versions name ${tool}, which the set does not hold" ]
      else if !(isVersion given) then
        [ "${tool}'s least version ${builtins.toJSON given} is not a version" ]
      else
        t.expect (
          !(isVersion version) || builtins.compareVersions given version <= 0
        ) "${tool}'s least version ${given} is newer than the set's ${tool} ${version}"
    ) (builtins.attrNames least);

  # One system's lib.versions as the check of the least versions reads it.
  leastOf = versions: {
    names = tools;
    versions = builtins.mapAttrs (_: given: given.version) versions;
    least = builtins.mapAttrs (_: given: given.least) versions;
  };

  # Each system's lib.versions against the others: one failure for each
  # tool whose version differs between two systems, naming the tool, the
  # first two systems in which it differs and both versions.
  systemsHeld =
    bySystem:
    let
      systems = builtins.attrNames bySystem;
      shown = version: if version == null then "no version" else version;
      versionOf = tool: system: bySystem.${system}.${tool}.version or null;
      differs =
        tool:
        let
          first = builtins.head systems;
          other = lib.findFirst (system: versionOf tool system != versionOf tool first) null (
            builtins.tail systems
          );
        in
        if other == null then
          [ ]
        else
          [
            "${tool} is ${shown (versionOf tool first)} on ${first} and ${shown (versionOf tool other)} on ${other}"
          ];
    in
    if systems == [ ] then
      [ ]
    else
      lib.concatMap differs (
        lib.unique (lib.concatMap (system: builtins.attrNames bySystem.${system}) systems)
      );

  # A case on made-up values: one failure, naming each of `words`.
  one =
    found: words: what:
    t.expect (
      builtins.length found == 1 && builtins.all (word: lib.hasInfix word (builtins.head found)) words
    ) "${what} gives ${builtins.toJSON found}";
in
{
  "Every system's versions" =
    t.expect (builtins.attrNames outputs.lib.versions == lib.sort lib.lessThan t.systems)
      "lib.versions gives ${toString (builtins.attrNames outputs.lib.versions)}, not ${toString t.systems}"
    ++ each (
      system: versions:
      t.expect (
        builtins.attrNames versions == tools
      ) "lib.versions.${system} names ${toString (builtins.attrNames versions)}, not ${toString tools}"
      ++ lib.concatMap (
        tool:
        let
          given = versions.${tool};
          package = outputs.packages.${system}.${tool}.version or null;
        in
        t.expect (given.version == package)
          "lib.versions.${system}.${tool}.version is ${toString given.version}, and packages.${system}.${tool} is ${toString package}"
        ++
          t.expect (given.least == least.${tool} or null)
            "lib.versions.${system}.${tool}.least is ${toString given.least}, and nix/least-versions.nix names ${
              toString (least.${tool} or null)
            }"
      ) (lib.intersectLists tools (builtins.attrNames versions))
    );

  # No release is held back at the tree's records
  # (the-set-holds-each-tool-to-its-record-of-the-clouds-its-hosts-sync-with).
  "The tree's holds" = each (
    system: versions:
    lib.concatMap (
      tool:
      let
        held = versions.${tool}.held or "absent";
      in
      t.expect (held == null) "lib.versions.${system}.${tool}.held is ${builtins.toJSON held}, not null"
    ) (builtins.attrNames versions)
  );

  "The runner and the plugins are not tools of the versions" = each (
    system: versions:
    let
      others = builtins.filter (
        name:
        builtins.elem name [
          "boomdrive"
          "default"
        ]
        || lib.hasInfix "plugin" name
        || lib.hasInfix "launcher" name
      ) (builtins.attrNames versions);
    in
    t.expect (others == [ ]) "lib.versions.${system} names ${toString others}"
  );

  "The tree's least versions" = each (_: versions: leastHeld (leastOf versions));

  "A least version newer than the set's" =
    one
      (leastHeld {
        names = [ "flume" ];
        versions.flume = "0.38.3";
        least.flume = "0.39.0";
      })
      [
        "flume"
        "0.39.0"
        "0.38.3"
      ]
      "flume at 0.38.3 with the least version 0.39.0";

  "A tool with no least version" = one (leastHeld {
    names = [
      "flume"
      "sluice"
    ];
    versions = {
      flume = "0.38.3";
      sluice = "0.115.3";
    };
    least.flume = "0.38.3";
  }) [ "sluice" ] "least versions that name no sluice";

  "A least version of a tool the set does not hold" = one (leastHeld {
    names = [ "flume" ];
    versions.flume = "0.38.3";
    least = {
      flume = "0.38.3";
      crew = "0.68.1";
    };
  }) [ "crew" ] "least versions that name crew";

  "What is not a version" =
    one
      (leastHeld {
        names = [ "sluice" ];
        versions.sluice = "0.116.8";
        least.sluice = "latest";
      })
      [
        "sluice"
        "latest"
      ]
      "sluice at 0.116.8 with the least version latest";

  "The tree's versions on every system" = systemsHeld outputs.lib.versions;

  "A version that differs between systems" =
    one
      (systemsHeld {
        aarch64-darwin.ghostty = {
          version = "1.4.0";
          least = "1.3.1";
        };
        x86_64-linux.ghostty = {
          version = "1.3.1";
          least = "1.3.1";
        };
      })
      [
        "ghostty"
        "aarch64-darwin"
        "x86_64-linux"
        "1.4.0"
        "1.3.1"
      ]
      "ghostty at 1.4.0 on aarch64-darwin and 1.3.1 on x86_64-linux";
}
