#!/bin/sh
# The places' server's refresh's cases
# (the-places-compiler-cache-server-starts-again-when-no-compile-runs-through-it),
# which nix/check.sh test runs beside the evaluated ones: each runs
# nix/modules/caches-refresh.sh by sh in a scratch folder of its own, with
# the flock the devenv shell pins, a fake sccache and a fake socat. The
# fake sccache says each stop with the socket it was given, and fails it
# where the case has no server. The fake socat says each try to reach the
# socket, and answers from the case's count of tries on. Each fake says too
# whether the places' lock was free to share as it ran. A compile is a
# holder of the lock shared, as rustc's wrapper holds it. It prints each
# failure as one line, nix: <case>: <what>, and nothing where every case
# holds.
set -eu

refresh=$(cd "$(dirname "$0")/../modules" && pwd)/caches-refresh.sh
scratch=$(mktemp -d)
compiles=
trap 'touch "$scratch"/*/release 2>/dev/null || true; rm -rf "$scratch"' EXIT
cases=0

if ! flock=$(command -v flock); then
  echo "nix: the places' server's refresh: no flock on PATH: the devenv shell pins it"
  exit 0
fi

# A case's folder, its lock, its socket and its fakes. `$1` is the try of
# the socket from which a server answers, `$2` the stop's exit, 0 where a
# server answers it.
fresh() {
  cases=$((cases + 1))
  dir=$scratch/$cases
  lock=$dir/places.lock
  socket=$dir/places.sock
  mkdir -p "$dir/bin"
  : >"$dir/said"
  cat >"$dir/bin/sccache" <<EOF
#!/bin/sh
if "$flock" -s -n "$lock" true; then held=free; else held=held; fi
echo "\$* \$SCCACHE_SERVER_UDS, the lock \$held" >>"$dir/said"
exit $2
EOF
  cat >"$dir/bin/socat" <<EOF
#!/bin/sh
if "$flock" -s -n "$lock" true; then held=free; else held=held; fi
echo "try \$3, the lock \$held" >>"$dir/said"
[ "\$(grep -c '^try ' "$dir/said")" -ge $1 ]
EOF
  chmod +x "$dir/bin/sccache" "$dir/bin/socat"
}

# The refresh, run by sh with the case's tools; its words go to
# `$dir/words`, and its exit to `$dir/exit`.
run() {
  if sh "$refresh" "$flock" "$dir/bin/sccache" "$dir/bin/socat" "$lock" "$socket" >"$dir/words" 2>&1; then
    echo 0 >"$dir/exit"
  else
    echo $? >"$dir/exit"
  fi
}

# A compile through the places' server: the lock held shared until the
# case releases it, its descriptor closed in what it runs, as the wrapper
# holds it. It returns once the lock is held.
compiling() {
  # shellcheck disable=SC2016 # the inner sh expands its own $1
  "$flock" -s -o "$lock" sh -c 'touch "$1/compiling"; while [ ! -e "$1/release" ]; do sleep 0.1; done' sh "$dir" &
  compiles="$compiles $!"
  while [ ! -e "$dir/compiling" ]; do sleep 0.1; done
}

# A failure of the case `$1` where `$2` is `$3`, not `$4`.
leaves() {
  if [ "$3" != "$4" ]; then
    echo "nix: $1: $2 $(printf '%s' "$3" | tr '\n' ' '), not $(printf '%s' "$4" | tr '\n' ' ')"
  fi
}

# The lock free to share once the refresh ended.
freed() {
  if ! "$flock" -s -n "$lock" true; then
    echo "nix: $1: the refresh ended holding the places' lock"
  fi
}

named="The refresh waits for each compile through the places' server"
fresh 1 0
compiling
run &
refreshing=$!
# A second for the refresh to stop the server under the compile, which it
# must not: a slow host only gives it less time to.
sleep 1
leaves "$named" "while a compile ran, the refresh said" "$(cat "$dir/said")" ""
touch "$dir/release"
wait "$refreshing"
leaves "$named" "the refresh said" "$(cat "$dir/said")" "--stop-server $socket, the lock held
try UNIX-CONNECT:$socket, the lock held"
leaves "$named" "the refresh exited" "$(cat "$dir/exit")" "0"
freed "$named"

named="The refresh holds the lock until a server answers again"
fresh 3 0
run
leaves "$named" "the refresh said" "$(cat "$dir/said")" "--stop-server $socket, the lock held
try UNIX-CONNECT:$socket, the lock held
try UNIX-CONNECT:$socket, the lock held
try UNIX-CONNECT:$socket, the lock held"
leaves "$named" "the refresh exited" "$(cat "$dir/exit")" "0"
freed "$named"

named="The refresh with no places' server"
fresh 1 2
run
leaves "$named" "the refresh said" "$(cat "$dir/said")" "--stop-server $socket, the lock held"
leaves "$named" "the refresh exited" "$(cat "$dir/exit")" "0"
if ! grep -q "no compiler cache server answers on $socket" "$dir/words"; then
  echo "nix: $named: the refresh said $(tr '\n' ' ' <"$dir/words"), not that no server answers on $socket"
fi
freed "$named"

for compile in $compiles; do
  wait "$compile" || true
done
