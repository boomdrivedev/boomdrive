# millpond's git crates at the set's tag of millpond: each git package of
# its Cargo.lock, by `<name>-<version>`, to the revision its hash was
# taken at and the hash of fetchgit's tree there, as git-crates.nix holds
# the runner's. millpond's own flake fetches them at evaluation, which the
# gate's evaluation against no store cannot, so the set fetches them by
# these hashes (with-git-crates.nix). A revision moves with its hash and
# millpond's tag, in one change: nix:test fails where an entry's revision
# is not millpond's Cargo.lock's.
let
  weir = {
    rev = "d9d6029e01f858e326396da167ea8517b31f0780";
    hash = "sha256-lD6OcRLrqcoSSeFq+cg3h/TFBjoGx/T6wSWpLh1uGmA=";
  };
  livestore = {
    rev = "fc59ceea48433714d97ba23bd27273d40aac11a2";
    hash = "sha256-xty8D/x79vKqFaaip14B9lIQFM25SILwKBTH+XaM90k=";
  };
in
{
  "livestore-0.0.0" = livestore;
  "livestore-core-0.0.0" = livestore;
  "livestore-macros-0.0.0" = livestore;
  "livestore-schema-0.0.0" = livestore;
  "livestore-sqlite-0.0.0" = livestore;
  "livestore-sync-0.0.0" = livestore;
  "livestore-sync-cf-0.0.0" = livestore;
  "weir-attach-0.0.0" = weir;
  "weir-bounded-0.0.0" = weir;
  "weir-branch-0.0.0" = weir;
  "weir-cadence-0.0.0" = weir;
  "weir-capture-0.0.0" = weir;
  "weir-delivery-0.0.0" = weir;
  "weir-drive-id-0.0.0" = weir;
  "weir-engine-0.0.0" = weir;
  "weir-instance-0.0.0" = weir;
  "weir-kinds-0.0.0" = weir;
  "weir-pack-0.0.0" = weir;
  "weir-policy-0.0.0" = weir;
  "weir-resident-0.0.0" = weir;
  "weir-schema-0.0.0" = weir;
  "weir-sign-0.0.0" = weir;
  "weir-signals-0.0.0" = weir;
}
