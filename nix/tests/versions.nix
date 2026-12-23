# The cases on each tool's version and range
# (each-release-names-each-tools-version-range): the flake's lib.versions
# of each system against the tags the set's lock pins, the set's packages
# and nix/tool-requirements.nix. A tool's version is its pin's tag, never
# what its package names (the-set-gives-flume-its-versions-in-host-set).
# No case reads a range: boomdrive-versions reads each with the semver
# crate, which nix/check.sh runs over the tree's lib.versionsJson.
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
  # marketplace. A tool that joins the set joins this list, the ranges and
  # nix/tests/typecheck.nix's set in one change.
  tools = [
    "boom"
    "flume"
    "ghostty"
    "headwater"
    "herdr"
    "millpond"
    "rex"
    "rollway"
    "secretspec"
    "sluice"
    "timber"
    "worktrunk"
  ];
  requirements = import ../tool-requirements.nix;

  # The tools the set's lock pins at a release tag, whose version is that
  # tag's; the others' is their package's: Rex's archive, which the lock
  # pins by no tag, and Ghostty and SecretSpec, of nixpkgs.
  tagged = [
    "boom"
    "flume"
    "headwater"
    "herdr"
    "millpond"
    "rollway"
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

  # The ranges against the set: `names` the set's tools and `requirements`
  # each tool's range. One failure for a tool of the set with no range, a
  # range of a name the set does not hold, and a range that is no string,
  # each naming the tool and what it found. Whether the semver crate reads
  # a range, and whether it holds the set's version, is
  # boomdrive-versions' to say.
  rangesHeld =
    { names, requirements }:
    lib.concatMap (
      tool: t.expect (requirements ? ${tool}) "${tool} is a tool of the set, and has no range"
    ) names
    ++ lib.concatMap (
      tool:
      let
        given = requirements.${tool};
      in
      if !(builtins.elem tool names) then
        [ "the ranges name ${tool}, which the set does not hold" ]
      else
        t.expect (builtins.isString given) "${tool}'s range ${builtins.toJSON given} is no string"
    ) (builtins.attrNames requirements);

  # One system's lib.versions as the check of the ranges reads it.
  rangesOf = versions: {
    names = tools;
    requirements = builtins.mapAttrs (_: given: given.requires) versions;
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
          t.expect (given.requires == requirements.${tool} or null)
            "lib.versions.${system}.${tool}.requires is ${toString given.requires}, and nix/tool-requirements.nix names ${
              toString (requirements.${tool} or null)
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

  "The tree's ranges" = each (_: versions: rangesHeld (rangesOf versions));

  "A tool with no range" = one (rangesHeld {
    names = [
      "flume"
      "sluice"
    ];
    requirements.flume = ">=0.48.0, <0.53.0";
  }) [ "sluice" ] "ranges that name no sluice";

  "A range of a tool the set does not hold" = one (rangesHeld {
    names = [ "flume" ];
    requirements = {
      flume = ">=0.48.0, <0.53.0";
      crew = ">=0.68.1";
    };
  }) [ "crew" ] "ranges that name crew";

  "A range that is no string" = one (rangesHeld {
    names = [ "sluice" ];
    requirements.sluice = [ ">=0.115.3" ];
  }) [ "sluice" ] "sluice with a list for its range";

  "The tree's versions on every system" = systemsHeld outputs.lib.versions;

  "A version that differs between systems" =
    one
      (systemsHeld {
        aarch64-darwin.ghostty = {
          version = "1.4.0";
          requires = ">=1.3.1, <2.0.0";
        };
        x86_64-linux.ghostty = {
          version = "1.3.1";
          requires = ">=1.3.1, <2.0.0";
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
            inherit (versions.${tool}) requires version;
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
            "requires"
            "version"
          ]
        && builtins.isString given.requires
        && builtins.isString given.version
      ) "lib.versionsJson gives ${tool} ${builtins.toJSON given}, not a string requires and version alone"
    ) (builtins.attrNames versionsJson);

  "versions.json of two systems that give two versions" =
    refused
      {
        aarch64-darwin.ghostty = {
          version = "1.4.0";
          requires = ">=1.3.1, <2.0.0";
        };
        x86_64-linux.ghostty = {
          version = "1.3.1";
          requires = ">=1.3.1, <2.0.0";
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
          requires = ">=0.1.0-preview.14, <0.2.0";
        };
        aarch64-linux.rex = {
          version = null;
          requires = ">=0.1.0-preview.14, <0.2.0";
        };
        x86_64-linux.rex = {
          version = "0.1.0-preview.14";
          requires = ">=0.1.0-preview.14, <0.2.0";
        };
      }
      [
        "rex"
        "aarch64-linux"
      ]
      "rex with no version on aarch64-linux";

  "versions.json of a tool with no range" =
    refused
      {
        aarch64-darwin.sluice = {
          version = "0.126.0";
          requires = ">=0.115.3, <0.127.0";
        };
        aarch64-linux.sluice = {
          version = "0.126.0";
          requires = ">=0.115.3, <0.127.0";
        };
        x86_64-linux.sluice = {
          version = "0.126.0";
          requires = null;
        };
      }
      [
        "sluice"
        "x86_64-linux"
      ]
      "sluice with no range on x86_64-linux";

  "versions.json of versions that agree" =
    let
      agreed = {
        flume = {
          version = "0.52.0";
          requires = ">=0.48.0, <0.53.0";
        };
        rex = {
          version = "0.1.0-preview.14";
          requires = ">=0.1.0-preview.14, <0.2.0";
        };
      };
      made = versionsJsonOf (lib.genAttrs t.systems (_: agreed));
    in
    t.expect (made.findings == [ ]) "versions that agree give ${builtins.toJSON made.findings}"
    ++ t.expect (
      made.text != null && builtins.fromJSON made.text == agreed
    ) "versions that agree give the text ${builtins.toJSON made.text}";
}
