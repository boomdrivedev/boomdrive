# The runner's git crates: each git package of Cargo.lock, by
# `<name>-<version>`, to the revision its hash was taken at and the hash
# of fetchgit's tree there, which the runner's package fetches it by. A
# revision moves with its hash, in one change: nix:test fails where an
# entry's revision is not Cargo.lock's. A hash is taken by building
# `fetchgit { url; rev; sha256 = lib.fakeHash; }` and reading the hash nix
# got.
{
  "livestore-0.0.0" = {
    rev = "fc59ceea48433714d97ba23bd27273d40aac11a2";
    hash = "sha256-xty8D/x79vKqFaaip14B9lIQFM25SILwKBTH+XaM90k=";
  };
  "livestore-core-0.0.0" = {
    rev = "fc59ceea48433714d97ba23bd27273d40aac11a2";
    hash = "sha256-xty8D/x79vKqFaaip14B9lIQFM25SILwKBTH+XaM90k=";
  };
  "livestore-macros-0.0.0" = {
    rev = "fc59ceea48433714d97ba23bd27273d40aac11a2";
    hash = "sha256-xty8D/x79vKqFaaip14B9lIQFM25SILwKBTH+XaM90k=";
  };
  "livestore-schema-0.0.0" = {
    rev = "fc59ceea48433714d97ba23bd27273d40aac11a2";
    hash = "sha256-xty8D/x79vKqFaaip14B9lIQFM25SILwKBTH+XaM90k=";
  };
  "livestore-sqlite-0.0.0" = {
    rev = "fc59ceea48433714d97ba23bd27273d40aac11a2";
    hash = "sha256-xty8D/x79vKqFaaip14B9lIQFM25SILwKBTH+XaM90k=";
  };
  "livestore-sync-0.0.0" = {
    rev = "fc59ceea48433714d97ba23bd27273d40aac11a2";
    hash = "sha256-xty8D/x79vKqFaaip14B9lIQFM25SILwKBTH+XaM90k=";
  };
  "livestore-sync-cf-0.0.0" = {
    rev = "fc59ceea48433714d97ba23bd27273d40aac11a2";
    hash = "sha256-xty8D/x79vKqFaaip14B9lIQFM25SILwKBTH+XaM90k=";
  };
  "weir-attach-0.0.0" = {
    rev = "d9d6029e01f858e326396da167ea8517b31f0780";
    hash = "sha256-lD6OcRLrqcoSSeFq+cg3h/TFBjoGx/T6wSWpLh1uGmA=";
  };
  "weir-bounded-0.0.0" = {
    rev = "d9d6029e01f858e326396da167ea8517b31f0780";
    hash = "sha256-lD6OcRLrqcoSSeFq+cg3h/TFBjoGx/T6wSWpLh1uGmA=";
  };
  "weir-branch-0.0.0" = {
    rev = "d9d6029e01f858e326396da167ea8517b31f0780";
    hash = "sha256-lD6OcRLrqcoSSeFq+cg3h/TFBjoGx/T6wSWpLh1uGmA=";
  };
  "weir-cadence-0.0.0" = {
    rev = "d9d6029e01f858e326396da167ea8517b31f0780";
    hash = "sha256-lD6OcRLrqcoSSeFq+cg3h/TFBjoGx/T6wSWpLh1uGmA=";
  };
  "weir-capture-0.0.0" = {
    rev = "d9d6029e01f858e326396da167ea8517b31f0780";
    hash = "sha256-lD6OcRLrqcoSSeFq+cg3h/TFBjoGx/T6wSWpLh1uGmA=";
  };
  "weir-drive-id-0.0.0" = {
    rev = "d9d6029e01f858e326396da167ea8517b31f0780";
    hash = "sha256-lD6OcRLrqcoSSeFq+cg3h/TFBjoGx/T6wSWpLh1uGmA=";
  };
  "weir-git-tree-0.0.0" = {
    rev = "b3a12ed09e39a29def2a326c390894f74bc5ea65";
    hash = "sha256-Xxu7ZsHM0ZIUe1WWUMHF48LuhyunyyWsx6e73N4SlaQ=";
  };
  "weir-instance-0.0.0" = {
    rev = "d9d6029e01f858e326396da167ea8517b31f0780";
    hash = "sha256-lD6OcRLrqcoSSeFq+cg3h/TFBjoGx/T6wSWpLh1uGmA=";
  };
  "weir-policy-0.0.0" = {
    rev = "d9d6029e01f858e326396da167ea8517b31f0780";
    hash = "sha256-lD6OcRLrqcoSSeFq+cg3h/TFBjoGx/T6wSWpLh1uGmA=";
  };
  "weir-resident-0.0.0" = {
    rev = "d9d6029e01f858e326396da167ea8517b31f0780";
    hash = "sha256-lD6OcRLrqcoSSeFq+cg3h/TFBjoGx/T6wSWpLh1uGmA=";
  };
  "weir-sign-0.0.0" = {
    rev = "d9d6029e01f858e326396da167ea8517b31f0780";
    hash = "sha256-lD6OcRLrqcoSSeFq+cg3h/TFBjoGx/T6wSWpLh1uGmA=";
  };
  "weir-signals-0.0.0" = {
    rev = "d9d6029e01f858e326396da167ea8517b31f0780";
    hash = "sha256-lD6OcRLrqcoSSeFq+cg3h/TFBjoGx/T6wSWpLh1uGmA=";
  };
}
