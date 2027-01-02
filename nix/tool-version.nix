# What the set knows of a tool's version, for one system:
# `toolVersion { lib, lock, inputs } system tool`, where `lock` is the
# path of the set's own flake.lock and `inputs` the inputs that the flake
# was called with. The set takes a tool from its input, `<tool>`, and the
# command line of sluice and of timber from a second one, `<tool>-<system>`.
# A flake that pins the set, or `--override-input`, can point either at
# another tag, and the set's lock goes on naming the old one. Nix gives an
# input's hash and never its address or its tag, so the set compares each
# hash with its lock's, and names no version where one differs: a wrong
# number is worse than none
# (a-figure-a-tool-cannot-measure-is-absent-with-its-reason).
#
# It answers `moved`, the tool's inputs that hold another file than the
# lock's, or that give no hash; `says`, the line that names them, or null
# where there are none; and `version`, without the `v`: null with the
# warning `says` where an input moved, else the version in the address of
# the tool's file (file-version.nix), else the tag of its input
# (pinned-tag.nix), else null with no warning, for a tool that the lock
# pins at no tag or that is no input.
{
  lib,
  lock,
  inputs,
}:
let
  parsed = lib.importJSON lock;
  roots = parsed.nodes.${parsed.root}.inputs;
  isMoved = input: (inputs.${input}.narHash or null) != parsed.nodes.${roots.${input}}.locked.narHash;
in
system: tool:
let
  file = "${tool}-${system}";
  moved = lib.filter isMoved (
    lib.filter (input: roots ? ${input}) [
      tool
      file
    ]
  );
  says =
    if moved == [ ] then
      null
    else
      "boomdrive: the input ${lib.concatStringsSep " and the input " moved} ${
        if builtins.length moved == 1 then "holds" else "hold"
      } another file than the set's lock names, so the set names no version of ${tool} on ${system}";
  tag = if roots ? ${tool} then import ./pinned-tag.nix lock tool else null;
in
{
  inherit moved says;
  version =
    if says != null then
      lib.warn says null
    else if roots ? ${file} then
      import ./file-version.nix parsed file
    else if tag != null then
      lib.removePrefix "v" tag
    else
      null;
}
