# The text of each release's versions.json, from the flake's lib.versions
# of every system: each tool of the set to its `version` and its
# `requires`, the range of its versions the set runs with, made only where
# each tool has both on every system and every system gives it the same,
# so a release lists the versions the set was checked against on each
# (each-release-names-each-tools-version-range;
# each-release-carries-install-sh-and-versions-json-as-the-flakes-outputs).
# It answers `findings`, one line for each tool with no version or no range
# on a system, naming the tool and the system, and one for each tool to
# which two systems give different versions or ranges, naming the tool and
# what each system gives it; and `text`, one line of JSON whose
# keys builtins.toJSON sorts, or null where any finding stands. The text
# names no version of the set and no runner, since the release's own version
# is the runner's (no-file-of-a-tree-carries-a-version). flake.nix's
# lib.versionsJson gives the text, or fails with the findings.
{
  lib,
  versions,
}:
let
  systems = builtins.attrNames versions;
  tools = lib.unique (
    lib.sort lib.lessThan (lib.concatMap (system: builtins.attrNames versions.${system}) systems)
  );
  given = tool: system: {
    version = versions.${system}.${tool}.version or null;
    requires = versions.${system}.${tool}.requires or null;
  };

  # A tool with no version or no range on a system.
  missing =
    tool:
    lib.concatMap (
      system:
      let
        pair = given tool system;
      in
      lib.optional (pair.version == null) "${tool} has no version on ${system}"
      ++ lib.optional (pair.requires == null) "${tool} has no range on ${system}"
    ) systems;

  # A tool to which the systems that give it a version and a range give two
  # pairs. A system with a null is the finding of `missing`, never this
  # one's.
  differs =
    tool:
    let
      complete = builtins.filter (
        system:
        let
          pair = given tool system;
        in
        pair.version != null && pair.requires != null
      ) systems;
      pairs = map (system: given tool system) complete;
      shown =
        system:
        let
          pair = given tool system;
        in
        "${pair.version} with the range ${pair.requires} on ${system}";
    in
    lib.optional (
      builtins.length (lib.unique pairs) > 1
    ) "${tool} differs between systems: ${lib.concatStringsSep ", " (map shown complete)}";

  findings = lib.concatMap (tool: missing tool ++ differs tool) tools;
in
{
  inherit findings;
  text =
    if findings == [ ] then
      builtins.toJSON (lib.genAttrs tools (tool: given tool (builtins.head systems)))
    else
      null;
}
