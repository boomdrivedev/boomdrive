# The runner's git crates: each git package of Cargo.lock, by
# `<name>-<version>`, to the revision its hash was taken at and the hash
# of fetchgit's tree there, which the runner's package fetches it by. A
# revision moves with its hash, in one change: nix:test fails where an
# entry's revision is not Cargo.lock's. A hash is taken by building
# `fetchgit { url; rev; sha256 = lib.fakeHash; }` and reading the hash nix
# got.
{
  "weir-attach-0.0.0" = {
    rev = "5d17713630232d7aefcdd00932e30d07d336a4c1";
    hash = "sha256-tTW7S8o7x3NxiBqXgySY6jMIuuvLjGMyOw2GL7qrgo8=";
  };
  "weir-bounded-0.0.0" = {
    rev = "5d17713630232d7aefcdd00932e30d07d336a4c1";
    hash = "sha256-tTW7S8o7x3NxiBqXgySY6jMIuuvLjGMyOw2GL7qrgo8=";
  };
  "weir-branch-0.0.0" = {
    rev = "5d17713630232d7aefcdd00932e30d07d336a4c1";
    hash = "sha256-tTW7S8o7x3NxiBqXgySY6jMIuuvLjGMyOw2GL7qrgo8=";
  };
  "weir-cadence-0.0.0" = {
    rev = "5d17713630232d7aefcdd00932e30d07d336a4c1";
    hash = "sha256-tTW7S8o7x3NxiBqXgySY6jMIuuvLjGMyOw2GL7qrgo8=";
  };
  "weir-capture-0.0.0" = {
    rev = "5d17713630232d7aefcdd00932e30d07d336a4c1";
    hash = "sha256-tTW7S8o7x3NxiBqXgySY6jMIuuvLjGMyOw2GL7qrgo8=";
  };
  "weir-policy-0.0.0" = {
    rev = "5d17713630232d7aefcdd00932e30d07d336a4c1";
    hash = "sha256-tTW7S8o7x3NxiBqXgySY6jMIuuvLjGMyOw2GL7qrgo8=";
  };
  "weir-signals-0.0.0" = {
    rev = "5d17713630232d7aefcdd00932e30d07d336a4c1";
    hash = "sha256-tTW7S8o7x3NxiBqXgySY6jMIuuvLjGMyOw2GL7qrgo8=";
  };
}
