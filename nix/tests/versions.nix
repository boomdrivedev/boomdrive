# The family-packages spec's cases on each tool's version and least version
# (design Decision 5 of the change a-set-release-names-each-tools-version;
# each-release-names-each-tools-least-version): the flake's lib.versions of
# each system against the set's packages and nix/least-versions.nix. Each
# case reads the packages' versions and builds nothing.
t:
let
  inherit (t) lib outputs;

  # The tools of the set whose versions a release's notes name: every
  # package of the set but the runner, its plugins, its launcher and its
  # marketplace. A tool that joins the set joins this list, the least
  # versions and nix/tests/typecheck.nix's set in one change.
  tools = [
    "boom"
    "crew"
    "flume"
    "ghostty"
    "herdr"
    "millpond"
    "pendingyou"
    "plannotator"
    "plannotator-tui"
    "portless"
    "rex"
    "sluice"
    "timber"
    "worktrunk"
  ];
  least = import ../least-versions.nix;

  # A check's failures over each system's versions.
  each = check: lib.concatMap (system: check system outputs.lib.versions.${system}) t.systems;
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
}
