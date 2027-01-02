# The nix project's cases, which nix/check.sh evaluates against no store:
# `typecheck` and `test`, one for each task, read the flake's inputs from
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
        "tool-version"
        "pinned-tag"
        "millpond"
        "headwater"
        "rollway"
        "flume-host"
        "servers"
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
        "secretspec"
        "agent-users"
        "set-versions"
        "caches"
        "checks-reach"
        "interval"
        "boot"
        "channels"
        "publish"
        "set-lists"
        "user-part"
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
  test = lines (
    foldl' (cases: file: cases // file.cases) { } files
    // {
      "Each case is named once" = mapAttrsToList (
        case: named:
        "${case} is a case of ${concatStringsSep " and " (map (file: "${file.name}.nix") named)}"
      ) twice;
    }
  );

  # The text of the tree's versions.json, which nix/check.sh's test gives
  # boomdrive-versions to read each range with the semver crate
  # (each-release-names-each-tools-version-range); empty where
  # lib.versionsJson fails, whose findings versions.nix's cases name.
  versionsJson =
    let
      made = import ../versions-json.nix {
        inherit (t) lib;
        inherit (t.outputs.lib) versions;
      };
    in
    if made.text == null then "" else made.text;
}
