# The cases on SecretSpec in the set (secretspec.nix): its switch,
# services.boomdrive.secretspec.enable, on by default with the set's
# switch, its package, the set's unless the host gives its own or none
# (each-tool-of-the-set-has-a-switch-of-its-own), and its provider, which
# fails evaluation where it holds a secret, naming the option and never
# its value (no-credential-in-the-repository). Each case runs on
# nix-darwin and on NixOS, with the set's user alice.
t:
let
  inherit (t) inputs lib outputs;

  # Each platform's systems: `system` with the set's switch, `withoutOf`
  # without it, NixOS's with the set's user alice, `set` the platform's
  # packages, and `own` a package of the host's own, of no build.
  platforms = {
    "nix-darwin" = {
      system = t.darwinSystem;
      withoutOf =
        given:
        t.darwinOf [
          outputs.darwinModules.default
          given
        ];
      set = outputs.packages.aarch64-darwin;
      own = name: inputs.nixpkgs.legacyPackages.aarch64-darwin.runCommand "${name}-own" { } "";
    };
    NixOS = {
      system = t.nixosSystem;
      withoutOf =
        given:
        t.nixosOf [
          outputs.nixosModules.default
          { services.boomdrive.user = "alice"; }
          given
        ];
      set = outputs.packages.x86_64-linux;
      own = name: inputs.nixpkgs.legacyPackages.x86_64-linux.runCommand "${name}-own" { } "";
    };
  };
  onEach =
    scenario: check:
    lib.mapAttrs' (platform: host: {
      name = "${scenario} on ${platform}";
      value = check platform host;
    }) platforms;

  profileOf = evaluated: map (p: p.outPath) evaluated.config.environment.systemPackages;
  installs = evaluated: package: builtins.elem package.outPath (profileOf evaluated);
  noFailure =
    platform: what: evaluated:
    t.expect (
      t.failures evaluated == [ ]
    ) "a ${platform} system ${what} fails: ${toString (t.failures evaluated)}";

  # A system that installs no SecretSpec of the set's: none in its profile.
  installsNone =
    platform: what: set: evaluated:
    noFailure platform what evaluated
    ++ t.expect (
      !(installs evaluated set.secretspec)
    ) "the ${platform} system profile ${what} holds the set's secretspec";

  # A provider's failures: the system fails, naming the option, and its
  # words hold none of `secrets`.
  refusedFor =
    platform: what: provider: secrets: system:
    let
      failures = toString (
        t.failures (system {
          services.boomdrive.secretspec.provider = provider;
        })
      );
    in
    t.expect (lib.hasInfix "services.boomdrive.secretspec.provider" failures) "a ${platform} system ${what} fails naming no services.boomdrive.secretspec.provider: ${failures}"
    ++ lib.concatMap (
      secret:
      t.expect (!lib.hasInfix secret failures) "a ${platform} system ${what} fails naming its secret"
    ) secrets;
in
onEach "SecretSpec with the set's switch" (
  platform:
  { system, set, ... }:
  let
    evaluated = system { };
  in
  noFailure platform "with the set's switch" evaluated
  ++ t.expect (installs evaluated set.secretspec) "the ${platform} system profile with the set's switch holds no set's secretspec"
)
// onEach "A host's own SecretSpec" (
  platform:
  {
    system,
    set,
    own,
    ...
  }:
  let
    secretspec = own "secretspec";
    evaluated = system { services.boomdrive.secretspec.package = secretspec; };
  in
  installsNone platform "with a SecretSpec of its own" set evaluated
  ++ t.expect (installs evaluated secretspec) "the ${platform} system profile with a SecretSpec of its own does not hold it"
)
// onEach "No SecretSpec of the set's" (
  platform:
  { system, set, ... }:
  installsNone platform "with no SecretSpec" set (system {
    services.boomdrive.secretspec.package = null;
  })
)
// onEach "SecretSpec without the set's switch" (
  platform:
  { withoutOf, set, ... }:
  let
    evaluated = withoutOf { services.boomdrive.secretspec.enable = true; };
  in
  noFailure platform "without the set's switch, SecretSpec on" evaluated
  ++ t.expect (installs evaluated set.secretspec) "the ${platform} system profile without the set's switch, SecretSpec on, holds no set's secretspec"
)
// onEach "SecretSpec's switch off with the set's" (
  platform:
  { system, set, ... }:
  installsNone platform "with SecretSpec's switch off" set (system {
    services.boomdrive.secretspec.enable = false;
  })
)
// onEach "A token in the address" (
  platform:
  { system, ... }:
  refusedFor platform "with a token in its provider's address"
    "onepassword+token://user:not-a-real-token@drive-keys"
    [
      "not-a-real-token"
      "user:"
    ]
    system
)
// onEach "An address with an account and no secret" (
  platform:
  { system, ... }:
  noFailure platform "naming the provider onepassword://work@drive-keys" (system {
    services.boomdrive.secretspec.provider = "onepassword://work@drive-keys";
  })
)
// onEach "An empty provider" (
  platform:
  { system, ... }:
  refusedFor platform "with an empty provider" "" [ ] system
)
