# The service-modules spec's cases on the host's check caches (design
# Decisions 3 to 6 of the change
# an-agents-checks-share-the-hosts-caches-with-the-merge-queue): the
# switch, `services.boomdrive.caches.enable`, the caches' folder, the
# two compiler cache servers' jobs, sluice's `[[caches]]` entries and the
# refusal of a host's own entry for them and the login lines, read from
# each platform's system, none of them with the switch off, and README's
# example of them, examples/caches.nix. Each case runs on nix-darwin and on NixOS,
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
      dir = "/Users/alice/Library/Caches/boomdrive";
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
      dir = "/home/alice/.cache/boomdrive";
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

  # A server's job named `name` in `evaluated`, as each platform declares
  # it, or null where it declares none: its unit, its program and its
  # `SCCACHE_` variables.
  jobOf =
    platform: evaluated: name:
    let
      inherit (evaluated) config;
      unit =
        if platform == "nix-darwin" then
          config.launchd.user.agents.${name}.serviceConfig or null
        else
          config.systemd.user.services.${name} or null;
      environment =
        if platform == "nix-darwin" then unit.EnvironmentVariables or { } else unit.environment;
    in
    if unit == null then
      null
    else
      {
        inherit unit;
        program = if platform == "nix-darwin" then lib.elemAt unit.ProgramArguments 2 else unit.script;
        sccache = lib.filterAttrs (variable: _: lib.hasPrefix "SCCACHE_" variable) environment;
      };

  # The `SCCACHE_` variables of a server on the socket `socket` in the mode
  # `mode`, with `more` (design Decision 3).
  serverOf =
    dir: socket: mode: more:
    {
      SCCACHE_START_SERVER = "1";
      SCCACHE_NO_DAEMON = "1";
      SCCACHE_IDLE_TIMEOUT = "0";
      SCCACHE_DIR = "${dir}/sccache";
      SCCACHE_SERVER_UDS = "${dir}/${socket}";
      SCCACHE_LOCAL_RW_MODE = mode;
    }
    // more;

  # The job `name` of `evaluated` runs the package's sccache by exec, after
  # making the compiler cache and removing a socket left at its path, with
  # the `SCCACHE_` variables `expected`, waiting for /nix/store on
  # nix-darwin.
  runs =
    platform: evaluated: name: expected:
    let
      job = jobOf platform evaluated name;
      what = "the ${platform} system's ${name}";
      sccache = lib.getExe' evaluated.pkgs.sccache "sccache";
      program = builtins.unsafeDiscardStringContext job.program;
    in
    if job == null then
      [ "the ${platform} system declares no ${name}" ]
    else
      lib.concatMap
        (words: t.expect (lib.hasInfix words program) "${what}'s program ${program} holds no `${words}`")
        [
          ''mkdir -p "$SCCACHE_DIR"''
          ''if [ -S "$SCCACHE_SERVER_UDS" ]; then rm -f "$SCCACHE_SERVER_UDS"; fi''
        ]
      ++ t.expect (lib.hasSuffix "exec ${sccache}" program) "${what}'s program ${program} does not end by exec of ${sccache}"
      ++ t.expect (
        platform != "nix-darwin"
        ||
          lib.hasPrefix "/bin/wait4path /nix/store && " program
          &&
            lib.take 2 job.unit.ProgramArguments == [
              "/bin/sh"
              "-c"
            ]
      ) "${what}'s program ${program} does not wait for /nix/store by /bin/sh"
      ++
        t.expect (job.sccache == expected)
          "${what}'s SCCACHE_ variables are ${builtins.toJSON job.sccache}, not ${builtins.toJSON expected}";

  queueOf = dir: serverOf dir "sccache-queue.sock" "READ_WRITE" { SCCACHE_CACHE_SIZE = "20G"; };

  queueOnDarwin =
    let
      evaluated = t.darwinSystem { };
      job = jobOf "nix-darwin" evaluated "boomdrive-sccache-queue";
    in
    failsNone "the nix-darwin system with the runner" evaluated
    ++ runs "nix-darwin" evaluated "boomdrive-sccache-queue" (queueOf platforms."nix-darwin".dir)
    ++ t.expect (
      job != null && job.unit.RunAtLoad or false && job.unit.KeepAlive or false
    ) "the nix-darwin system's boomdrive-sccache-queue is not run at load and kept alive";

  queueOnNixos =
    let
      evaluated = t.nixosSystem { };
      job = jobOf "NixOS" evaluated "boomdrive-sccache-queue";
    in
    failsNone "the NixOS system with the runner" evaluated
    ++ runs "NixOS" evaluated "boomdrive-sccache-queue" (queueOf platforms.NixOS.dir)
    ++ t.expect (
      job != null && builtins.elem "default.target" job.unit.wantedBy
    ) "the NixOS system's boomdrive-sccache-queue is not wanted by default.target"
    ++ t.expect (
      job != null && job.unit.unitConfig.ConditionUser or null == "alice"
    ) "the NixOS system's boomdrive-sccache-queue is not for alice alone"
    ++ t.expect (
      job != null && job.unit.serviceConfig.Restart or null == "always"
    ) "the NixOS system's boomdrive-sccache-queue is not restarted always";

  places =
    platform:
    { system, dir, ... }:
    runs platform (system { }) "boomdrive-sccache-places" (
      serverOf dir "sccache-places.sock" "READ_ONLY" { }
    );

  # sluice's caches in `evaluated`, each entry as sluice's module merges
  # it, or the string "unread".
  cachesOf = readOf (config: config.services.sluice.settings.caches);

  # The set's two entries, as sluice's module merges them (design Decision
  # 5).
  compilerOf = evaluated: dir: {
    dir = "${dir}/sccache";
    socket = "${dir}/sccache-queue.sock";
    env = {
      RUSTC_WRAPPER = lib.getExe' evaluated.pkgs.sccache "sccache";
      SCCACHE_DIR = "${dir}/sccache";
      SCCACHE_SERVER_UDS = "${dir}/sccache-queue.sock";
      SCCACHE_LOCAL_RW_MODE = "READ_WRITE";
    };
  };
  moonOf = home: {
    dir = "${home}/.moon/cache/shared";
    socket = null;
    env = {
      MOON_CACHE_SHARED_WORKTREE_CACHE = "true";
      MOON_CACHE = "read-write";
    };
  };

  # sluice's caches in `evaluated` hold `entry`.
  holds =
    what: evaluated: entry:
    let
      read = cachesOf evaluated;
    in
    t.expect (
      builtins.isList read && builtins.elem entry read
    ) "${what}'s sluice caches ${builtins.toJSON read} hold no ${builtins.toJSON entry}";

  compilerEntry =
    platform:
    { system, dir, ... }:
    let
      evaluated = system { };
    in
    holds "the ${platform} system" evaluated (compilerOf evaluated dir);

  moonEntry =
    platform:
    { system, home, ... }:
    holds "the ${platform} system" (system { }) (moonOf home);

  # A host's own cache, beside the set's two.
  cargo = {
    dir = "/home/alice/.cargo";
    socket = null;
    env = { };
  };
  beside =
    platform:
    {
      system,
      dir,
      home,
      ...
    }:
    let
      what = "the ${platform} system with a cache of its own";
      evaluated = system { services.sluice.settings.caches = [ { inherit (cargo) dir env; } ]; };
      read = cachesOf evaluated;
    in
    failsNone what evaluated
    ++ lib.concatMap (holds what evaluated) [
      cargo
      (compilerOf evaluated dir)
      (moonOf home)
    ]
    ++ t.expect (
      builtins.isList read && builtins.length read == 3
    ) "${what}'s sluice caches are ${builtins.toJSON read}, not its own and the set's two";

  # A host's own entry whose `env` sets `variable`, refused with the
  # caches on (design Decision 5).
  ownEntry = variable: {
    dir = "/home/alice/.cache/own";
    env.${variable} = "own";
  };
  refuses =
    variable: platform:
    { system, ... }:
    failsNaming "a ${platform} system with an entry of its own setting ${variable}"
      (system { services.sluice.settings.caches = [ (ownEntry variable) ]; })
      [
        variable
        "services.boomdrive.caches.enable"
      ];

  switchedOff =
    platform:
    { system, ... }:
    let
      what = "a ${platform} system with the caches off and an entry of its own setting RUSTC_WRAPPER";
      evaluated = system {
        services = {
          boomdrive.caches.enable = false;
          sluice.settings.caches = [ (ownEntry "RUSTC_WRAPPER") ];
        };
      };
      read = cachesOf evaluated;
      expected = [ ({ socket = null; } // ownEntry "RUSTC_WRAPPER") ];
    in
    failsNone what evaluated
    ++ t.expect (
      read == expected
    ) "${what} has sluice caches ${builtins.toJSON read}, not its own entry alone";

  # README's example, beside the set's modules (record 0049).
  example =
    platform:
    {
      system,
      dir,
      home,
      ...
    }:
    let
      what = "a ${platform} system of examples/caches.nix";
      evaluated = system (import ./examples/caches.nix);
      queue = jobOf platform evaluated "boomdrive-sccache-queue";
      size = if queue == null then null else queue.sccache.SCCACHE_CACHE_SIZE or null;
      read = cachesOf evaluated;
    in
    failsNone what evaluated
    ++ switched what evaluated true
    ++ t.expect (
      size == "50G"
    ) "${what}'s queue's server keeps the compiler cache to ${builtins.toJSON size}, not 50G"
    ++ lib.concatMap (holds what evaluated) [
      {
        dir = "~/.cargo/registry";
        socket = null;
        env = null;
      }
      (compilerOf evaluated dir)
      (moonOf home)
    ]
    ++ t.expect (
      builtins.isList read && builtins.length read == 3
    ) "${what}'s sluice caches are ${builtins.toJSON read}, not its own and the set's two";

  # The login lines in `evaluated`'s `environment.extraInit`: the four
  # variables caches.sh reads, then its text (design Decision 4).
  inLogins =
    platform:
    {
      system,
      dir,
      home,
      ...
    }:
    let
      evaluated = system { };
      extraInit = builtins.unsafeDiscardStringContext evaluated.config.environment.extraInit;
      sccache = builtins.unsafeDiscardStringContext (lib.getExe' evaluated.pkgs.sccache "sccache");
      lines = ''
        boomdrive_caches_home=${home}
        boomdrive_caches_sccache=${sccache}
        boomdrive_caches_dir=${dir}/sccache
        boomdrive_caches_socket=${dir}/sccache-places.sock
      ''
      + builtins.readFile ../modules/caches.sh;
    in
    t.expect (lib.hasInfix lines extraInit) "the ${platform} system's environment.extraInit holds no lines of caches.sh after ${home}, ${sccache}, ${dir}/sccache and ${dir}/sccache-places.sock: ${extraInit}";

  # With the switch off, no server's job, no entry of the set's in sluice's
  # caches and no login line of the caches.
  off =
    platform:
    {
      system,
      dir,
      home,
      ...
    }:
    let
      what = "a ${platform} system with the caches off";
      evaluated = system { services.boomdrive.caches.enable = false; };
      read = cachesOf evaluated;
      extraInit = builtins.unsafeDiscardStringContext evaluated.config.environment.extraInit;
    in
    failsNone what evaluated
    ++
      lib.concatMap (name: t.expect (jobOf platform evaluated name == null) "${what} declares ${name}")
        [
          "boomdrive-sccache-queue"
          "boomdrive-sccache-places"
        ]
    ++ t.expect (
      read == null
      ||
        builtins.isList read
        && !builtins.elem (compilerOf evaluated dir) read
        && !builtins.elem (moonOf home) read
    ) "${what} has sluice caches ${builtins.toJSON read}, holding an entry of the set's"
    ++
      lib.concatMap
        (
          variable:
          t.expect (
            !lib.hasInfix variable extraInit
          ) "${what}'s environment.extraInit names ${variable}: ${extraInit}"
        )
        [
          "SCCACHE_"
          "MOON_CACHE"
        ];
in
onEach "The caches kept with the runner" kept
// onEach "A host that keeps its caches its own" ownCaches
// onEach "No caches without the runner or sluice" noRunnerOrSluice
// onEach "A folder too deep for a socket" tooDeep
// onEach "The places' server" places
// onEach "The compiler cache's entry" compilerEntry
// onEach "moon's cache's entry" moonEntry
// onEach "A host's other caches beside the set's" beside
// onEach "A host's own compiler cache" (refuses "RUSTC_WRAPPER")
// onEach "A host's own moon cache" (refuses "MOON_CACHE_SHARED_WORKTREE_CACHE")
// onEach "The host's own caches with the switch off" switchedOff
// onEach "The example evaluates" example
// onEach "The lines in every login" inLogins
// onEach "The caches off" off
// {
  "The queue's server on nix-darwin" = queueOnDarwin;
  "The queue's server on NixOS" = queueOnNixos;
  "The folder on nix-darwin" = folder "nix-darwin" "/Users/alice/Library/Caches/boomdrive";
  "The folder on NixOS" = folder "NixOS" "/home/alice/.cache/boomdrive";
}
