# The runner, built from this tree as sluice's flake builds sluice: Rust
# at the version .prototools names, from rust-overlay; the crates by
# Cargo.lock's own checksums, and its git crates by the hashes
# git-crates.nix holds beside their revisions. Its cargo source is
# Cargo.toml, Cargo.lock and crates/ alone. Each of the three is copied on
# its own, so evaluating the source never lists the tree's root: a task
# beside the evaluation may make an entry there and take it away, as
# cargo makes target/ by a folder of its own beside it that it renames.
# The gate runs its tests, so the build runs none. It names no version,
# since no file of the tree carries one
# (no-file-of-a-tree-carries-a-version), and gives its build
# BOOMDRIVE_REVISION, the root tree of the flake's whole tracked source,
# `source`, which git computes in the derivation `boomdrive-tree`, and
# which the binary names with its build in place of a version. The build
# takes no commit, dirty revision or date, so two commits that hold one
# tree give one runner, and a change to any tracked file gives another
# (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree).
{
  lib,
  makeRustPlatform,
  rust-bin,
  runCommandLocal,
  gitMinimal,
  platforms,
  source,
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
  # git's id of the root tree of the flake's whole source, its tracked
  # files alone, so `--force` adds each, also one that .gitignore names.
  # git's directory, home and configuration are the build's own scratch,
  # so git writes nothing into the source and reads no configuration of
  # the builder's.
  tree =
    runCommandLocal "boomdrive-tree"
      {
        nativeBuildInputs = [ gitMinimal ];
        inherit source;
      }
      ''
        export HOME="$TMPDIR" GIT_CONFIG_NOSYSTEM=1 GIT_DIR="$TMPDIR/git" GIT_WORK_TREE="$source"
        git init --quiet
        git add --all --force
        git write-tree > "$out"
      '';
in
rustPlatform.buildRustPackage {
  name = "boomdrive";
  src = runCommandLocal "boomdrive-source" { passthru = { inherit paths; }; } (
    ''
      mkdir "$out"
    ''
    + lib.concatMapStrings (path: ''
      cp -R ${path} "$out/${baseNameOf path}"
    '') paths
  );
  preBuild = ''export BOOMDRIVE_REVISION="$(cat ${tree})"'';
  passthru = { inherit tree; };
  cargoLock = {
    lockFile = ../../Cargo.lock;
    outputHashes = lib.mapAttrs (_: crate: crate.hash) (import ./git-crates.nix);
  };
  # bindgen's hook gives the build script of libsqlite3-sys nixpkgs'
  # libclang and its C headers (LIBCLANG_PATH, BINDGEN_EXTRA_CLANG_ARGS),
  # on every system, as flume's package takes it. LiveStore's crates, which
  # weir-resident brings in, turn on rusqlite's `session` feature, which
  # turns on libsqlite3-sys's `buildtime_bindgen`, so bindgen runs at each
  # build. In the sandbox on Linux it finds no libclang without the hook;
  # on macOS it would take the host's own, from the Command Line Tools,
  # which a Mac without them does not have.
  nativeBuildInputs = [ rustPlatform.bindgenHook ];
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
