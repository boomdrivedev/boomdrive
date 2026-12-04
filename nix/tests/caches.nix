# The service-modules spec's cases on the host's check caches (design
# Decisions 3 to 6 of the change
# an-agents-checks-share-the-hosts-caches-with-the-merge-queue): the
# switch, `services.boomdrive.caches.enable`, and the caches' folder, read
# from each platform's system. Each case runs on nix-darwin and on NixOS,
# unless it names a platform.
t:
let
  inherit (t) lib outputs;

  platforms = {
    "nix-darwin" = {
      system = t.darwinSystem;
      # The set's modules with sluice's on and the runner off, and the
      # module `given`.
      without =
        given:
        t.darwinOf [
          outputs.darwinModules.default
          { services.sluice.enable = true; }
          given
        ];
      home = "/Users/alice";
    };
    NixOS = {
      system = t.nixosSystem;
      without =
        given:
        t.nixosOf [
          outputs.nixosModules.default
          {
            services.sluice = {
              enable = true;
              user = "alice";
            };
          }
          given
        ];
      home = "/home/alice";
    };
  };
  onEach =
    scenario: check:
    lib.mapAttrs' (platform: host: {
      name = "${scenario} on ${platform}";
      value = check platform host;
    }) platforms;

  # `read` of `evaluated`, or the string "unread" where reading it fails.
  readOf =
    read: evaluated:
    let
      tried = builtins.tryEval (builtins.deepSeq (read evaluated.config) (read evaluated.config));
    in
    if tried.success then tried.value else "unread";

  # The messages of the assertions `evaluated` fails, or one saying it does
  # not evaluate.
  failuresOf =
    evaluated:
    let
      read = builtins.tryEval (builtins.deepSeq (t.failures evaluated) (t.failures evaluated));
    in
    if read.success then read.value else [ "the system does not evaluate" ];

  # `evaluated` fails no assertion.
  failsNone =
    what: evaluated:
    t.expect (failuresOf evaluated == [ ]) "${what} fails: ${toString (failuresOf evaluated)}";

  # Each of `words` in the failures of `evaluated`, which fails.
  failsNaming =
    what: evaluated: words:
    let
      failures = toString (failuresOf evaluated);
    in
    t.expect (failuresOf evaluated != [ ]) "${what} evaluates"
    ++ lib.concatMap (
      word: t.expect (lib.hasInfix word failures) "the failure of ${what} names no ${word}: ${failures}"
    ) words;

  enabledOf = readOf (config: config.services.boomdrive.caches.enable);
  dirOf = readOf (config: config.services.boomdrive.caches.dir);

  # `evaluated`'s switch is `expected`.
  switched =
    what: evaluated: expected:
    let
      read = enabledOf evaluated;
    in
    t.expect (read == expected)
      "${what} has services.boomdrive.caches.enable ${builtins.toJSON read}, not ${builtins.toJSON expected}";

  kept =
    platform:
    { system, ... }:
    let
      what = "a ${platform} system with the runner";
      evaluated = system { };
    in
    failsNone what evaluated ++ switched what evaluated true;

  ownCaches =
    platform:
    { system, ... }:
    switched "a ${platform} system with the runner and the caches off" (system {
      services.boomdrive.caches.enable = false;
    }) false;

  noRunnerOrSluice =
    platform:
    { system, without, ... }:
    switched "a ${platform} system with sluice's module and no runner" (without { }) false
    ++ switched "a ${platform} system with the runner and no sluice package" (system {
      services.sluice.package = null;
    }) false;

  folder =
    platform: expected:
    let
      read = dirOf (platforms.${platform}.system { });
    in
    t.expect (read == expected)
      "the ${platform} system's services.boomdrive.caches.dir is ${builtins.toJSON read}, not ${expected}";

  # A folder whose places' socket's path is 104 bytes, one more than a
  # socket's path holds, and a folder named by a relative path (design
  # Decision 6).
  tooDeep =
    platform:
    { system, home, ... }:
    let
      socket = "/sccache-places.sock";
      dir = home + "/" + lib.fixedWidthString (104 - builtins.stringLength (home + "/" + socket)) "d" "";
    in
    failsNaming "a ${platform} system whose caches' folder is ${dir}" (system {
      services.boomdrive.caches.dir = dir;
    }) [ "services.boomdrive.caches.dir" ]
    ++ failsNaming "a ${platform} system whose caches' folder is caches/boomdrive" (system {
      services.boomdrive.caches.dir = "caches/boomdrive";
    }) [ "services.boomdrive.caches.dir" ];
in
onEach "The caches kept with the runner" kept
// onEach "A host that keeps its caches its own" ownCaches
// onEach "No caches without the runner or sluice" noRunnerOrSluice
// onEach "A folder too deep for a socket" tooDeep
// {
  "The folder on nix-darwin" = folder "nix-darwin" "/Users/alice/Library/Caches/boomdrive";
  "The folder on NixOS" = folder "NixOS" "/home/alice/.cache/boomdrive";
}
