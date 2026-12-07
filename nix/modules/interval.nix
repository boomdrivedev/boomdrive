# The bound of each interval job of the set, a job the service manager
# starts on a timer and never twice at once
# (each-interval-job-of-the-set-ends-a-run-at-its-bound;
# an-interval-jobs-bound-is-kept-by-what-a-hang-cannot-hold): a run that
# passes its bound is ended, so the next interval starts a fresh run. A
# bound is `{ seconds, grace }`: the most a run takes, and how long its
# processes have to end once asked with TERM before they are killed. Each
# job's bound sits above its longest ordinary run, and its grace above the
# limit of any part of it that ignores TERM so as not to be cut short.
# millpond.nix and darwin.nix and nixos.nix declare each such job with
# these, and a later interval job takes them too. This file writes
# nothing.
{
  # On nix-darwin, the job's `ProgramArguments`: interval-bound.sh's lines
  # held in the job's own plist, so no program of the Nix store keeps the
  # bound, run by macOS's /bin/sh with the job's name, its bound, its grace
  # and its line, which interval-bound.sh runs by /bin/sh. launchd has no
  # bound on a run of its own.
  darwinArguments =
    {
      name,
      bound,
      line,
    }:
    [
      "/bin/sh"
      "-c"
      (builtins.readFile ./interval-bound.sh)
      name
      (toString bound.seconds)
      (toString bound.grace)
      line
    ];

  # On NixOS, systemd's own limit on a oneshot service's run: at
  # `seconds`, systemd writes that the start timed out in the job's journal
  # and sends TERM to every process of the service, then KILL to what is
  # left after `grace`.
  nixosServiceConfig = bound: {
    TimeoutStartSec = "${toString bound.seconds}s";
    TimeoutStopSec = "${toString bound.grace}s";
  };

  # The interval-bound.sh lines, which a case reads.
  lines = builtins.readFile ./interval-bound.sh;
}
