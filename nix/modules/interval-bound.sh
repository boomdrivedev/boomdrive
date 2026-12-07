# shellcheck shell=sh
# The bound of each interval job of the set on nix-darwin
# (each-interval-job-of-the-set-ends-a-run-at-its-bound). launchd keeps no
# bound on a run, and starts no run of a job while one runs, so a run that
# hangs holds its job for good. interval.nix puts these lines in the job's
# own plist, and launchd runs them by macOS's /bin/sh, the job's name as
# their name, with three arguments:
#
#   /bin/sh -c "<these lines>" <job> <bound> <grace> <line>
#
# They run the job's line by /bin/sh and wait for it. A run that ends
# within <bound> seconds ends them with its exit. Once <bound> seconds
# pass, they write one line with the time in the job's log, ask the run and
# each process under it to end with TERM, and give them <grace> seconds,
# as weir-bounded asks a try's group to end and gives it a grace; what is
# left then is killed, and they end, so launchd starts the next run at the
# next interval. A TERM from launchd, which stops the job, goes to the run
# and each process under it too. They run no program from the Nix store,
# only macOS's own, /bin/sh, /bin/sleep, /bin/date and /usr/bin/pgrep, so
# a hang of the job's programs, as macOS's scan holding one at
# _dyld_start, never holds them. A part of a job that must not be cut
# short ignores TERM, and its job's grace is longer than that part's own
# limit.

job=$0
bound=$1
grace=$2
line=$3

# The process `$1` and each process under it, a comma between each two,
# from their parents' links, a generation at a time; nothing where `$1`
# has ended. pgrep, not ps, which is setuid and which a sandbox, as
# sluice's that runs the cases, refuses.
under() {
  kill -0 "$1" 2>/dev/null || return 0
  all=$1
  parents=$1
  while children=$(/usr/bin/pgrep -d , -P "$parents"); do
    all=$all,$children
    parents=$children
  done
  echo "$all"
}

# Sends the signal `$1` to the process `$2` and each process under it.
send() {
  pids=$(under "$2")
  if [ -n "$pids" ]; then
    given=$IFS
    IFS=,
    # shellcheck disable=SC2086 # one process to a field
    kill -s "$1" $pids 2>/dev/null
    IFS=$given
  fi
}

# ALRM to these lines once `$1` seconds pass, from a timer that `send`
# ends with its sleep.
alarm() {
  (/bin/sleep "$1" && kill -s ALRM $$) &
  timer=$!
}

alarms=0
trap 'alarms=$((alarms + 1))' ALRM
trap 'send TERM "$run"; send TERM "$timer"; exit 143' TERM

/bin/sh -c "$line" &
run=$!
alarm "$bound"

# Each ALRM breaks the wait: the first is the bound, the second the end of
# the grace. A run that ended as the timer rang ends these lines with its
# own exit.
seen=0
while :; do
  wait "$run"
  status=$?
  if [ "$alarms" -eq "$seen" ]; then
    break
  fi
  seen=$alarms
  if ! kill -0 "$run" 2>/dev/null; then
    wait "$run"
    status=$?
    break
  fi
  if [ "$seen" -eq 1 ]; then
    echo "$(/bin/date -u +%Y-%m-%dT%H:%M:%SZ) boomdrive: $job ran past its bound of $bound seconds, so it is ended" >&2
    send TERM "$run"
    alarm "$grace"
  else
    send KILL "$run"
    exit 137
  fi
done
send TERM "$timer"
exit "$status"
