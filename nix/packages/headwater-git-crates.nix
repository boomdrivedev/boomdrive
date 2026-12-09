# headwater's git crates at the set's tag of headwater: each git package of
# its Cargo.lock, by `<name>-<version>`, to the revision its hash was
# taken at and the hash of fetchgit's tree there, as git-crates.nix holds
# the runner's. headwater's own flake fetches them at evaluation, which the
# gate's evaluation against no store cannot, so the set fetches them by
# these hashes (with-git-crates.nix). A revision moves with its hash and
# headwater's tag, in one change: nix:test fails where an entry's revision
# is not headwater's Cargo.lock's.
let
  weir = {
    rev = "c499c74a8872789112da6b334ca6120864bb72e2";
    hash = "sha256-NBJh1j8kloYFHOl1SEQ/tLCweeCvKH+hAngT0efZSOI=";
  };
in
{
  "weir-bounded-0.0.0" = weir;
  "weir-cadence-0.0.0" = weir;
  "weir-capture-0.0.0" = weir;
  "weir-delivery-0.0.0" = weir;
  "weir-engine-0.0.0" = weir;
  "weir-kinds-0.0.0" = weir;
  "weir-pack-0.0.0" = weir;
  "weir-policy-0.0.0" = weir;
}
