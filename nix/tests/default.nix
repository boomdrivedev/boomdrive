# The nix project's cases, which nix/check.sh evaluates against no store:
# `typecheck` and `test`, one for each task, and `trees`, the type check's
# lines for nix/store-trees.sh, read the flake's inputs from
# BOOMDRIVE_FLAKE_INPUTS, the devenv shell's JSON of their store paths.
# Each case is a list of what fails, empty where it holds, so one failing
# case never stops the rest. A check's result is one line for each
# failure, `nix: <case>: <what>`.
let
  t = import ./lib.nix { paths = builtins.fromJSON (builtins.getEnv "BOOMDRIVE_FLAKE_INPUTS"); };
  inherit (t.lib)
    concatLists
    concatStringsSep
    filterAttrs
    foldl'
    mapAttrsToList
    ;

  lines =
    cases:
    concatStringsSep "\n" (
      concatLists (mapAttrsToList (case: map (what: "nix: ${case}: ${what}")) cases)
    );

  # The test's files, each with its cases. The test merges them into one
  # set, where a name two files give keeps only the later file's case, so
  # `Each case is named once` names each such case and its files.
  files =
    map
      (name: {
        inherit name;
        cases = import (./. + "/${name}.nix") t;
      })
      [
        "outputs"
        "packages"
        "timber"
        "boom"
        "versions"
        "store-versions"
        "millpond"
        "headwater"
        "flume-host"
        "plugins"
        "darwin"
        "nixos"
        "tools"
        "cache"
        "workflow"
        "apps"
        "way-in"
        "claude-code"
        "sessions"
        "collector"
        "drive-variables"
        "caches"
        "interval"
        "boot"
      ];
  filesOf = builtins.groupBy (named: named.case) (
    concatLists (
      map (
        file:
        map (case: {
          inherit case;
          inherit (file) name;
        }) (builtins.attrNames file.cases)
      ) files
    )
  );
  twice = filterAttrs (_: named: builtins.length named > 1) filesOf;
in
{
  typecheck = lines (import ./typecheck.nix t);

  # One line for each store version that nix/stores.nix offers, for
  # nix/store-trees.sh, which nix/check.sh typecheck runs on them: the tool,
  # the version, the folder's name and its path in the source of the set's
  # tool, and the recorded tree. A record of a tool the set does not hold
  # is typecheck's to name.
  trees = concatStringsSep "\n" (
    concatLists (
      mapAttrsToList (
        tool: record:
        mapAttrsToList (
          version: tree:
          let
            name = "${record.schema}/v${version}";
          in
          "${tool} ${version} ${name} ${t.inputs.${tool}}/${name} ${tree}"
        ) record.offers
      ) (filterAttrs (tool: _: t.inputs ? ${tool}) (import ../stores.nix))
    )
  );
  test = lines (
    foldl' (cases: file: cases // file.cases) { } files
    // {
      "Each case is named once" = mapAttrsToList (
        case: named:
        "${case} is a case of ${concatStringsSep " and " (map (file: "${file.name}.nix") named)}"
      ) twice;
    }
  );
}
