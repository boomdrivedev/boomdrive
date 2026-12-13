# The cases on each tool's version and minimum version
# (each-release-names-each-tools-minimum-version): the flake's lib.versions
# of each system against the tags the set's lock pins, the set's packages
# and nix/minimum-versions.nix. A tool's version is its pin's tag, never
# what its package names (the-set-gives-flume-its-versions-in-host-set).
# Each release's versions.json, lib.versionsJson, gives them only where
# every system agrees
# (each-release-carries-install-sh-and-versions-json-as-the-flakes-outputs).
# Each case reads the lock and the packages' versions and builds nothing.
t:
let
  inherit (t) lib outputs;
  inherit (outputs.lib) pinnedTag;
  lock = ../../flake.lock;

  # The tools of the set whose versions a release's notes name: every
  # package of the set but the runner, its plugins, its launcher and its
  # marketplace. A tool that joins the set joins this list, the minimum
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
  minimum = import ../minimum-versions.nix;

  # The tools the set's lock pins at a release tag, whose version is that
  # tag's; the others' is their package's: Rex's archive, which the lock
  # pins by no tag, and Ghostty, of nixpkgs.
  tagged = [
    "boom"
    "flume"
    "headwater"
    "herdr"
    "millpond"
    "sluice"
    "timber"
    "worktrunk"
  ];

  # A package against its pin: one failure where the package of `tool`
  # gives a version, `package`, that is not `tag`'s without the `v`,
  # naming the tool and both versions. A package that gives no version,
  # null, passes.
  pinHeld =
    {
      tool,
      tag,
      package,
    }:
    lib.optional (
      package != null && package != lib.removePrefix "v" tag
    ) "${tool}'s package gives ${package}, and the set's lock pins ${tool} at ${tag}";

  # A check's failures over each system's versions.
  each = check: lib.concatMap (system: check system outputs.lib.versions.${system}) t.systems;

  # A version: digits and dots, with a suffix of `-` and letters, digits
  # and dots, as Rex's `0.1.0-preview.14` has.
  isVersion =
    given:
    builtins.isString given && builtins.match "[0-9]+(\\.[0-9]+)*(-[A-Za-z0-9.]+)?" given != null;

  # The minimum versions against the set: `names` the set's tools, `versions`
  # each tool's version in the set and `minimum` the minimum versions. One
  # failure for a tool of the set with no minimum version, a minimum version of
  # a name the set does not hold, a minimum version that is not a version,
  # and a minimum version newer than the set's, each naming the tool and what
  # it found.
  minimumHeld =
    {
      names,
      versions,
      minimum,
    }:
    lib.concatMap (
      tool: t.expect (minimum ? ${tool}) "${tool} is a tool of the set, and has no minimum version"
    ) names
    ++ lib.concatMap (
      tool:
      let
        given = minimum.${tool};
        version = versions.${tool} or null;
      in
      if !(builtins.elem tool names) then
        [ "the minimum versions name ${tool}, which the set does not hold" ]
      else if !(isVersion given) then
        [ "${tool}'s minimum version ${builtins.toJSON given} is not a version" ]
      else
        t.expect (
          !(isVersion version) || builtins.compareVersions given version <= 0
        ) "${tool}'s minimum version ${given} is newer than the set's ${tool} ${version}"
    ) (builtins.attrNames minimum);

  # One system's lib.versions as the check of the minimum versions reads it.
  minimumOf = versions: {
    names = tools;
    versions = builtins.mapAttrs (_: given: given.version) versions;
    minimum = builtins.mapAttrs (_: given: given.minimum) versions;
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

  # versions.json made from `versions`, every system's, as lib.versionsJson
  # makes it (nix/versions-json.nix).
  versionsJsonOf = versions: import ../versions-json.nix { inherit lib versions; };

  # The tree's versions.json, as each release carries it.
  versionsJson = builtins.fromJSON outputs.lib.versionsJson;

  # Made-up versions that disagree, each `findings` naming `words` once and
  # giving no text.
  refused =
    versions: words: what:
    let
      made = versionsJsonOf versions;
    in
    one made.findings words what
    ++ t.expect (made.text == null) "${what} gives the text ${builtins.toJSON made.text}";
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
          tag = pinnedTag lock tool;
          version =
            if builtins.elem tool tagged then
              lib.removePrefix "v" tag
            else
              outputs.packages.${system}.${tool}.version or null;
          from =
            if builtins.elem tool tagged then
              "the set's lock pins ${tool} at ${toString tag}"
            else
              "packages.${system}.${tool} is ${toString version}";
        in
        t.expect (
          !(builtins.elem tool tagged) || tag != null
        ) "the set's lock pins ${tool} at no release tag"
        ++ t.expect (
          given.version == version
        ) "lib.versions.${system}.${tool}.version is ${toString given.version}, and ${from}"
        ++
          t.expect (given.minimum == minimum.${tool} or null)
            "lib.versions.${system}.${tool}.minimum is ${toString given.minimum}, and nix/minimum-versions.nix names ${
              toString (minimum.${tool} or null)
            }"
      ) (lib.intersectLists tools (builtins.attrNames versions))
    );

  "A tool's package names no version but its pin's" =
    each (
      system: _:
      lib.concatMap (
        tool:
        pinHeld {
          inherit tool;
          tag = pinnedTag lock tool;
          package = outputs.packages.${system}.${tool}.version or null;
        }
      ) tagged
    )
    ++
      one
        (pinHeld {
          tool = "flume";
          tag = "v0.52.0";
          package = "0.51.0";
        })
        [
          "flume"
          "0.51.0"
          "0.52.0"
        ]
        "flume pinned at v0.52.0 with a package of 0.51.0"
    ++ t.expect (
      pinHeld {
        tool = "flume";
        tag = "v0.52.0";
        package = null;
      } == [ ]
    ) "flume pinned at v0.52.0 with a package of no version fails";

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

  "The tree's minimum versions" = each (_: versions: minimumHeld (minimumOf versions));

  "A minimum version newer than the set's" =
    one
      (minimumHeld {
        names = [ "flume" ];
        versions.flume = "0.38.3";
        minimum.flume = "0.39.0";
      })
      [
        "flume"
        "0.39.0"
        "0.38.3"
      ]
      "flume at 0.38.3 with the minimum version 0.39.0";

  "A tool with no minimum version" = one (minimumHeld {
    names = [
      "flume"
      "sluice"
    ];
    versions = {
      flume = "0.38.3";
      sluice = "0.115.3";
    };
    minimum.flume = "0.38.3";
  }) [ "sluice" ] "minimum versions that name no sluice";

  "A minimum version of a tool the set does not hold" = one (minimumHeld {
    names = [ "flume" ];
    versions.flume = "0.38.3";
    minimum = {
      flume = "0.38.3";
      crew = "0.68.1";
    };
  }) [ "crew" ] "minimum versions that name crew";

  "What is not a version" =
    one
      (minimumHeld {
        names = [ "sluice" ];
        versions.sluice = "0.116.8";
        minimum.sluice = "latest";
      })
      [
        "sluice"
        "latest"
      ]
      "sluice at 0.116.8 with the minimum version latest";

  "The tree's versions on every system" = systemsHeld outputs.lib.versions;

  "A version that differs between systems" =
    one
      (systemsHeld {
        aarch64-darwin.ghostty = {
          version = "1.4.0";
          minimum = "1.3.1";
        };
        x86_64-linux.ghostty = {
          version = "1.3.1";
          minimum = "1.3.1";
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

  "versions.json gives each system's versions" =
    t.expect (
      builtins.attrNames versionsJson == tools
    ) "lib.versionsJson names ${toString (builtins.attrNames versionsJson)}, not ${toString tools}"
    ++ each (
      system: versions:
      lib.concatMap (
        tool:
        let
          given = versionsJson.${tool} or null;
          wanted = {
            inherit (versions.${tool}) minimum version;
          };
        in
        t.expect (given == wanted)
          "lib.versionsJson gives ${tool} ${builtins.toJSON given}, and lib.versions.${system} gives ${builtins.toJSON wanted}"
      ) (builtins.attrNames versions)
    );

  "versions.json names no version of the set" =
    let
      others = builtins.filter (
        name:
        builtins.elem name [
          "boomdrive"
          "default"
          "set"
        ]
      ) (builtins.attrNames versionsJson);
    in
    t.expect (others == [ ]) "lib.versionsJson names ${toString others}"
    ++ lib.concatMap (
      tool:
      let
        given = versionsJson.${tool};
      in
      t.expect (
        builtins.isAttrs given
        &&
          builtins.attrNames given == [
            "minimum"
            "version"
          ]
        && builtins.isString given.minimum
        && builtins.isString given.version
      ) "lib.versionsJson gives ${tool} ${builtins.toJSON given}, not a string minimum and version alone"
    ) (builtins.attrNames versionsJson);

  "versions.json of two systems that give two versions" =
    refused
      {
        aarch64-darwin.ghostty = {
          version = "1.4.0";
          minimum = "1.3.1";
        };
        x86_64-linux.ghostty = {
          version = "1.3.1";
          minimum = "1.3.1";
        };
      }
      [
        "ghostty"
        "aarch64-darwin"
        "1.4.0"
        "x86_64-linux"
        "1.3.1"
      ]
      "ghostty at 1.4.0 on aarch64-darwin and 1.3.1 on x86_64-linux";

  "versions.json of a tool with no version" =
    refused
      {
        aarch64-darwin.rex = {
          version = "0.1.0-preview.14";
          minimum = "0.1.0-preview.14";
        };
        aarch64-linux.rex = {
          version = null;
          minimum = "0.1.0-preview.14";
        };
        x86_64-linux.rex = {
          version = "0.1.0-preview.14";
          minimum = "0.1.0-preview.14";
        };
      }
      [
        "rex"
        "aarch64-linux"
      ]
      "rex with no version on aarch64-linux";

  "versions.json of versions that agree" =
    let
      agreed = {
        flume = {
          version = "0.52.0";
          minimum = "0.48.0";
        };
        rex = {
          version = "0.1.0-preview.14";
          minimum = "0.1.0-preview.14";
        };
      };
      made = versionsJsonOf (lib.genAttrs t.systems (_: agreed));
    in
    t.expect (made.findings == [ ]) "versions that agree give ${builtins.toJSON made.findings}"
    ++ t.expect (
      made.text != null && builtins.fromJSON made.text == agreed
    ) "versions that agree give the text ${builtins.toJSON made.text}";
}
