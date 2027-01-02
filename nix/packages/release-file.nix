# A family tool's command line as the finished file of the tool's release:
# the archive that the tool's merge checks built for the computer's system,
# which the flake takes as an input that is no flake, locked by its hash,
# and Nix unpacks, never compiled
# (the-flakes-set-is-each-tool-at-a-release-tag;
# each-file-is-built-once-and-taken-everywhere-by-its-digest). `tool` is
# the tool's name and its program's; `version` the version without its `v`,
# which file-version.nix reads from the file's address in the lock, or null
# where the set does not know it (../tool-version.nix), and then the package
# names none and writes no bin/<tool>.version; `file`
# the input for the package's system, the archive unpacked; and `meta` the
# package's, from the tool's source.
#
# The programs are put in bin/ as the archive holds them: the build is one
# command and runs no fixup, so nothing strips, patches or signs them, and
# the signature that macOS asks of a program stands. Beside them
# bin/<tool>.version says the version, which the tool reads
# (a-tool-reads-its-version-from-the-package-that-installed-it). The boot
# tells such a package from the others by its `file` (nix/boot.nix).
{ stdenvNoCC }:
{
  tool,
  version,
  file,
  meta,
}:
stdenvNoCC.mkDerivation (
  import ./named.nix tool version
  // {
    inherit meta;
    passthru = { inherit file; };
    buildCommand = ''
      mkdir -p "$out/bin"
      cp ${file}/* "$out/bin/"
      test -x "$out/bin/${tool}"
    ''
    + (
      if version == null then
        ""
      else
        ''
          printf '%s\n' '${version}' > "$out/bin/${tool}.version"
        ''
    );
  }
)
