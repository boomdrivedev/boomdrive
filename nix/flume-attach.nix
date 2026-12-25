# The set's Flume's own write of an account's host.toml, for the runner's
# test that each tool of the set reads it
# (crates/boomdrive/tests/host_toml.rs): nix/flume-attach.rs, built as a
# binary of Flume's crate from Flume's flake's own package `flume`, of the
# set's Flume's source, toolchain and crates, as the boot's stand-in is
# (nix/boot-stand-in.nix). It is given to the devenv shell alone and is no
# package of the flake, so no host installs it
# (the-flakes-set-is-each-tool-at-a-release-tag). It is built unoptimised,
# since a test runs it once.
{ flume }:
flume.overrideAttrs (old: {
  name = "flume-attach";
  pname = "flume-attach";
  postPatch = (old.postPatch or "") + ''
    mkdir -p crates/flume/src/bin
    cp ${./flume-attach.rs} crates/flume/src/bin/flume-attach.rs
  '';
  cargoBuildType = "debug";
  cargoBuildFlags = [
    "-p"
    "flume"
    "--bin"
    "flume-attach"
  ];
  meta = old.meta // {
    mainProgram = "flume-attach";
  };
})
