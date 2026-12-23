# The flake's outputs, as flake.nix gives them called with the lock's
# inputs: its systems, and each system's packages, Flume its `default`,
# the runner among them for crew's flake to take
# (boomdrives-flake-builds-the-runner-for-crews-flake).
t:
let
  inherit (t) lib outputs systems;
  given = builtins.attrNames outputs.packages;

  # The twenty-two packages of each system, and `default`.
  named = [
    "boom"
    "boom-claude-plugin"
    "boomdrive"
    "boomdrive-claude-plugins"
    "boomdrive-launcher"
    "default"
    "flume"
    "flume-herdr-plugin"
    "ghostty"
    "headwater"
    "headwater-boomdrive-plugin"
    "herdr"
    "herdr-plugins"
    "millpond"
    "rex"
    "rollway"
    "rollway-boomdrive-plugin"
    "secretspec"
    "sluice"
    "sluice-herdr-plugin"
    "timber"
    "timber-herdr-plugin"
    "worktrunk"
  ];
in
{
  "The flake's outputs" =
    t.expect (outputs ? packages) "the outputs give no packages"
    ++ t.expect (
      given == lib.sort lib.lessThan systems
    ) "packages gives ${toString given}, not ${toString systems}";

  "Every system's packages" = lib.concatMap (
    system:
    let
      packages = outputs.packages.${system};
      names = builtins.attrNames packages;
    in
    t.expect (names == named) "packages.${system} gives ${toString names}, not ${toString named}"
    ++ lib.concatMap (
      name: t.expect (lib.isDerivation packages.${name}) "packages.${system}.${name} is not a derivation"
    ) names
    ++ t.expect (
      packages.default.outPath == packages.flume.outPath
    ) "packages.${system}.default is not packages.${system}.flume"
  ) systems;
}
