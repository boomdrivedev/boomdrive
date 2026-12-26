# The version of a tool's release that a lock takes one of the tool's files
# from: `fileVersion lock input`, where `lock` is a flake.lock's parsed
# text, as inputs.nix takes it, and `input` the name of one of its root's
# inputs, reads the address the lock holds for the input,
# `https://github.com/<owner>/<repo>/releases/download/v<version>/<file>`,
# and gives its version without the `v`, a beta's with its prerelease. It
# reads the lock alone, so it downloads no file. An address of any other
# form, and a name that is no input of the root, fail, naming the input. A
# file's address holds its version, so no package types it
# (the-flakes-set-is-each-tool-at-a-release-tag). pinned-tag.nix reads the
# tag of an input that the lock pins by a ref.
lock: input:
let
  node = lock.nodes.${lock.root}.inputs.${input} or null;
  address = if builtins.isString node then lock.nodes.${node}.original.url or "" else "";
  named = builtins.match "https://github\\.com/[^/]+/[^/]+/releases/download/v([0-9]+\\.[0-9]+\\.[0-9]+(-[0-9A-Za-z.-]+)?)/[^/]+" address;
in
if named == null then
  throw "fileVersion: the lock takes the input ${input} from \"${address}\", which is no file of a GitHub release at a version tag"
else
  builtins.head named
