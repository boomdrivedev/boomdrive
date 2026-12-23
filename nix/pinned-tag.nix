# The version tag a lock pins one of its root's inputs at:
# `pinnedTag lock input`, where `lock` is a flake.lock's path and `input`
# the name of one of its root's inputs, gives the node's `original.ref`
# where that ref is a version tag, `v<major>.<minor>.<patch>`, or a beta's
# with its prerelease, `v<major>.<minor>.<patch>-<pre>`, as `v0.3.1-pre.4`,
# and null where the lock pins the input by a branch, a revision or any
# other ref, or where the input follows another. A name that is no input
# of the root fails, naming it. A flake knows its revision and never its tag, so the flake
# that pins the set gives the set's modules the set's tag with it, as
# `services.boomdrive.version = boomdrive.lib.pinnedTag ./flake.lock
# "boomdrive";`, and the set reads its own tools' tags with it, so no
# flake types a tag or reads its lock its own way
# (the-set-gives-flume-its-versions-in-host-set).
lock: input:
let
  parsed = builtins.fromJSON (builtins.readFile lock);
  inputs = parsed.nodes.${parsed.root}.inputs or { };
  node = inputs.${input};
  ref = parsed.nodes.${node}.original.ref or null;
in
if !(inputs ? ${input}) then
  throw "pinnedTag: ${toString lock} has no input ${input} at its root; its inputs are ${builtins.concatStringsSep ", " (builtins.attrNames inputs)}"
else if !(builtins.isString node) then
  null
else if
  builtins.isString ref && builtins.match "v[0-9]+\\.[0-9]+\\.[0-9]+(-[0-9A-Za-z.-]+)?" ref != null
then
  ref
else
  null
