# worktrunk, worktrunk's own flake's package.
# worktrunk's release build gets its tag from `git describe` as
# VERGEN_GIT_DESCRIBE, which `wt --version` prints, and worktrunk's flake
# gives its build the commit's short revision in its place; so the set
# gives it the tag flake.nix names, as that build gets it, and changes
# nothing else. `tag` is null where the set does not know it
# (../tool-version.nix), and the package is then the flake's own, unchanged.
{ package, tag }:
if tag == null then package else package.overrideAttrs { VERGEN_GIT_DESCRIBE = tag; }
