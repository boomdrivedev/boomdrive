# A family tool's command line as the finished file of the tool's release:
# the archive that the tool's merge checks built for the computer's system,
# fetched from the release on GitHub by its hash and unpacked, never
# compiled (the-flakes-set-is-each-tool-at-a-release-tag;
# each-file-is-built-once-and-taken-everywhere-by-its-digest). `tool` is
# the tool's name, its archive's and its program's; `version` the version
# without its `v`; `address` the repository's releases, under which each
# version's files are; `hashes` the hash of the archive for each system;
# and `meta` the package's, from the tool's source.
#
# The programs are put in bin/ as the archive holds them: the build is one
# command and runs no fixup, so nothing strips, patches or signs them, and
# the signature that macOS asks of a program stands. Beside them
# bin/<tool>.version says the version, which the tool reads
# (a-tool-reads-its-version-from-the-package-that-installed-it).
#
# The archive's store name holds its version, so a version moved without
# its hashes is fetched and refused, and never found in the store under the
# hash of the version before it. `file` gives the archive, for the
# evaluated cases, which hold its version to the tag that the lock pins the
# tool's source at (nix/tests/packages.nix).
{ stdenvNoCC, fetchurl }:
{
  tool,
  version,
  address,
  hashes,
  meta,
}:
let
  inherit (stdenvNoCC.hostPlatform) system;
  file = fetchurl {
    name = "${tool}-${version}-${system}.tar.gz";
    url = "${address}/v${version}/${tool}-${system}.tar.gz";
    hash = hashes.${system};
  };
in
stdenvNoCC.mkDerivation {
  pname = tool;
  inherit version meta;
  passthru = { inherit file; };
  buildCommand = ''
    mkdir -p "$out/bin"
    tar -xzf ${file} -C "$out/bin"
    test -x "$out/bin/${tool}"
    printf '%s\n' '${version}' > "$out/bin/${tool}.version"
  '';
}
