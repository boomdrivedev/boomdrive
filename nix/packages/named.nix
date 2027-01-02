# The name of a package at a version of the set's, for mkDerivation:
# `<name>-<version>`, or `<name>` alone with no version where `version` is
# null, as where the set does not know it (../tool-version.nix).
name: version:
if version == null then
  { inherit name; }
else
  {
    pname = name;
    inherit version;
  }
