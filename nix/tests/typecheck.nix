# nix:typecheck: everything the flake gives evaluates, each module in a
# system of its platform, each tag in flake.nix is the lock's, and the
# runner's build takes bindgen's libclang where its Cargo.lock locks
# bindgen.
t:
let
  inherit (t) lib outputs systems;
  inherit (lib) concatLists mapAttrsToList;
  tags = import ./tags.nix { inherit lib; };
  libclang = import ./libclang.nix { inherit lib; };
  runnerLock = builtins.fromTOML (builtins.readFile ../../Cargo.lock);

  # The set's packages, for each system.
  set = [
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

  # A package's failures: none where it is a derivation whose path
  # evaluates.
  evaluates =
    system: name: package:
    let
      drvPath = builtins.tryEval (builtins.seq package.drvPath true);
    in
    if !lib.isDerivation package then
      [ "packages.${system}.${name} is not a derivation" ]
    else
      t.expect drvPath.success "packages.${system}.${name} does not evaluate to a derivation";

  # A system's packages: the set, each evaluating, `default` Flume's.
  givesSet =
    system:
    let
      packages = outputs.packages.${system};
      given = builtins.attrNames packages;
      evaluated = concatLists (mapAttrsToList (evaluates system) packages);
    in
    t.expect (given == set) "packages.${system} gives ${toString given}, not ${toString set}"
    ++ evaluated
    ++ lib.optionals (evaluated == [ ] && packages ? default && packages ? flume) (
      t.expect (
        packages.default.drvPath == packages.flume.drvPath
      ) "packages.${system}.default is not packages.${system}.flume"
    );

  # The host's own tools, which the set holds none of: git alone, since
  # herdr joined the set.
  hosts = [ "git" ];
  ownedBy =
    system: name: package:
    lib.concatMap (
      tool:
      t.expect (
        name != tool && (package.pname or null) != tool && (package.meta.mainProgram or null) != tool
      ) "packages.${system}.${name} is the host's own ${tool}"
    ) hosts;
in
{
  "Every system's packages" =
    t.expect (
      builtins.attrNames outputs.packages == lib.sort lib.lessThan systems
    ) "packages gives ${toString (builtins.attrNames outputs.packages)}, not ${toString systems}"
    ++ lib.concatMap (
      system: if outputs.packages ? ${system} then givesSet system else [ "packages gives no ${system}" ]
    ) systems;

  "No tool of the host's own" = lib.concatMap (
    system: concatLists (mapAttrsToList (ownedBy system) (outputs.packages.${system} or { }))
  ) systems;

  "Each tag is the lock's" = tags t.flake.inputs t.lock;

  # The gate builds no package, so the runner's want of libclang is held
  # here, by evaluation, and not first found by the cache's build of it.
  "The runner's build has libclang" = lib.concatMap (
    system:
    libclang "packages.${system}.boomdrive" runnerLock (outputs.packages.${system}.boomdrive or { })
  ) systems;

  # Each system's shell, whose derivation's path evaluates.
  "Every system's shell" = lib.concatMap (
    system:
    t.expect (builtins.tryEval (builtins.seq outputs.devShells.${system}.default.drvPath true)).success
      "devShells.${system}.default does not evaluate to a derivation"
  ) systems;

  # The nix-darwin module in a minimal system of its platform, whose
  # derivation throws on a failed assertion.
  "The nix-darwin module" =
    t.expect (builtins.tryEval (t.darwinSystem { }).system.drvPath).success
      "a nix-darwin system with services.boomdrive enabled does not evaluate";

  # The NixOS module in a minimal system of its platform, whose toplevel
  # throws on a failed assertion.
  "The NixOS module" =
    t.expect (builtins.tryEval (t.nixosSystem { }).config.system.build.toplevel.drvPath).success
      "a NixOS system with services.boomdrive enabled does not evaluate";

  # The two guests' checks, the boot and the user's part, on aarch64-linux
  # alone, whose derivations evaluate, and no check of another system.
  "The boot" =
    let
      checks = outputs.checks or { };
      given = builtins.attrNames checks;
      guests = checks.aarch64-linux or { };
      names = [
        "boot"
        "user-part"
      ];
    in
    t.expect (given == [ "aarch64-linux" ]) "checks gives ${toString given}, not aarch64-linux alone"
    ++ t.expect (
      builtins.attrNames guests == names
    ) "checks.aarch64-linux gives ${toString (builtins.attrNames guests)}, not ${toString names}"
    ++ lib.concatMap (
      name:
      t.expect (
        guests ? ${name} && (builtins.tryEval (builtins.seq guests.${name}.drvPath true)).success
      ) "checks.aarch64-linux.${name} does not evaluate to a derivation"
    ) names;
}
