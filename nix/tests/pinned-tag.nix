# The cases on lib.pinnedTag, the version tag a lock pins an input at
# (the-set-gives-flume-its-versions-in-host-set; nix/pinned-tag.nix). Each
# lock is a file under files/pinned-tag that pins the input `boomdrive` as
# its name says, beside `nixpkgs`, pinned at a tag, and `follower`, which
# follows another input. They are files of the tree, since the checks'
# store is read-only, so a lock written with builtins.toFile is never
# there to read.
t:
let
  inherit (t) lib;
  inherit (t.outputs.lib) pinnedTag;
  lockOf = name: ./files/pinned-tag + "/${name}.lock";
  shown = builtins.toJSON;
in
{
  "An input pinned at a release tag" =
    let
      found = pinnedTag (lockOf "at-a-tag") "boomdrive";
    in
    t.expect (found == "v0.56.0") "a lock pinning boomdrive at v0.56.0 gives ${shown found}";

  "An input pinned at a beta's tag" =
    let
      found = pinnedTag (lockOf "at-a-beta") "boomdrive";
    in
    t.expect (
      found == "v0.65.3-pre.5"
    ) "a lock pinning boomdrive at v0.65.3-pre.5 gives ${shown found}";

  "An input pinned by a branch or a revision" =
    lib.concatMap
      (
        name:
        let
          found = pinnedTag (lockOf name) "boomdrive";
        in
        t.expect (found == null) "the lock ${name}, of boomdrive at no tag, gives ${shown found}"
      )
      [
        "on-a-branch"
        "by-no-ref"
      ]
    ++ (
      let
        found = pinnedTag (lockOf "at-a-tag") "follower";
      in
      t.expect (found == null) "an input that follows another gives ${shown found}"
    );

  "A name that is no input" =
    let
      tried = builtins.tryEval (pinnedTag (lockOf "at-a-tag") "boomdriv");
    in
    t.expect (!tried.success) "a lock with no input boomdriv gives ${shown tried.value}";
}
