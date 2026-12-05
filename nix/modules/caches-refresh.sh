# shellcheck shell=sh
# The places' compiler cache server lists the compiler cache again (design
# Decisions 1 to 3 of the change
# the-places-cache-server-sees-the-queues-writes;
# a-places-checks-share-the-hosts-caches-with-the-merge-queue). Each
# platform's job `boomdrive-sccache-places-refresh` runs it every five
# minutes, as the set's user, by /bin/sh, with five arguments: flock,
# sccache, socat, the places' lock and the places' socket.
#
# sccache lists its folder once, at a server's first lookup, and later
# finds only the entries that it wrote itself. So the places' server,
# which writes none, finds nothing that the queue's server wrote after
# that lookup, and a server started again lists the folder again. Each
# compile through the places' server holds the places' lock shared, by
# rustc's wrapper that the login lines name, from before it reaches the
# server until it ends. The script waits for the lock exclusive, for as
# long as any compile holds it, so it never stops the server under a
# compile. Holding it, it stops the places' server with sccache's own
# `--stop-server`, and the service manager starts the server again. It
# lets the lock go only once a server answers on the socket again, so a
# compile that came meanwhile, which waits for the lock, never finds the
# socket without a server and starts one of its own. It stops no other
# server, the queue's among them. Each line it says starts with the time.
set -eu

flock=$1
sccache=$2
socat=$3
lock=$4
socket=$5

say() {
  echo "$(date -u +%Y-%m-%dT%H:%M:%SZ) $*"
}

# The lock, on a descriptor of this shell's own, so this shell holds it
# until it ends, and each command it runs holds it with it.
exec 9>>"$lock"
"$flock" -x 9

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
