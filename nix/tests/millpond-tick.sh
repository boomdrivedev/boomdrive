#!/bin/sh
# millpond's tick's cases (the-service-manager-ticks-millpond), which
# nix/check.sh test runs beside the evaluated ones: each runs
# nix/modules/millpond-tick.sh by sh in a scratch folder of its own, with a
# stand-in millpond that records each call, prints an answer on standard
# output, and exits 1 for the inbox `refuse` names, saying its second line
# on standard error. It prints each failure as one line, nix: <case>:
# <what>, and nothing where every case holds.
set -eu

tick=$(cd "$(dirname "$0")/../modules" && pwd)/millpond-tick.sh
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
cases=0

# A case's folder and its stand-in millpond.
fresh() {
  cases=$((cases + 1))
  dir=$scratch/$cases
  millpond=$dir/bin/millpond
  calls=$dir/calls
  mkdir -p "$dir/bin"
  cat >"$millpond" <<STUB
#!/bin/sh
echo "millpond \$*" >>"$calls"
echo '{"ticked":true}'
if [ "\$3" = "\$(sed -n 1p "$dir/refuse" 2>/dev/null)" ]; then
  sed -n 2p "$dir/refuse" >&2
  exit 1
fi
STUB
  chmod +x "$millpond"
}

# The tick with `$@`: its status, output and error.
run() {
  status=0
  sh "$tick" "$@" >"$dir/out" 2>"$dir/err" </dev/null || status=$?
  out=$(cat "$dir/out")
  err=$(cat "$dir/err")
}

# A failure of the case `$1`, saying `$2`, where the test after them fails.
expect() {
  named=$1
  what=$2
  shift 2
  if ! "$@"; then
    echo "nix: $named: $what"
  fi
}

# The stand-in's calls, on one line.
called() {
  if [ -e "$calls" ]; then
    paste -s -d ';' "$calls"
  fi
}

named="Every tick held"
fresh
run "$millpond" home work
expect "$named" "the tick exits $status, not 0" [ "$status" -eq 0 ]
expect "$named" "the tick called $(called), not millpond tick of home, then of work" \
  [ "$(called)" = "millpond tick --inbox home --json;millpond tick --inbox work --json" ]
expect "$named" "the tick says \"$out$err\"" [ -z "$out$err" ]

named="The first inbox's tick refused"
fresh
printf '%s\n%s\n' home "no such inbox" >"$dir/refuse"
run "$millpond" home work
expect "$named" "the tick exits $status, not 0" [ "$status" -eq 0 ]
expect "$named" "the tick called $(called), not millpond tick of home, then of work" \
  [ "$(called)" = "millpond tick --inbox home --json;millpond tick --inbox work --json" ]
expect "$named" "the tick says \"$err\", not one line naming home and millpond's words" \
  [ "$err" = "boomdrive: millpond did not tick the inbox home: no such inbox" ]
expect "$named" "the tick says \"$out\" on standard output" [ -z "$out" ]

named="A tick that says nothing"
fresh
printf '%s\n%s\n' work "" >"$dir/refuse"
run "$millpond" home work
expect "$named" "the tick exits $status, not 0" [ "$status" -eq 0 ]
expect "$named" "the tick says \"$err\", not one line naming work and its exit" \
  [ "$err" = "boomdrive: millpond did not tick the inbox work: it exited 1" ]

named="No millpond to run"
fresh
run "$dir/bin/nothing" home
expect "$named" "the tick exits $status, not 0" [ "$status" -eq 0 ]
expect "$named" "the tick says \"$err\", not one line naming home" \
  [ "$(printf '%s\n' "$err" | wc -l | tr -d ' ')" -eq 1 ]
case $err in *"inbox home: "*) ;; *) echo "nix: $named: the tick says \"$err\", naming no inbox home" ;; esac

named="millpond-tick.sh's usage"
fresh
run
expect "$named" "the tick with no millpond exits $status, not 2" [ "$status" -eq 2 ]
