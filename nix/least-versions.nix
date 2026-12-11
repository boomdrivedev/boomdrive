# The least version of each tool of the set that the set runs with, as a
# string with no `v`: the oldest release of the tool that a host can run
# beside this set, which each release's notes name beside the version the
# set holds (each-release-names-each-tools-least-version). The runner is
# not here, since a release's version is the runner's own.
#
# A change that moves a tool's tag sets that tool's least version in the
# same change: it raises it to the new release where the set relies on what
# that release adds, and keeps it otherwise. nix:test holds each least
# version to be a version no newer than the set's (nix/tests/versions.nix).
{
  boom = "0.38.0";
  flume = "0.48.0";
  ghostty = "1.4.0";
  headwater = "0.4.0";
  herdr = "0.9.5";
  millpond = "0.2.0";
  rex = "0.1.0-preview.14";
  sluice = "0.115.3";
  timber = "0.15.0";
  worktrunk = "0.82.0";
}
