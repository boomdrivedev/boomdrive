# The boot's agent (the-boot-starts-a-place-before-a-set-reaches-a-box):
# Flume's stand-in for Claude Code, built from Flume's flake's own package
# `flume`, of the set's Flume's source, with Flume's own feature `tools`,
# since the set's Flume, that package given its version by `withVersion`,
# copies its files and compiles nothing (design Decision 6 of the change
# the-set-writes-flumes-inbox-and-sources-for-each-drive); and the
# wrapper the box's account names as
# its program, made as nixpkgs makes Claude Code's on Linux: `bin/claude`,
# makeWrapper's script, running the binary `bin/.claude-wrapped` beside it.
# The wrapper sets the stand-in's script of acts, `acts` rendered as JSON,
# and nothing else, so the account names only what a host's account names.
# Neither is a package of the flake: they are built in the boot's closure
# alone, so the workflow `cache` pushes no store path of them and no host
# installs them (the-flakes-set-is-each-tool-at-a-release-tag).
{
  pkgs,
  flume,
  acts,
}:
let
  # Flume's own package at the set's tag, its source, toolchain and
  # crates, which names no version, built as its stand-in alone
  # (a-fake-is-proved-by-its-seams-suite-alone).
  standIn = flume.overrideAttrs (old: {
    name = "flume-stand-in";
    pname = "flume-stand-in";
    cargoBuildFlags = [
      "-p"
      "flume"
      "--features"
      "tools"
      "--bin"
      "flume-stand-in"
    ];
    meta = old.meta // {
      mainProgram = "flume-stand-in";
    };
  });

  # One run of acts, which the stand-in acts at the stage's first prompt.
  script = pkgs.writeText "boot-stand-in-acts.json" (builtins.toJSON acts);

  wrapper =
    pkgs.runCommand "boot-claude"
      {
        nativeBuildInputs = [ pkgs.makeWrapper ];
        meta.mainProgram = "claude";
      }
      ''
        mkdir -p $out/bin
        cp ${standIn}/bin/flume-stand-in $out/bin/claude
        wrapProgram $out/bin/claude --set STAND_IN_SCRIPT ${script}
      '';
in
{
  inherit standIn wrapper;
}
