# The host's check caches
# (a-places-checks-share-the-hosts-caches-with-the-merge-queue), shared by
# both platforms as claude-code.nix is. `module`, which darwin.nix and
# nixos.nix import with the set's user's home and their own default
# folder, declares `services.boomdrive.caches`: `enable`, on by default
# with the set's switch and sluice's module on with a package, a host's own
# value winning; `dir`, the folder under the set's user's home that holds
# the compiler cache, `<dir>/sccache`, and beside it the sockets of its
# two servers and the places' lock; `sccache.package`, the system's
# `pkgs.sccache` by default; and `sccache.size`, the most the compiler
# cache holds. With the caches on, a `dir` that is not absolute, or whose
# sockets' paths are longer than a socket's path holds on macOS, fails
# evaluation. `serversOf` gives, from the option's value, each compiler
# cache server's environment and program, from which darwin.nix declares
# a launchd user agent and nixos.nix a systemd user service of each name.
# `refreshOf` gives the program of the places' server's refresh, which
# darwin.nix runs as a launchd user agent and nixos.nix as a systemd user
# service on a timer of its own, every `refreshSeconds`, each run ended at
# `refreshBound` (interval.nix). With the caches
# on, the module adds sluice's three `[[caches]]` entries, `entriesOf`'s,
# the compiler cache's, moon's and Nix's, to
# `services.sluice.settings.caches` at the module's normal priority, so a
# host's own entries merge beside them, and fails evaluation where
# another entry sets a variable that the set's entries set, naming the
# variable and the switch. It puts the login lines of caches.sh in
# `environment.extraInit`, after the four variables they read, so every
# login of the set's user reads both caches and writes neither, each
# compile through `wrapperOf`'s wrapper. This file writes nothing.
{ lib }:
let
  inherit (lib) mkOption types;

  # The most bytes a socket's path holds: macOS's `sun_path` of 104, less
  # its end byte.
  socketBytes = 103;

  # The compiler cache, its two servers' sockets and the places' lock,
  # beside it and not in it, so sccache's folder holds only its entries.
  pathsOf = dir: {
    sccache = "${dir}/sccache";
    queue = "${dir}/sccache-queue.sock";
    places = "${dir}/sccache-places.sock";
    lock = "${dir}/sccache-places.lock";
  };

  # How often the places' server's refresh runs: every five minutes, so
  # the places' server finds an entry within ten minutes of its write
  # where no compile holds it longer
  # (the-places-compiler-cache-server-starts-again-when-no-compile-runs-through-it).
  refreshSeconds = 300;

  # The most the refresh waits for the places' lock before it gives up and
  # stops nothing: twice the longest wait in deneb's log of the refresh,
  # about a minute, from 2026-12-05 to 2026-12-07. The next interval waits
  # again.
  refreshWaitSeconds = 120;

  # The refresh's bound (interval.nix;
  # each-interval-job-of-the-set-ends-a-run-at-its-bound): its wait, then
  # the minute at most that it holds the lock from the stop, with room, so
  # it ends an ordinary run of none; deneb's log's longest was 84 seconds.
  # The grace is longer than that minute, over which the refresh ignores
  # TERM, so the bound never cuts the stop and the start again short.
  refreshBound = {
    seconds = 240;
    grace = 90;
  };

  # Twice an sccache size as sccache reads it, digits with a unit of K, M,
  # G or T or none. Another value stays as it is, which sccache reads as
  # it reads the queue's.
  twice =
    size:
    let
      parts = builtins.match "([0-9]+)([KkMmGgTt]?)" size;
    in
    if parts == null then
      size
    else
      toString (2 * lib.toIntBase10 (builtins.head parts)) + builtins.elemAt parts 1;

  # Each compiler cache server's job, by name: the queue's, which reads and
  # writes the compiler cache for sluice's runs, and the places', which only
  # reads it for every login of the set's user. Each runs in the foreground
  # of its job, kept by the service manager, so no process of it runs
  # detached (nothing-detached) and no client starts one, and never stops
  # for idling. Its program makes the compiler cache where it is missing,
  # removes a socket left at its path by a server that ended, and holds the
  # job's own process by exec; the environment gives the rest. The queue's
  # server keeps the compiler cache to its size. sccache's listing of its
  # folder removes the oldest entries past a server's size, so the places'
  # server takes twice the queue's, and its listing removes none of the
  # entries that the queue's server keeps, those it adds and drops while the
  # listing runs among them.
  serversOf =
    caches:
    let
      paths = pathsOf caches.dir;
      both = {
        SCCACHE_START_SERVER = "1";
        SCCACHE_NO_DAEMON = "1";
        SCCACHE_IDLE_TIMEOUT = "0";
        SCCACHE_DIR = paths.sccache;
      };
      program =
        ''mkdir -p "$SCCACHE_DIR" && if [ -S "$SCCACHE_SERVER_UDS" ]; then rm -f "$SCCACHE_SERVER_UDS"; fi && exec ''
        + lib.escapeShellArg (lib.getExe' caches.sccache.package "sccache");
    in
    {
      boomdrive-sccache-queue = {
        description = "Boomdrive's compiler cache server for the merge queue, which reads and writes the host's compiler cache";
        environment = both // {
          SCCACHE_SERVER_UDS = paths.queue;
          SCCACHE_LOCAL_RW_MODE = "READ_WRITE";
          SCCACHE_CACHE_SIZE = caches.sccache.size;
        };
        inherit program;
      };
      boomdrive-sccache-places = {
        description = "Boomdrive's compiler cache server for the places, which only reads the host's compiler cache";
        environment = both // {
          SCCACHE_SERVER_UDS = paths.places;
          SCCACHE_LOCAL_RW_MODE = "READ_ONLY";
          SCCACHE_CACHE_SIZE = twice caches.sccache.size;
        };
        inherit program;
      };
    };

  # The places' server's refresh, caches-refresh.sh, which waits until no
  # compile runs through the places' server, `refreshWaitSeconds` at most,
  # stops it, and waits for the service manager to start it again, so the
  # new server lists the compiler cache again at its first lookup and
  # finds what the queue's server wrote since
  # (the-places-compiler-cache-server-starts-again-when-no-compile-runs-through-it).
  # It stops no other server, the queue's among them.
  refreshOf =
    { caches, pkgs }:
    let
      paths = pathsOf caches.dir;
    in
    {
      description = "Boomdrive's refresh of the places' compiler cache server, which starts it again once no compile runs through it, so it finds what the queue's server wrote";
      program = lib.escapeShellArgs [
        "exec"
        "/bin/sh"
        "${./caches-refresh.sh}"
        (lib.getExe' pkgs.flock "flock")
        (lib.getExe' caches.sccache.package "sccache")
        (lib.getExe' pkgs.socat "socat")
        paths.lock
        paths.places
        (toString refreshWaitSeconds)
      ];
    };

  # rustc's wrapper in every login of the set's user: the package's sccache,
  # run while it holds the places' lock shared, so the refresh never stops
  # the places' server under a compile. `-o` closes the lock's descriptor
  # in sccache, so a server that an sccache client starts never holds it.
  wrapperOf =
    { caches, pkgs }:
    pkgs.writeScript "boomdrive-sccache-places" ''
      #!/bin/sh
      exec ${
        lib.escapeShellArgs [
          (lib.getExe' pkgs.flock "flock")
          "-s"
          "-o"
          (pathsOf caches.dir).lock
          (lib.getExe' caches.sccache.package "sccache")
        ]
      } "$@"
    '';

  # sluice's entries, which every run of sluice, a candidate's or a
  # session's, gets exactly as written, so every such run reads and writes
  # the three caches: the compiler cache through the queue's server, moon's
  # shared worktree cache in moon's `read-write` mode, and Nix's. The first
  # two name every variable that the login lines set, so whatever
  # environment a run starts from, these decide where its caches are and
  # that it writes them. moon's `dir` is moon's own store where a toolchain
  # leaves moon's home where it is; sluice opens moon's store wherever moon
  # finds it.
  #
  # Nix's entry is its cache folder, which nix writes before it builds, the
  # fetcher cache among it, and the nix daemon's socket, through which nix
  # builds and fetches, so a check that runs nix in sluice's sandbox
  # builds: beyond its checkout and scratch, sluice's sandbox lets a run
  # write only the caches' `dir`s and reach only their `socket`s, wherever
  # each lies. It sets no variable, so nix finds both where it always does,
  # and a place's login reads and writes the folder as it always has. The
  # folder holds no check's result: its entries are Nix's own records of
  # what it fetched and evaluated, each by the content it names, and the
  # store, which only the daemon writes, holds what a build makes, so no
  # result of a place reaches a gate through it
  # (a-places-checks-share-the-hosts-caches-with-the-merge-queue).
  entriesOf =
    { caches, home }:
    let
      paths = pathsOf caches.dir;
    in
    [
      {
        dir = paths.sccache;
        socket = paths.queue;
        env = {
          RUSTC_WRAPPER = lib.getExe' caches.sccache.package "sccache";
          SCCACHE_DIR = paths.sccache;
          SCCACHE_SERVER_UDS = paths.queue;
          SCCACHE_LOCAL_RW_MODE = "READ_WRITE";
        };
      }
      {
        dir = "${home}/.moon/cache/shared";
        env = {
          MOON_CACHE_SHARED_WORKTREE_CACHE = "true";
          MOON_CACHE = "read-write";
        };
      }
      {
        dir = "${home}/.cache/nix";
        socket = nixDaemonSocket;
      }
    ];

  # The nix daemon's socket, where Nix's own configuration puts it on
  # nix-darwin and on NixOS alike, outside Nix's cache folder.
  nixDaemonSocket = "/nix/var/nix/daemon-socket/socket";

  # Each variable that sluice's entries and the login lines set, by the
  # cache whose entry sets it.
  variables = {
    RUSTC_WRAPPER = "compiler cache";
    SCCACHE_DIR = "compiler cache";
    SCCACHE_SERVER_UDS = "compiler cache";
    SCCACHE_LOCAL_RW_MODE = "compiler cache";
    MOON_CACHE = "moon cache";
    MOON_CACHE_SHARED_WORKTREE_CACHE = "moon cache";
  };

  # The login lines: the four variables caches.sh reads, then its text,
  # rustc's wrapper `wrapperOf`'s.
  linesOf =
    {
      caches,
      home,
      pkgs,
    }:
    let
      paths = pathsOf caches.dir;
    in
    ''
      boomdrive_caches_home=${lib.escapeShellArg home}
      boomdrive_caches_wrapper=${
        lib.escapeShellArg (wrapperOf {
          inherit caches pkgs;
        })
      }
      boomdrive_caches_dir=${lib.escapeShellArg paths.sccache}
      boomdrive_caches_socket=${lib.escapeShellArg paths.places}
    ''
    + builtins.readFile ./caches.sh;

  module =
    {
      home,
      dir,
      dirText,
    }:
    { config, pkgs, ... }:
    let
      cfg = config.services.boomdrive.caches;
      paths = pathsOf cfg.dir;
      sockets = [
        paths.queue
        paths.places
      ];
      entries = entriesOf {
        caches = cfg;
        inherit home;
      };

      # The host's own entries: each of sluice's caches but the set's, as
      # sluice's module merges them, `socket` and `env` null where unset.
      set = map (
        entry:
        {
          socket = null;
          env = null;
        }
        // entry
      ) entries;
      own = lib.filter (
        entry:
        !builtins.elem {
          inherit (entry) dir socket env;
        } set
      ) config.services.sluice.settings.caches;

      # No entry of the host's own sets `variable`: a second definition
      # would leave the winner to the order of the entries, which no host
      # reads.
      notOwn = variable: cache: {
        assertion = !lib.any (entry: entry.env != null && entry.env ? ${variable}) own;
        message = "services.sluice.settings.caches holds an entry of the host's own whose env sets ${variable}, which the set's entry for the host's ${cache} sets: with services.boomdrive.caches.enable on, the set keeps the host's compiler cache and moon cache, and every run of sluice writes them. Drop that entry, or set services.boomdrive.caches.enable = false to keep both caches the host's own.";
      };
    in
    {
      _file = ./caches.nix;

      options.services.boomdrive.caches = {
        enable = mkOption {
          type = types.bool;
          default =
            config.services.boomdrive.enable
            && config.services.sluice.enable
            && config.services.sluice.package != null;
          defaultText = lib.literalExpression "config.services.boomdrive.enable && config.services.sluice.enable && config.services.sluice.package != null";
          example = false;
          description = ''
            Whether the set keeps the host's check caches: two sccache
            servers over one compiler cache, `<dir>/sccache`, run by the
            host's service manager as the set's user, the merge queue's,
            which reads and writes it, and the places', which only reads
            it; sluice's `[[caches]]` entries for that cache, for moon's and
            for Nix's, `~/.cache/nix` with the nix daemon's socket, through
            `services.sluice.settings.caches`, which every run of sluice
            writes; and lines in every login's environment, which
            point the checks run outside sluice at both caches to read and
            write none of them. On by default with the set's switch and sluice's
            module on with a package. Set it `false` to keep the host's
            compiler cache and moon's cache the host's own.
          '';
        };

        dir = mkOption {
          type = types.str;
          default = dir;
          defaultText = dirText;
          example = "/var/cache/boomdrive";
          description = ''
            The folder of the host's check caches, an absolute path: the
            compiler cache, `<dir>/sccache`, and beside it the sockets of
            its servers, `<dir>/sccache-queue.sock` and
            `<dir>/sccache-places.sock`. A socket's path holds at most 103
            bytes, so a folder whose sockets' paths are longer fails
            evaluation. Under the set's user's home by default:
            `~/Library/Caches/boomdrive` on nix-darwin and
            `~/.cache/boomdrive` on NixOS.
          '';
        };

        sccache = {
          package = mkOption {
            type = types.package;
            default = pkgs.sccache;
            defaultText = lib.literalExpression "pkgs.sccache";
            description = "The sccache that runs both compiler cache servers and that every client of theirs runs as rustc's wrapper.";
          };

          size = mkOption {
            type = types.str;
            default = "20G";
            example = "50G";
            description = "The most the compiler cache holds, sccache's own `SCCACHE_CACHE_SIZE`, which the merge queue's server keeps it to.";
          };
        };
      };

      config = lib.mkIf cfg.enable {
        services.sluice.settings.caches = entries;
        environment.extraInit = linesOf {
          caches = cfg;
          inherit home pkgs;
        };

        # The folder named by its absolute path, with room for each socket's
        # path.
        assertions = [
          {
            assertion = lib.hasPrefix "/" cfg.dir;
            message = "services.boomdrive.caches.dir is ${builtins.toJSON cfg.dir}, which is not an absolute path: name the folder of the host's check caches by its absolute path, or set services.boomdrive.caches.enable = false.";
          }
          {
            assertion = lib.all (socket: builtins.stringLength socket <= socketBytes) sockets;
            message = "services.boomdrive.caches.dir is ${builtins.toJSON cfg.dir}, whose compiler cache socket ${paths.places} is longer than ${toString socketBytes} bytes, the most a socket's path holds on macOS: name a shorter folder in services.boomdrive.caches.dir.";
          }
        ]
        ++ lib.mapAttrsToList notOwn variables;
      };
    };
in
{
  inherit
    entriesOf
    linesOf
    module
    pathsOf
    refreshBound
    refreshOf
    refreshSeconds
    refreshWaitSeconds
    serversOf
    wrapperOf
    ;
}
