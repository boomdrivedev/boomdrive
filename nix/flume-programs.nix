# Programs of this tree's tests over the set's Flume's own code, each a
# binary of Flume's crate, built from Flume's flake's own package `flume`,
# of the set's Flume's source, toolchain and crates, as the boot's stand-in
# is (nix/boot-stand-in.nix):
#
#   flume-attach      Flume's own write of an account's host.toml, for the
#                     runner's test that each tool of the set reads it
#                     (crates/boomdrive/tests/host_toml.rs)
#   flume-reads-boom  Flume's own reader of Boom's answers, for the test
#                     that it reads what the set's Boom prints
#                     (crates/boomdrive-answers/tests/set.rs)
#
# One derivation builds both, so Flume's crate compiles once. It is given to
# the devenv shell alone and is no package of the flake, so no host installs
# it (the-flakes-set-is-each-tool-at-a-release-tag). It is built unoptimised,
# since a test runs each a few times.
{ flume }:
flume.overrideAttrs (old: {
  name = "flume-programs";
  pname = "flume-programs";
  postPatch = (old.postPatch or "") + ''
    mkdir -p crates/flume/src/bin
    cp ${./flume-attach.rs} crates/flume/src/bin/flume-attach.rs
    cp ${./flume-reads-boom.rs} crates/flume/src/bin/flume-reads-boom.rs
  '';
  cargoBuildType = "debug";
  cargoBuildFlags = [
    "-p"
    "flume"
    "--bin"
    "flume-attach"
    "--bin"
    "flume-reads-boom"
  ];
  meta = removeAttrs old.meta [ "mainProgram" ];
})
