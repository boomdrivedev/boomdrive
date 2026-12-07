# shellcheck shell=sh
# The places' compiler cache server lists the compiler cache again
# (the-places-compiler-cache-server-starts-again-when-no-compile-runs-through-it;
# a-places-checks-share-the-hosts-caches-with-the-merge-queue). Each
# platform's job `boomdrive-sccache-places-refresh` runs it every five
# minutes, as the set's user, by /bin/sh, with six arguments: flock,
# sccache, socat, the places' lock, the places' socket and the most
# seconds it waits for the lock.
#
# sccache lists its folder once, at a server's first lookup, and later
# finds only the entries that it wrote itself. So the places' server,
# which writes none, finds nothing that the queue's server wrote after
# that lookup, and a server started again lists the folder again. Each
# compile through the places' server holds the places' lock shared, by
# rustc's wrapper that the login lines name, from before it reaches the
# server until it ends. The script waits for the lock exclusive, so it
# never stops the server under a compile, and gives its wait up after
# the seconds it is given, its job's bound well above them
# (each-interval-job-of-the-set-ends-a-run-at-its-bound): it ends then,
# having stopped nothing, and the next interval waits again. Holding the
# lock, it stops the places' server with sccache's own `--stop-server`,
# and the service manager starts the server again. It lets the lock go
# only once a server answers on the socket again, or a minute after the
# stop, so a compile that came meanwhile, which waits for the lock, never
# finds the socket without a server and starts one of its own. From the
# lock on it ignores TERM, which its job's bound ends a run with, so the
# bound never cuts the stop and the start again short: the job's grace is
# longer than that minute. It stops no other server, the queue's among
# them. Each line it says starts with the time.
set -eu

flock=$1
sccache=$2
socat=$3
lock=$4
socket=$5
wait=$6

say() {
  echo "$(date -u +%Y-%m-%dT%H:%M:%SZ) $*"
}

# The lock, on a descriptor of this shell's own, so this shell holds it
# until it ends, and each command it runs holds it with it.
exec 9>>"$lock"
taken=0
"$flock" -w "$wait" -E 75 -x 9 || taken=$?
if [ "$taken" -eq 75 ]; then
  say "compiles held the places' lock for $wait seconds, so the refresh gives up its wait and stops nothing"
  exit 0
elif [ "$taken" -ne 0 ]; then
  exit "$taken"
fi
trap '' TERM

if ! SCCACHE_SERVER_UDS=$socket "$sccache" --stop-server >/dev/null 2>&1; then
  say "no compiler cache server answers on $socket, so none is started again"
  exit 0
fi

# sccache closes its socket's listener when it takes the stop, before its
# answer reaches its client, so a server that answers after the stop is
# the one that the service manager started again. The first try waits a
# second, and the script gives up after a minute.
tries=0
while :; do
  sleep 1
  if "$socat" -u OPEN:/dev/null "UNIX-CONNECT:$socket" 2>/dev/null; then
    say "the places' compiler cache server started again on $socket, and lists the compiler cache again at its first lookup"
    exit 0
  fi
  tries=$((tries + 1))
  if [ "$tries" -ge 60 ]; then
    say "no compiler cache server answered on $socket within a minute of the stop" >&2
    exit 1
  fi
done
