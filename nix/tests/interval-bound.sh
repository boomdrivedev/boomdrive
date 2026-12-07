#!/bin/sh
# The cases of the bound of each interval job of the set on nix-darwin
# (each-interval-job-of-the-set-ends-a-run-at-its-bound), which
# nix/check.sh test runs beside the evaluated ones: each runs
# nix/modules/interval-bound.sh as launchd runs it, by `sh -c` with the
# job's name, its bound, its grace and its line, under macOS's /bin/sh,
# BOOMDRIVE_MAC_SH's bash 3.2.57 in POSIX mode, where the devenv shell
# gives it, in a scratch folder of its own. Each job is a script of the
# case's that records what it did. A run is waited for no longer than a
# minute, and the case fails then. It prints each failure as one line,
# nix: <case>: <what>, and nothing where every case holds.
set -eu

lines=$(cd "$(dirname "$0")/../modules" && pwd)/interval-bound.sh
text=$(cat "$lines")
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
cases=0

for program in /bin/sleep /bin/date /usr/bin/pgrep; do
  if [ ! -x "$program" ]; then
    echo "nix: the bound of an interval job: $program is not here, and the bound's lines run only macOS's own programs, by their paths"
    exit 0
  fi
done

# The bound's lines, as launchd runs them, with the job's name, its bound,
# its grace and its line, in the process that runs this.
if [ -n "${BOOMDRIVE_MAC_SH:-}" ]; then
  bounded() { exec "$BOOMDRIVE_MAC_SH" --posix -c "$text" "$@"; }
else
  bounded() { exec /bin/sh -c "$text" "$@"; }
fi

# A case's folder.
fresh() {
  cases=$((cases + 1))
  dir=$scratch/$cases
  mkdir -p "$dir"
  : >"$dir/log"
}

# One run of the job `$1`, its bound `$2`, its grace `$3` and its line
# `$4`, its words in the case's log and its exit appended to its exits,
# waited for a minute at most.
interval() {
  (bounded "$@") >>"$dir/log" 2>&1 &
  watched=$!
  waited=0
  while kill -0 "$watched" 2>/dev/null; do
    if [ "$waited" -ge 600 ]; then
      echo "nix: $named: the run of $1 did not end within a minute"
      kill -s KILL "$watched" 2>/dev/null || :
      break
    fi
    sleep 0.1
    waited=$((waited + 1))
  done
  if wait "$watched"; then
    echo 0 >>"$dir/exits"
  else
    echo $? >>"$dir/exits"
  fi
}

# A failure of the case `$1` where `$2` is `$3`, not `$4`.
leaves() {
  if [ "$3" != "$4" ]; then
    echo "nix: $1: $2 $(printf '%s' "$3" | tr '\n' ' '), not $(printf '%s' "$4" | tr '\n' ' ')"
  fi
}

# A failure of the case `$1` for each process of the files after it that
# still runs.
gone() {
  named=$1
  shift
  for file in "$@"; do
    if kill -0 "$(cat "$file")" 2>/dev/null; then
      echo "nix: $named: the process in $(basename "$file") still runs"
    fi
  done
}

# The one line of an ending: the time, then the job, past its bound.
ended() {
  grep -cE "^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}Z boomdrive: $1 ran past its bound of $2 seconds, so it is ended\$" "$dir/log" || :
}

named="A run that hangs is ended at its bound, and the next interval runs"
fresh
cat >"$dir/job" <<EOF
#!/bin/sh
starts=\$((\$(cat "$dir/starts" 2>/dev/null || echo 0) + 1))
echo "\$starts" >"$dir/starts"
if [ "\$starts" -eq 1 ]; then
  sleep 600 &
  echo \$! >"$dir/child"
  echo \$\$ >"$dir/hung"
  wait
fi
echo "run \$starts ran to its end" >>"$dir/ran"
EOF
chmod +x "$dir/job"
interval the-job 1 5 "$dir/job"
interval the-job 1 5 "$dir/job"
leaves "$named" "the lines of an ending in the job's log are" "$(ended the-job 1)" "1"
leaves "$named" "the other lines in the job's log are" "$(grep -vc 'ran past its bound' "$dir/log" || :)" "0"
leaves "$named" "the runs exited" "$(cat "$dir/exits")" "143
0"
leaves "$named" "the job started" "$(cat "$dir/starts") times" "2 times"
leaves "$named" "the runs to their end were" "$(cat "$dir/ran")" "run 2 ran to its end"
gone "$named" "$dir/hung" "$dir/child"

named="A run that ignores TERM is killed after its grace"
fresh
cat >"$dir/job" <<EOF
#!/bin/sh
trap '' TERM
echo \$\$ >"$dir/deaf"
while :; do sleep 1; done
EOF
chmod +x "$dir/job"
interval deaf-job 1 1 "$dir/job"
leaves "$named" "the lines of an ending in the job's log are" "$(ended deaf-job 1)" "1"
leaves "$named" "the run exited" "$(cat "$dir/exits")" "137"
gone "$named" "$dir/deaf"

named="A run within its bound ends with its own exit"
fresh
interval quick-job 397 5 "echo said; exit 3"
leaves "$named" "the job's log is" "$(cat "$dir/log")" "said"
leaves "$named" "the run exited" "$(cat "$dir/exits")" "3"
leaves "$named" "the bound's timers left" \
  "$(/usr/bin/pgrep -f '^/bin/sleep 397$' | grep -c . || :) running" "0 running"

named="launchd's stop ends the run"
fresh
cat >"$dir/job" <<EOF
#!/bin/sh
trap 'echo "the run took TERM" >>"$dir/ran"; exit 0' TERM
echo \$\$ >"$dir/run"
while :; do sleep 1; done
EOF
chmod +x "$dir/job"
(bounded stopped-job 300 5 "$dir/job") >>"$dir/log" 2>&1 &
watcher=$!
waited=0
while [ ! -s "$dir/run" ] && [ "$waited" -lt 600 ]; do
  sleep 0.1
  waited=$((waited + 1))
done
kill -s TERM "$watcher"
if wait "$watcher"; then status=0; else status=$?; fi
waited=0
while [ ! -s "$dir/ran" ] && [ "$waited" -lt 600 ]; do
  sleep 0.1
  waited=$((waited + 1))
done
leaves "$named" "the bound's lines exited" "$status" "143"
leaves "$named" "the run said" "$(cat "$dir/ran" 2>/dev/null)" "the run took TERM"
leaves "$named" "the lines of an ending in the job's log are" "$(ended stopped-job 300)" "0"
gone "$named" "$dir/run"
