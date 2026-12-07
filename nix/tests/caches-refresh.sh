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
# holder of the lock shared, as rustc's wrapper holds it. The cases of its
# job's bound run it under nix/modules/interval-bound.sh as launchd runs
# it, by BOOMDRIVE_MAC_SH's bash 3.2.57 in POSIX mode where the devenv
# shell gives it (each-interval-job-of-the-set-ends-a-run-at-its-bound).
# It prints each failure as one line, nix: <case>: <what>, and nothing
# where every case holds.
set -eu

modules=$(cd "$(dirname "$0")/../modules" && pwd)
refresh=$modules/caches-refresh.sh
lines=$(cat "$modules/interval-bound.sh")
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

# The refresh, run by sh with the case's tools, waiting `$1` seconds at
# most for the lock, a minute where none is given; its words go to
# `$dir/words`, and its exit to `$dir/exit`.
run() {
  if sh "$refresh" "$flock" "$dir/bin/sccache" "$dir/bin/socat" "$lock" "$socket" "${1:-60}" >"$dir/words" 2>&1; then
    echo 0 >"$dir/exit"
  else
    echo $? >"$dir/exit"
  fi
}

# The refresh as its job runs it, under its bound's lines, with the bound
# `$1` and the grace `$2`, waiting a minute at most for the lock.
if [ -n "${BOOMDRIVE_MAC_SH:-}" ]; then
  bounded() { exec "$BOOMDRIVE_MAC_SH" --posix -c "$lines" "$@"; }
else
  bounded() { exec /bin/sh -c "$lines" "$@"; }
fi
runBounded() {
  if (bounded boomdrive-sccache-places-refresh "$1" "$2" "sh $refresh $flock $dir/bin/sccache $dir/bin/socat $lock $socket 60") >"$dir/words" 2>&1; then
    echo 0 >"$dir/exit"
  else
    echo $? >"$dir/exit"
  fi
}

# The ending's line in the refresh's words, as its job's bound says it.
ended() {
  grep -cE "^[0-9TZ:-]+ boomdrive: boomdrive-sccache-places-refresh ran past its bound of $1 seconds, so it is ended\$" "$dir/words" || :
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

# The compile let go after `$1` seconds at most, so a case whose refresh
# waits on fails and ends; `settled` stops the timer.
releaseAfter() {
  (sleep "$1" && touch "$dir/release") &
  releaser=$!
}
settled() {
  kill "$releaser" 2>/dev/null || :
  touch "$dir/release"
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

named="The refresh gives up its wait for the places' lock"
fresh 1 0
compiling
releaseAfter 30
run 1
settled
leaves "$named" "while a compile ran, the refresh said" "$(cat "$dir/said")" ""
leaves "$named" "the refresh exited" "$(cat "$dir/exit")" "0"
if ! grep -q "so the refresh gives up its wait and stops nothing" "$dir/words"; then
  echo "nix: $named: the refresh said $(tr '\n' ' ' <"$dir/words"), not that it gives up its wait"
fi

named="The bound ends a refresh that waits for the lock, which stops nothing"
fresh 1 0
compiling
releaseAfter 30
runBounded 1 30
settled
leaves "$named" "while a compile ran, the refresh said" "$(cat "$dir/said")" ""
leaves "$named" "the refresh's job exited" "$(cat "$dir/exit")" "143"
leaves "$named" "the lines of an ending in the refresh's log are" "$(ended 1)" "1"

named="The bound never cuts the stop and the start again short"
fresh 3 0
runBounded 1 60
leaves "$named" "the refresh said" "$(cat "$dir/said")" "--stop-server $socket, the lock held
try UNIX-CONNECT:$socket, the lock held
try UNIX-CONNECT:$socket, the lock held
try UNIX-CONNECT:$socket, the lock held"
leaves "$named" "the refresh's job exited" "$(cat "$dir/exit")" "0"
leaves "$named" "the lines of an ending in the refresh's log are" "$(ended 1)" "1"
if ! grep -q "the places' compiler cache server started again on $socket" "$dir/words"; then
  echo "nix: $named: the refresh said $(tr '\n' ' ' <"$dir/words"), not that the server started again"
fi
freed "$named"

for compile in $compiles; do
  wait "$compile" || true
done
