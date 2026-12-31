# The cases on the bound of each interval job of the set
# (each-interval-job-of-the-set-ends-a-run-at-its-bound): every job of the
# set's, named `boomdrive-*`, that the service manager starts on a timer,
# its places' server's refresh and millpond's tick among them, and any
# later one, ends a run at its bound. On nix-darwin, launchd starts it at
# `StartInterval` or `StartCalendarInterval`, and its program is
# interval-bound.sh's lines, held in its plist, run by /bin/sh with its
# name, its bound, its grace and its line. On NixOS, a timer starts its
# service, whose run systemd's own limit ends. interval-bound.sh's cases
# hold what the lines do.
t:
let
  inherit (t) lib;

  # A system with the set's switch, its check caches and a drive millpond
  # ticks, so it declares each interval job the set has.
  # Its millpond has no `millpond host`, which takes the tick's place.
  given =
    { pkgs, ... }:
    {
      services.boomdrive.millpond = {
        package = pkgs.runCommand "own-millpond" { version = "0.5.0"; } "mkdir -p $out/bin";
        drives = [ "home" ];
      };
    };
  darwin = t.darwinSystem given;
  nixos = t.nixosSystem given;

  ours = lib.filterAttrs (name: _: lib.hasPrefix "boomdrive-" name);

  # A whole number of seconds above zero, as the bound's lines read one.
  seconds = word: builtins.match "[1-9][0-9]*" word != null;

  # Each of the set's launchd jobs that launchd starts on a timer, by its
  # name, with what fails of its bound.
  darwinJobs =
    let
      inherit (darwin.config) launchd;
      timed =
        job:
        job.serviceConfig.StartInterval or null != null
        || job.serviceConfig.StartCalendarInterval or null != null;
    in
    lib.filterAttrs (_: timed) (ours (launchd.user.agents // launchd.agents // launchd.daemons));
  darwinBound =
    name: job:
    let
      arguments = map builtins.unsafeDiscardStringContext (job.serviceConfig.ProgramArguments or [ ]);
    in
    t.expect
      (
        builtins.length arguments == 7
        &&
          lib.take 4 arguments == [
            "/bin/sh"
            "-c"
            (builtins.readFile ../modules/interval-bound.sh)
            name
          ]
        && seconds (lib.elemAt arguments 4)
        && seconds (lib.elemAt arguments 5)
      )
      "${name} is started on a timer, and its program is ${builtins.toJSON arguments}, not its line under the bound's lines with its name, its bound and its grace";

  # Each service of the set's that a timer of the set's starts, by its
  # name, with what fails of its bound.
  nixosJobs =
    let
      inherit (nixos.config) systemd;
      startedBy =
        services: timers:
        lib.mapAttrs' (
          name: timer:
          let
            unit = lib.removeSuffix ".service" (timer.timerConfig.Unit or "${name}.service");
          in
          lib.nameValuePair unit (services.${unit} or null)
        ) (ours timers);
    in
    startedBy systemd.user.services systemd.user.timers // startedBy systemd.services systemd.timers;
  nixosBound =
    name: service:
    let
      start = service.serviceConfig.TimeoutStartSec or null;
      stop = service.serviceConfig.TimeoutStopSec or null;
      inSeconds = value: value != null && builtins.match "[1-9][0-9]*s" (toString value) != null;
    in
    t.expect (service != null) "a timer of the set's starts ${name}, which no service of the set's is"
    ++
      t.expect (service == null || inSeconds start && inSeconds stop)
        "${name} is started by a timer, and systemd ends its run at ${builtins.toJSON start} with a grace of ${builtins.toJSON stop}, not at a bound in seconds with a grace in seconds";

  # The two jobs the set has at least, so neither case passes on none.
  known = [
    "boomdrive-millpond-tick"
    "boomdrive-sccache-places-refresh"
  ];
  holdsKnown =
    platform: jobs:
    lib.concatMap (
      name: t.expect (jobs ? ${name}) "the ${platform} system declares no interval job ${name}"
    ) known;
in
{
  "Each interval job of the set ends a run at its bound on nix-darwin" =
    holdsKnown "nix-darwin" darwinJobs ++ lib.concatLists (lib.mapAttrsToList darwinBound darwinJobs);

  "Each interval job of the set ends a run at its bound on NixOS" =
    holdsKnown "NixOS" nixosJobs ++ lib.concatLists (lib.mapAttrsToList nixosBound nixosJobs);
}
