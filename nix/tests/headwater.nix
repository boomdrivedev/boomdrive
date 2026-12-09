# The cases on headwater in the set: the set gives headwater through its
# own flake at its release tag, its git crates fetched by the hashes
# nix/packages/headwater-git-crates.nix holds, each at the revision
# headwater's Cargo.lock names at that tag
# (the-flakes-set-is-each-tool-at-a-release-tag). Each case reads the
# packages' versions and paths and builds nothing.
t:
let
  inherit (t) inputs lib outputs;

  each = check: lib.concatMap (system: check system outputs.packages.${system}) t.systems;
  gitCrates = import ./git-crates.nix { inherit lib; };

  # headwater's git crates against its Cargo.lock at the set's tag: one
  # failure for each crate whose hash is not of the revision the lock
  # names, naming the crate and both revisions.
  hashes = "nix/packages/headwater-git-crates.nix";
  held = import ../packages/headwater-git-crates.nix;
  cargoLock = builtins.fromTOML (builtins.readFile "${inputs.headwater}/Cargo.lock");
  cratesHeld = gitCrates hashes cargoLock;
in
{
  # headwater's own flake's package, its git crates fetched by the hashes
  # nix/packages/headwater-git-crates.nix holds, each at the revision
  # headwater's Cargo.lock names at the set's tag.
  "headwater through its own flake" =
    each (
      system: packages:
      let
        inherit (packages) headwater;
        own = inputs.headwater.packages.${system}.headwater;
        version = t.lockedVersion "headwater";
      in
      t.expect (
        headwater.pname == own.pname && toString headwater.src == toString own.src
      ) "packages.${system}.headwater is not built from headwater's flake's package"
      ++ t.expect (
        headwater.version == version
      ) "packages.${system}.headwater says ${headwater.version}, not its tag's ${version}"
    )
    ++ cratesHeld held;

  "A git crate held at another revision" =
    let
      moved = "1111111111111111111111111111111111111111";
      found = cratesHeld (
        held
        // {
          "weir-capture-0.0.0" = held."weir-capture-0.0.0" // {
            rev = moved;
          };
        }
      );
    in
    t.expect (
      builtins.length found == 1 && lib.hasInfix "weir-capture" (builtins.head found)
    ) "a hash of weir-capture held at ${moved} gives ${builtins.toJSON found}";
}
