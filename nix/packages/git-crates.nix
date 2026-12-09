# The runner's git crates: each git package of Cargo.lock, by
# `<name>-<version>`, to the revision its hash was taken at and the hash
# of fetchgit's tree there, which the runner's package fetches it by. A
# revision moves with its hash, in one change: nix:test fails where an
# entry's revision is not Cargo.lock's. A hash is taken by building
# `fetchgit { url; rev; sha256 = lib.fakeHash; }` and reading the hash nix
# got.
{
  "weir-attach-0.0.0" = {
    rev = "e11092127c0bb0e299916b708240f92cf3fd63b6";
    hash = "sha256-oWMnkdpI5CYhfYZu23YqI3hrVp5nih0GFdfjEkRMusk=";
  };
  "weir-bounded-0.0.0" = {
    rev = "e11092127c0bb0e299916b708240f92cf3fd63b6";
    hash = "sha256-oWMnkdpI5CYhfYZu23YqI3hrVp5nih0GFdfjEkRMusk=";
  };
  "weir-branch-0.0.0" = {
    rev = "e11092127c0bb0e299916b708240f92cf3fd63b6";
    hash = "sha256-oWMnkdpI5CYhfYZu23YqI3hrVp5nih0GFdfjEkRMusk=";
  };
  "weir-cadence-0.0.0" = {
    rev = "e11092127c0bb0e299916b708240f92cf3fd63b6";
    hash = "sha256-oWMnkdpI5CYhfYZu23YqI3hrVp5nih0GFdfjEkRMusk=";
  };
  "weir-capture-0.0.0" = {
    rev = "e11092127c0bb0e299916b708240f92cf3fd63b6";
    hash = "sha256-oWMnkdpI5CYhfYZu23YqI3hrVp5nih0GFdfjEkRMusk=";
  };
  "weir-instance-0.0.0" = {
    rev = "e11092127c0bb0e299916b708240f92cf3fd63b6";
    hash = "sha256-oWMnkdpI5CYhfYZu23YqI3hrVp5nih0GFdfjEkRMusk=";
  };
  "weir-policy-0.0.0" = {
    rev = "e11092127c0bb0e299916b708240f92cf3fd63b6";
    hash = "sha256-oWMnkdpI5CYhfYZu23YqI3hrVp5nih0GFdfjEkRMusk=";
  };
  "weir-signals-0.0.0" = {
    rev = "e11092127c0bb0e299916b708240f92cf3fd63b6";
    hash = "sha256-oWMnkdpI5CYhfYZu23YqI3hrVp5nih0GFdfjEkRMusk=";
  };
}
