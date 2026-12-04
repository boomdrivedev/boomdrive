# The runner's git crates: each git package of Cargo.lock, by
# `<name>-<version>`, to the revision its hash was taken at and the hash
# of fetchgit's tree there, which the runner's package fetches it by
# (design Decision 3). A revision moves with its hash, in one change:
# nix:test fails where an entry's revision is not Cargo.lock's. A hash is
# taken by building `fetchgit { url; rev; sha256 = lib.fakeHash; }` and
# reading the hash nix got.
{
  "weir-attach-0.0.0" = {
    rev = "4ab932dba7e9e4f0b9631b481fa0da7fd7dc59d3";
    hash = "sha256-gFg8Dv2hCyjL8rcXwFJ5VHV2N4V6MSBH60zRlVyvx8A=";
  };
  "weir-bounded-0.0.0" = {
    rev = "4ab932dba7e9e4f0b9631b481fa0da7fd7dc59d3";
    hash = "sha256-gFg8Dv2hCyjL8rcXwFJ5VHV2N4V6MSBH60zRlVyvx8A=";
  };
  "weir-branch-0.0.0" = {
    rev = "4ab932dba7e9e4f0b9631b481fa0da7fd7dc59d3";
    hash = "sha256-gFg8Dv2hCyjL8rcXwFJ5VHV2N4V6MSBH60zRlVyvx8A=";
  };
  "weir-cadence-0.0.0" = {
    rev = "4ab932dba7e9e4f0b9631b481fa0da7fd7dc59d3";
    hash = "sha256-gFg8Dv2hCyjL8rcXwFJ5VHV2N4V6MSBH60zRlVyvx8A=";
  };
  "weir-capture-0.0.0" = {
    rev = "4ab932dba7e9e4f0b9631b481fa0da7fd7dc59d3";
    hash = "sha256-gFg8Dv2hCyjL8rcXwFJ5VHV2N4V6MSBH60zRlVyvx8A=";
  };
  "weir-policy-0.0.0" = {
    rev = "4ab932dba7e9e4f0b9631b481fa0da7fd7dc59d3";
    hash = "sha256-gFg8Dv2hCyjL8rcXwFJ5VHV2N4V6MSBH60zRlVyvx8A=";
  };
  "weir-signals-0.0.0" = {
    rev = "4ab932dba7e9e4f0b9631b481fa0da7fd7dc59d3";
    hash = "sha256-gFg8Dv2hCyjL8rcXwFJ5VHV2N4V6MSBH60zRlVyvx8A=";
  };
}
