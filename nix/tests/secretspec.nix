# The cases on SecretSpec in the set (secretspec.nix): its switch,
# services.boomdrive.secretspec.enable, on by default with the set's
# switch, its package, the set's unless the host gives its own or none
# (each-tool-of-the-set-has-a-switch-of-its-own), and its provider, which
# fails evaluation where it holds a secret, naming the option and never
# its value (no-credential-in-the-repository), and is written to
# SecretSpec's user-global file for the set's user where SecretSpec is on
# with a package, and with the agents' users' setting on for each agent
# user (the-set-writes-secretspecs-provider-only-where-a-user-has-none).
# Each case runs on nix-darwin and on NixOS, with the set's user alice,
# unless it names a platform.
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

  # The provider the cases name, and a system's settings naming it.
  provider = "onepassword+token://drive-keys";
  naming = {
    services.boomdrive.secretspec.provider = provider;
  };

  plain = text: builtins.unsafeDiscardStringContext (toString text);
  activate = plain "${../modules/activate.sh}";

  # SecretSpec's file as a system renders it, read as TOML, or null where
  # it renders none.
  fileOf =
    evaluated:
    let
      inherit (evaluated.config.services.boomdrive.secretspec) text;
    in
    if text == null then null else builtins.fromTOML (plain text);
  fileHeld =
    platform: what: evaluated: named:
    t.expect (fileOf evaluated == { defaults.provider = named; })
      "SecretSpec's file on a ${platform} system ${what} is ${builtins.toJSON (fileOf evaluated)}, not [defaults] with provider = ${named} alone";

  # The step that writes SecretSpec's file, as the set's user runs it.
  stepOf =
    evaluated:
    "${activate} secretspec ${plain evaluated.config.services.boomdrive.secretspec.file} || true";

  # Every activation script's text: nix-darwin's post-activation, and on
  # NixOS each system activation script and the user activation's
  # snippets, by name, as the modules define them.
  userScripts =
    evaluated: lib.foldl' (a: b: a // b) { } evaluated.options.system.userActivationScripts.definitions;
  textsOf =
    platform: evaluated:
    if platform == "nix-darwin" then
      [ (plain evaluated.config.system.activationScripts.postActivation.text) ]
    else
      lib.mapAttrsToList (_: step: plain (step.text or step)) evaluated.config.system.activationScripts
      ++ lib.mapAttrsToList (_: step: plain (step.text or step)) (userScripts evaluated);
  writesNone =
    platform: what: evaluated:
    noFailure platform what evaluated
    ++ t.expect (
      !lib.any (lib.hasInfix "-activate.sh secretspec ") (textsOf platform evaluated)
    ) "an activation script of a ${platform} system ${what} runs activate.sh secretspec";

  # The index of the first line of `lines` holding `word`, or null.
  firstOf =
    lines: word:
    lib.findFirst (i: lib.hasInfix word (builtins.elemAt lines i)) null (
      lib.range 0 (builtins.length lines - 1)
    );
  inOrder = indices: lib.all (i: i != null) indices && lib.sort lib.lessThan indices == indices;

  # The set's user's step on each platform: on nix-darwin in the
  # post-activation as alice under /Users/alice, and on NixOS in the user
  # activation where the user is alice.
  ranAsAlice =
    platform: what: evaluated:
    let
      step = stepOf evaluated;
    in
    if platform == "nix-darwin" then
      let
        lines = lib.splitString "\n" (builtins.head (textsOf platform evaluated));
        line = "sudo --user=alice -- /usr/bin/env HOME=/Users/alice /bin/sh ${step}";
      in
      t.expect (builtins.elem line lines) "nix-darwin's post-activation ${what} runs no ${line}: ${builtins.toJSON lines}"
    else
      let
        text = plain ((userScripts evaluated).boomdrive.text or "");
        guarded = lib.splitString "if [ \"$(id -un)\" = alice ]; then" text;
        line = "${plain evaluated.pkgs.runtimeShell} ${step}";
      in
      t.expect (
        builtins.length guarded == 2 && lib.hasInfix line (builtins.elemAt guarded 1)
      ) "NixOS's user activation ${what} runs no ${line} where the user is alice: ${text}";

  # The agents' two users, by their default names, and the setting with a
  # provider.
  agentUsers = [
    "boomdrive-operation"
    "boomdrive-construction"
  ];
  withAgents = {
    imports = [ naming ];
    services.boomdrive.agentUsers.enable = true;
  };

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
  let
    what = "naming the provider onepassword://work@drive-keys";
    evaluated = system { services.boomdrive.secretspec.provider = "onepassword://work@drive-keys"; };
  in
  noFailure platform what evaluated
  ++ fileHeld platform what evaluated "onepassword://work@drive-keys"
)
// onEach "An empty provider" (
  platform:
  { system, ... }:
  refusedFor platform "with an empty provider" "" [ ] system
)
// onEach "The provider without the set's switch" (
  platform:
  { withoutOf, ... }:
  let
    what = "naming a provider without the set's switch";
    evaluated = withoutOf {
      imports = [ naming ];
      services.boomdrive.secretspec.enable = true;
    };
  in
  noFailure platform what evaluated
  ++ fileHeld platform what evaluated provider
  ++ ranAsAlice platform what evaluated
)
// onEach "No provider" (
  platform:
  { system, ... }:
  writesNone platform "with the agents' users and naming no provider" (system {
    services.boomdrive.agentUsers.enable = true;
  })
)
// onEach "No agent user's file without the setting" (
  platform:
  { system, ... }:
  let
    evaluated = system naming;
    named = lib.filter (text: lib.any (name: lib.hasInfix name text) agentUsers) (
      textsOf platform evaluated
    );
  in
  noFailure platform "naming a provider without the agents' users" evaluated
  ++
    t.expect (named == [ ])
      "an activation script of a ${platform} system naming a provider without the agents' users names an agent user: ${builtins.toJSON named}"
)
// onEach "A provider with SecretSpec off" (
  platform:
  { system, ... }:
  writesNone platform "naming a provider with SecretSpec off" (system {
    imports = [ naming ];
    services.boomdrive.secretspec.enable = false;
  })
)
// {
  "The set's user's file on nix-darwin" =
    let
      what = "naming a provider";
      evaluated = t.darwinSystem naming;
      lines = lib.splitString "\n" (builtins.head (textsOf "nix-darwin" evaluated));
    in
    noFailure "nix-darwin" what evaluated
    ++ fileHeld "nix-darwin" what evaluated provider
    ++ ranAsAlice "nix-darwin" what evaluated
    ++
      t.expect
        (inOrder [
          (firstOf lines "-activate.sh herdr ")
          (firstOf lines "-activate.sh plugins ")
          (firstOf lines "-activate.sh secretspec ")
          (firstOf lines "-activate.sh claude ")
        ])
        "nix-darwin's post-activation does not write SecretSpec's file after herdr's steps and before the install into Claude Code's homes";

  "The set's user's file on NixOS" =
    let
      what = "naming a provider";
      evaluated = t.nixosSystem naming;
      lines = lib.splitString "\n" (plain ((userScripts evaluated).boomdrive.text or ""));
    in
    noFailure "NixOS" what evaluated
    ++ fileHeld "NixOS" what evaluated provider
    ++ ranAsAlice "NixOS" what evaluated
    ++
      t.expect
        (inOrder [
          (firstOf lines "-activate.sh herdr ")
          (firstOf lines "-activate.sh plugins ")
          (firstOf lines "-activate.sh secretspec ")
          (firstOf lines "-activate.sh claude ")
        ])
        "NixOS's user activation does not write SecretSpec's file after herdr's steps and before the install into Claude Code's homes";

  "The agent users' files on nix-darwin" =
    let
      evaluated = t.darwinSystem withAgents;
      lines = lib.splitString "\n" (builtins.head (textsOf "nix-darwin" evaluated));
      step = stepOf evaluated;
    in
    noFailure "nix-darwin" "with the agents' users and a provider" evaluated
    ++ lib.concatMap (
      name:
      let
        line = "sudo --user=${name} -- /usr/bin/env HOME=/Users/${name} /bin/sh ${step}";
        at = lib.findFirst (i: builtins.elemAt lines i == line) null (
          lib.range 0 (builtins.length lines - 1)
        );
      in
      t.expect (at != null) "nix-darwin's post-activation runs no ${line}"
      ++ t.expect (inOrder [
        (firstOf lines "/bin/chmod 0700 /Users/${name} ")
        at
      ]) "nix-darwin's post-activation writes ${name}'s SecretSpec file before its home's mode is set"
    ) agentUsers;

  "The agent users' files on NixOS" =
    let
      evaluated = t.nixosSystem withAgents;
      script = evaluated.config.system.activationScripts.boomdrive-agent-users or null;
      text = plain (script.text or "");
      runuser = plain (lib.getExe' evaluated.pkgs.util-linux "runuser");
      step = stepOf evaluated;
    in
    noFailure "NixOS" "with the agents' users and a provider" evaluated
    ++ t.expect (script != null) "NixOS has no system activation script boomdrive-agent-users"
    ++ t.expect (builtins.elem "users" (
      script.deps or [ ]
    )) "NixOS's activation script boomdrive-agent-users does not depend on users"
    ++ lib.concatMap (
      name:
      let
        line = "${runuser} -u ${name} -- env HOME=/var/lib/${name} ${plain evaluated.pkgs.runtimeShell} ${step}";
      in
      t.expect (lib.elem line (lib.splitString "\n" text)) "NixOS's activation script boomdrive-agent-users runs no ${line}: ${text}"
    ) agentUsers;

  "No set's user for SecretSpec's file on NixOS" =
    let
      failures = toString (
        t.failures (
          t.nixosOf [
            outputs.nixosModules.default
            {
              imports = [ naming ];
              services.boomdrive.secretspec.enable = true;
            }
          ]
        )
      );
    in
    lib.concatMap
      (
        option:
        t.expect (lib.hasInfix option failures) "a NixOS system with no set's user naming a provider fails naming no ${option}: ${failures}"
      )
      [
        "services.boomdrive.user"
        "services.boomdrive.secretspec.provider"
      ];

  "The primary user on nix-darwin" =
    let
      evaluated = t.darwinOf [
        outputs.darwinModules.default
        {
          imports = [ naming ];
          services.boomdrive.secretspec.enable = true;
        }
      ];
      required = evaluated.config.system.requiresPrimaryUser;
    in
    t.expect (builtins.elem "services.boomdrive.secretspec.provider" required) "system.requiresPrimaryUser on a nix-darwin system naming a provider is ${toString required}, naming no services.boomdrive.secretspec.provider";
}
