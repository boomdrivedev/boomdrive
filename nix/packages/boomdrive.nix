# The runner, built from this tree as sluice's flake builds sluice: Rust
# at the version .prototools names, from rust-overlay; the crates by
# Cargo.lock's own checksums, and its git crates by the hashes
# git-crates.nix holds beside their revisions. Its source is Cargo.toml,
# Cargo.lock and crates/ alone, so no other file of the tree changes its
# path. Each of the three is copied on its own, so evaluating the source
# never lists the tree's root: a task beside the evaluation may make an
# entry there and take it away, as cargo makes target/ by a folder of its
# own beside it that it renames. The gate runs its tests, so the build
# runs none.
{
  lib,
  makeRustPlatform,
  rust-bin,
  runCommandLocal,
  platforms,
}:
let
  rust = rust-bin.stable.${(builtins.fromTOML (builtins.readFile ../../.prototools)).rust}.minimal;
  rustPlatform = makeRustPlatform {
    cargo = rust;
    rustc = rust;
  };
  paths = [
    ../../Cargo.toml
    ../../Cargo.lock
    ../../crates
  ];
in
rustPlatform.buildRustPackage {
  pname = "boomdrive";
  inherit ((builtins.fromTOML (builtins.readFile ../../Cargo.toml)).workspace.package) version;
  src = runCommandLocal "boomdrive-source" { passthru = { inherit paths; }; } (
    ''
      mkdir "$out"
    ''
    + lib.concatMapStrings (path: ''
      cp -R ${path} "$out/${baseNameOf path}"
    '') paths
  );
  cargoLock = {
    lockFile = ../../Cargo.lock;
    outputHashes = lib.mapAttrs (_: crate: crate.hash) (import ./git-crates.nix);
  };
  cargoBuildFlags = [
    "-p"
    "boomdrive"
  ];
  doCheck = false;
  meta = {
    description = "The runner on each host of the Boomdrive family";
    homepage = "https://github.com/boomdrivedev/boomdrive";
    mainProgram = "boomdrive";
    license = with lib.licenses; [
      asl20
      mit
    ];
    inherit platforms;
  };
}
