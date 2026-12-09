# A tool of the set as the set gives it: the tool's own flake's package at
# the set's tag, unchanged but for how its git crates are fetched: by the
# hashes `crates` holds, `<name>-<version>` to its revision and hash, over
# the Cargo.lock of the tool's source at that tag, where the tool's flake
# fetches them at evaluation, which the gate's evaluation against no store
# cannot (the-flakes-set-is-each-tool-at-a-release-tag). millpond's and
# headwater's are made by it, each with its own hashes file.
{
  lib,
  rustPlatform,
  package,
  src,
  crates,
}:
package.overrideAttrs (_: {
  cargoDeps = rustPlatform.importCargoLock {
    lockFile = "${src}/Cargo.lock";
    outputHashes = lib.mapAttrs (_: crate: crate.hash) crates;
  };
})
