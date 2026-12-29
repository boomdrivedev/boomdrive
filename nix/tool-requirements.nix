# The range of each tool of the set: the versions of the tool that a host
# can run beside this set, in Cargo's version-requirement syntax, which the
# semver crate reads. Each release's versions.json gives it as the tool's
# `requires`, beside the `version` the set holds
# (each-release-names-each-tools-version-range). The runner is not here,
# since a release's version is the runner's own.
#
# Each range runs from the oldest release the set runs with to below the
# next breaking release after the set's version, as Cargo counts it: the
# next minor version while the major is 0, else the next major. A change
# that moves a tool's tag sets that tool's range in the same change: it
# raises the lower bound where the set relies on what the new release
# adds, keeps it otherwise, and moves the upper bound past the new
# version. The semver crate holds a beta's version, with its prerelease,
# only in a range one of whose bounds names a prerelease of the same
# release, so the range of a tool the set holds at a beta's version starts
# at that version. nix:test holds each range to be one the semver crate
# reads and that holds the set's version, by boomdrive-versions
# (nix/tests/versions.nix; nix/check.sh).
#
# The set's Flume writes each drive's `stores` into an account's host.toml,
# and a tool built on a weir that does not know the key refuses the whole
# file, so Flume's, sluice's, timber's, boom's, headwater's, millpond's and
# Rollway's ranges each start at the tool's first release that reads it
# (crates/boomdrive/tests/host_toml.rs).
{
  boom = ">=0.46.0, <0.48.0";
  flume = ">=0.60.1, <0.63.0";
  ghostty = ">=1.4.0, <2.0.0";
  headwater = ">=0.6.1, <0.7.0";
  herdr = ">=0.9.5, <0.10.0";
  millpond = ">=0.3.0, <0.4.0";
  rex = ">=1.0.1, <2.0.0";
  rollway = ">=0.3.2, <0.4.0";
  secretspec = ">=0.21.1, <0.22.0";
  sluice = ">=0.139.4, <0.147.0";
  timber = ">=0.21.2, <0.25.0";
  worktrunk = ">=0.82.0, <0.86.0";
}
