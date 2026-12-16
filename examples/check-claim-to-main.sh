#!/bin/sh
# shellcheck disable=SC2016 # the stubs' bodies expand at their run.
# examples:test: the family's example's scenarios, each run of a copy of
# claim-to-main.sh alone, in a scratch folder, on a scratch home whose
# PATH holds the real programs the script runs, git among them, and stubs
# of boom, rollway, flume and sluice, each of which writes its arguments
# to a log, and no ssh-keygen: no stub signs, and no scenario touches a
# key (timbers-key-store-decides-which-key-signs-and-an-ssh-key-is-the-fallback).
# Each scenario runs under the devenv shell's sh and, where
# BOOMDRIVE_MAC_SH is set, under macOS's /bin/sh, bash 3.2.57 in POSIX
# mode (the-gate-reads-each-mac-script-with-macos-bin-sh). Each line is
# one scenario, pass or fail. The command line's refusals are one table
# of cases, examples/cases/usage/
# (wrong-input-is-one-table-of-cases-for-each-input): a case's first line
# is the script's arguments, as sh words, and the rest its answer, its
# exit then its words, compared as they are. The key cases name the
# public keys this test writes into its scratch, by their names alone.
#
#   sh examples/check-claim-to-main.sh
set -u

tree=$(cd "$(dirname "$0")" && pwd)
scratch=$(mktemp -d "${TMPDIR:-/tmp}/check-claim-to-main.XXXXXX")
trap 'rm -rf "$scratch"' EXIT
status=0
fail() {
  echo "example: fail: $*"
  status=1
}
pass() {
  echo "example: pass: $*"
}

# A copy of the script alone, so a run that reads a file of the tree
# fails.
copy=$scratch/copy
mkdir -p "$copy"
cp "$tree/claim-to-main.sh" "$copy/claim-to-main.sh"
script=$copy/claim-to-main.sh

# The real programs the script and the stubs run, each linked into one
# folder, so no other program of the host, ssh-keygen among them, is on
# the PATH a scenario gives.
tools=$scratch/tools
mkdir -p "$tools"
for tool in sh cat cp mkdir rm rmdir mktemp mv ln awk sed grep env printf tr \
  chmod head tail wc sleep date dirname basename id uname cut sort ls touch shasum sha1sum git; do
  found=$(command -v "$tool" 2>/dev/null) || continue
  case $found in
  /*) ln -s "$found" "$tools/$tool" ;;
  esac
done
[ -e "$tools/git" ] || {
  echo "example: fail: no git on the PATH"
  exit 1
}

# The public keys the key cases and the runs name, each a line whose
# first word is its type and which is no key of anyone's.
keys=$scratch/keys
mkdir -p "$keys"
echo "sk-ssh-ed25519@openssh.com AAAAno-key-of-anyones example@example.com" >"$keys/sk.pub"
echo "ssh-ed25519 AAAAno-key-of-anyones example@example.com" >"$keys/plain.pub"

# The stubs. STUB_* are the scenario's, which the script reads none of.
# Each logs its arguments, a line, and its environment, a block headed by
# its arguments, then answers as its tool's pinned tag does.
stubs=$scratch/stubs
mkdir -p "$stubs"
prologue='#!/bin/sh
stub=${0##*/}
echo "$stub $*" >>"$STUB_LOG"
{
  echo "== $stub $*"
  env
} >>"$STUB_LOG.env"
'
{
  printf '%s' "$prologue"
  cat <<'STUB'
# boom v0.39.0's answers: with --json, one line of JSON on standard
# output and the words on standard error.
case " $* " in
" --version ") echo "boom 0.39.0" ;;
*" init "*) echo "you is the first owner of the store $XDG_DATA_HOME/boom/stores/boom_local, registered by entry 1" ;;
*" propose "*)
  echo '{"format":"boom-propose/2","claim":"the-readme-greets-its-reader","kind":"invariant","version":"3f9a0c1b2d4e","base":null,"status":"proposed","entry":2,"repositories":[],"contexts":[],"paths":[],"source":[],"changes":[],"origin":[],"includes":[],"answers":[],"images":[],"view":null,"narratives":[],"cause":null,"accept":"boom accept the-readme-greets-its-reader@3f9a0c1b2d4e --key <key>","plan_words":[]}'
  {
    echo "invariant the-readme-greets-its-reader@3f9a0c1b2d4e is proposed, by entry 2"
    echo "it binds the whole system"
    echo "a person accepts it with: boom accept the-readme-greets-its-reader@3f9a0c1b2d4e --key <key>"
  } >&2
  ;;
*" accept "*)
  {
    echo "This accept takes 1 version in one entry:"
    echo "  invariant the-readme-greets-its-reader@3f9a0c1b2d4e"
  } >&2
  echo "the-readme-greets-its-reader@3f9a0c1b2d4e is accepted, accepted by you, by entry 3"
  ;;
esac
STUB
} >"$stubs/boom"
{
  printf '%s' "$prologue"
  cat <<'STUB'
# Rollway v0.2.2's answers: with --json, pretty JSON on standard output.
# Its propose keeps the draft in the stub's scratch, for the test to read,
# and its plan's words hold a quote, which JSON escapes.
proposal=5d0c9a7e3b1f4a2c8e6d0b9a7c5e3f1a
case " $* " in
" --version ") echo "rollway revision 0000000, built by rustc 1.99.1 for aarch64-apple-darwin" ;;
*" propose "*)
  for word; do
    case $word in
    *.json) cp "$word" "$STUB_SCRATCH/draft.json" ;;
    esac
  done
  cat <<EOF
{
  "proposal": "$proposal",
  "sheet": {
    "proposal": "$proposal",
    "state": "waiting",
    "repositories": [
      "example/shop"
    ],
    "place": null,
    "point": 0,
    "reasons": [],
    "sections": [],
    "changes": [],
    "answer": null
  }
}
EOF
  ;;
*" approve "*)
  if [ -n "${STUB_APPROVE_EXIT:-}" ]; then
    echo "rollway: the stub refuses the approve" >&2
    exit "$STUB_APPROVE_EXIT"
  fi
  echo "This approves proposal $proposal, reading its changes up to 0, and makes or changes 1 units. The key SHA256:no-key-of-anyones signs it now." >&2
  echo "proposal $proposal is approved, reading its changes up to 0, signed by SHA256:no-key-of-anyones"
  ;;
*" plan "*)
  cat <<'EOF'
{
  "repositories": [
    {
      "repository": "example/shop",
      "bolts": [
        {
          "bolt": "7b1e3d5f9a0c2e4a6c8e0a2c4e6a8c0e",
          "name": "greet-the-reader",
          "goal": "The README greets its reader.",
          "held": false,
          "units": [
            {
              "id": "9c1a3e5b7d0f2a4c6e8a0c2e4a6c8e0a",
              "name": "greet",
              "kind": "greet",
              "words": "Greet the reader, as the claim says: \"The README greets its reader.\"",
              "points": 1,
              "state": "queued",
              "claims": [
                "the-readme-greets-its-reader@3f9a0c1b2d4e"
              ],
              "waits": []
            }
          ]
        }
      ],
      "chores": []
    }
  ]
}
EOF
  ;;
esac
STUB
} >"$stubs/rollway"
{
  printf '%s' "$prologue"
  cat <<'STUB'
# Flume v0.55.0's answers. Its host stays until TERM, its process
# logged; its status gives the line of the stage's run as the printed
# terminal does, a line of shell that JSON escapes, which logs where it
# runs. Its wait for the stage stays until TERM where STUB_STAGE_HANGS is
# set, and its wait for the submission lands as sluice does: a commit that
# greets the reader, pushed to the origin's main.
case " $* " in
" --version ") printf 'flume 0.55.0\n\n' ;;
" host --every 2s ")
  echo "$$" >>"$STUB_PIDS"
  echo "flume host: flume 0.55.0 keeps watch over the host, at least every 2 seconds, and serves status on $STUB_SCRATCH/flume.sock" >&2
  trap 'exit 0' TERM INT
  while :; do
    sleep 0.1
  done
  ;;
*" launch "*) echo "launched $XDG_DATA_HOME/flume/places/0123456789ab/greet--greet" ;;
*" wait greet--greet --stage main.greet#1/1 "*)
  if [ -n "${STUB_STAGE_HANGS:-}" ]; then
    echo "$$" >>"$STUB_PIDS"
    trap 'exit 0' TERM INT
    while :; do
      sleep 0.1
    done
  fi
  echo "/places/greet--greet main.greet#1/1 delivered for you"
  ;;
*" wait greet--greet --submission "*)
  land=$STUB_SCRATCH/land
  rm -rf "$land"
  git clone -q "$(git remote get-url origin)" "$land"
  (
    cd "$land" || exit 1
    {
      echo "Hello, reader."
      echo
      echo "# shop"
    } >README.md
    git commit -q -am "chore(land): #1 greet/greet"
    git push -q origin HEAD:main
  )
  rm -rf "$land"
  echo "/places/greet--greet submission landed for you"
  ;;
" status greet--greet --json ")
  cat <<'EOF'
{"status":{"places":[{"place":"/places/greet--greet","kind":"greet","name":"greet","agent":{"stage":"main.greet#1/1","program":"/places/greet--greet/.config/bin/greet","state":"unknown","printed":"sh -c 'echo \"the stage runs in $PWD\" >>\"$STUB_LOG\"'"}}],"host":{}}}
EOF
  ;;
esac
STUB
} >"$stubs/flume"
{
  printf '%s' "$prologue"
  cat <<'STUB'
# sluice v0.133.0's answers. Its daemon writes its host process's
# version file and stays until TERM, its process logged.
case " $* " in
" --version ") echo "sluice 0.133.0" ;;
" daemon ")
  echo "$$" >>"$STUB_PIDS"
  mkdir -p "$XDG_STATE_HOME/sluice/host"
  echo "{\"pid\":$$,\"daemon\":true}" >"$XDG_STATE_HOME/sluice/host/version"
  trap 'exit 0' TERM INT
  while :; do
    sleep 0.1
  done
  ;;
esac
STUB
} >"$stubs/sluice"
{
  printf '%s' "$prologue"
  cat <<'STUB'
case $1 in
--version) echo "2.1.0 (Claude Code)" ;;
esac
STUB
} >"$stubs/claude"
chmod +x "$stubs"/*

shells="sh"
[ -n "${BOOMDRIVE_MAC_SH:-}" ] && shells="sh mac"

# Readies the scenario `$1` under the shell `$shell`: its home, whose
# default key is a security key's public key, its folder of stubs, which
# holds those `$with` names, its log and the folder the script's mktemp
# makes its folder in. Sets $case_dir, $home, $bin, $log, $pids, $tmp and
# $runner.
ready() {
  case_dir=$scratch/$shell/$1
  home=$case_dir/home
  bin=$case_dir/bin
  tmp=$case_dir/tmp
  log=$case_dir/log
  pids=$case_dir/pids
  mkdir -p "$home/.ssh" "$bin" "$tmp" "$case_dir/stub"
  [ -f "$home/.ssh/id_ed25519_sk.pub" ] || cp "$keys/sk.pub" "$home/.ssh/id_ed25519_sk.pub"
  tmp=$(cd "$tmp" && pwd -P)
  : >"$log"
  : >"$pids"
  for stub in $with; do
    cp "$stubs/$stub" "$bin/$stub"
  done
  if [ "$shell" = mac ]; then
    runner="$BOOMDRIVE_MAC_SH --posix"
  else
    runner="sh"
  fi
}

# Runs the script for the scenario `$1`, readied as `ready` does, from
# the folder of keys, with the variables `$extra` names and the arguments
# after it, and no terminal on its standard input. Sets $code and $said.
run() {
  ready "$1"
  shift
  code=0
  # shellcheck disable=SC2086 # $runner is a shell and its flag, $extra its variables.
  said=$(cd "$keys" && env -i HOME="$home" PATH="$bin:$tools" TMPDIR="$tmp" \
    STUB_LOG="$log" STUB_PIDS="$pids" STUB_SCRATCH="$case_dir/stub" ${extra:-} \
    $runner "$script" "$@" 2>&1 </dev/null) || code=$?
}

# Starts the script for the scenario `$1` as `run` does, in the
# background, its words in the scenario's file said. Sets $running.
run_in_background() {
  ready "$1"
  shift
  # shellcheck disable=SC2086 # $runner is a shell and its flag, $extra its variables.
  (cd "$keys" && exec env -i HOME="$home" PATH="$bin:$tools" TMPDIR="$tmp" \
    STUB_LOG="$log" STUB_PIDS="$pids" STUB_SCRATCH="$case_dir/stub" ${extra:-} \
    $runner "$script" "$@" >"$case_dir/said" 2>&1 </dev/null) &
  running=$!
}

# Waits up to 30 seconds for the scenario's log to hold a line that
# matches $1.
logs() {
  tries=0
  until grep -q "$1" "$log"; do
    tries=$((tries + 1))
    [ "$tries" -lt 300 ] || return 1
    sleep 0.1
  done
}

# Waits up to 10 seconds for the process $running to end, and kills it
# where it does not. Sets $code.
ended() {
  tries=0
  while kill -0 "$running" 2>/dev/null && [ "$tries" -lt 100 ]; do
    sleep 0.1
    tries=$((tries + 1))
  done
  kill -KILL "$running" 2>/dev/null
  code=0
  wait "$running" || code=$?
}

# Whether the scenario's run made no folder and ran no stub.
untouched() {
  [ ! -s "$log" ] && [ -z "$(ls -A "$tmp")" ]
}

# The run's folder, as a kept run names it.
kept() {
  printf '%s\n' "$said" | sed -n "s/^claim-to-main: the run's folder stays: //p"
}

# Each process a stub started that still runs half a second after the
# run ends, a pid a line (a-leaked-child-fails-its-test).
left() {
  sleep 0.5
  while read -r pid; do
    kill -0 "$pid" 2>/dev/null && echo "$pid"
  done <"$pids"
}

# Stops each process a stub started that still runs, so no scenario
# leaves one.
reap() {
  while read -r pid; do
    kill -KILL "$pid" 2>/dev/null
  done <"$pids"
}

for shell in $shells; do
  # The command line's refusals and its help, one case of
  # examples/cases/usage/ for each kind.
  with="boom rollway flume sluice claude"
  for case_file in "$tree"/cases/usage/*; do
    name=${case_file##*/}
    words=$(sed -n 1p "$case_file")
    want=$(sed 1d "$case_file")
    eval "set -- $words"
    run "usage-$name" "$@"
    got=$(printf 'exit %s\n%s' "$code" "$said")
    if [ "$got" = "$want" ] && untouched; then
      pass "$shell: cases/usage/$name answers as the case gives, makes no folder and runs nothing"
    elif ! untouched; then
      fail "$shell: cases/usage/$name makes a folder or runs a stub:
$(cat "$log")"
    else
      fail "$shell: cases/usage/$name answers otherwise than the case gives.
The case gives:
$want
The script answers:
$got"
    fi
  done

  # Scenario: A command that the PATH lacks.
  with="boom flume sluice claude"
  run lacks-rollway
  if [ "$code" -eq 2 ] && untouched; then
    case $said in
    *"PATH has no rollway"*) pass "$shell: a PATH with no rollway exits 2, naming rollway, makes no folder and runs nothing" ;;
    *) fail "$shell: a PATH with no rollway exits 2 without naming rollway: $said" ;;
    esac
  else
    fail "$shell: a PATH with no rollway exits $code, or makes a folder or runs a stub: $said"
  fi
  with="boom rollway flume sluice"
  run lacks-claude --agent
  if [ "$code" -eq 2 ] && untouched; then
    case $said in
    *"PATH has no claude"*) pass "$shell: --agent with no claude on the PATH exits 2, naming claude, makes no folder and runs nothing" ;;
    *) fail "$shell: --agent with no claude on the PATH exits 2 without naming claude: $said" ;;
    esac
  else
    fail "$shell: --agent with no claude on the PATH exits $code, or makes a folder or runs a stub: $said"
  fi

  with="boom rollway flume sluice"

  # Scenario: A run to its end, from a copy of the script alone.
  run end
  if [ "$code" -eq 0 ] && [ -z "$(ls -A "$tmp")" ] && [ -z "$(left)" ]; then
    named=yes
    for version in "git version" "boom 0.39.0" "rollway revision 0000000" "flume 0.55.0" "sluice 0.133.0"; do
      case $said in
      *"  $version"*) ;;
      *) named="$version" ;;
      esac
    done
    if [ "$named" = yes ]; then
      pass "$shell: a run to its end exits 0, names each command's version, removes its folder and leaves no process"
    else
      fail "$shell: a run to its end names no $named: $said"
    fi
  else
    fail "$shell: a run to its end exits $code, leaves its folder or a process: $said
$(ls -A "$tmp")"
  fi
  reap

  # Scenario: A kept run.
  run kept --keep
  folder=$(kept)
  if [ "$code" -eq 0 ] && [ -n "$folder" ] && [ -d "$folder" ] && [ -z "$(left)" ]; then
    pass "$shell: a kept run names its folder, which stays, and leaves no process"
  else
    fail "$shell: a kept run exits $code, names no folder that stays, or leaves a process: $said"
  fi
  reap

  # Scenario: The repository that a kept run leaves.
  origin=${folder:-$tmp}/origin.git
  first=$(git --git-dir="$origin" rev-list --max-parents=0 main 2>/dev/null)
  flume_toml=$(git --git-dir="$origin" show "$first:.config/flume.toml" 2>/dev/null)
  sluice_toml=$(git --git-dir="$origin" show "$first:.config/sluice.toml" 2>/dev/null)
  if [ "$(git --git-dir="$origin" symbolic-ref HEAD 2>/dev/null)" = refs/heads/main ] &&
    [ "$(git --git-dir="$origin" rev-parse --is-bare-repository 2>/dev/null)" = true ] &&
    printf '%s\n' "$flume_toml" | grep -qx 'place = "git-worktree"' &&
    printf '%s\n' "$flume_toml" | grep -qx 'merge_queue = "sluice"' &&
    printf '%s\n' "$flume_toml" | grep -qx '\[kinds.greet\]' &&
    printf '%s\n' "$sluice_toml" | grep -qx 'runner = "command"' &&
    printf '%s\n' "$sluice_toml" | grep -qxF "command = \"grep -q '^Hello, reader' README.md\""; then
    pass "$shell: a kept run leaves a bare origin whose HEAD names main, and whose first commit holds Flume's profiles and kind and sluice's one check"
  else
    fail "$shell: a kept run leaves no bare origin whose HEAD names main, or its first commit lacks Flume's or sluice's settings:
$flume_toml
$sluice_toml"
  fi
  [ -n "$folder" ] && rm -rf "$folder"

  # Scenario: Each command's environment.
  extra="FLUME_AGENT=agent SLUICE_PLACE=place BOOM_DRIVE=elsewhere ROLLWAY_DRIVE=elsewhere HERDR_ENV=1 CLAUDE_CODE_ENTRYPOINT=cli"
  run environment
  extra=''
  blocks=$(grep -c '^== ' "$log.env")
  inside=$(awk -v tmp="$tmp" '
    /^== / { block++ }
    index($0, "XDG_CONFIG_HOME=" tmp "/claim-to-main.") == 1 && $0 ~ /\/config$/ { config[block] = 1 }
    index($0, "XDG_DATA_HOME=" tmp "/claim-to-main.") == 1 && $0 ~ /\/data$/ { data[block] = 1 }
    index($0, "XDG_STATE_HOME=" tmp "/claim-to-main.") == 1 && $0 ~ /\/state$/ { state[block] = 1 }
    index($0, "XDG_CACHE_HOME=" tmp "/claim-to-main.") == 1 && $0 ~ /\/cache$/ { cache[block] = 1 }
    END {
      n = 0
      for (b = 1; b <= block; b++) if (config[b] && data[b] && state[b] && cache[b]) n++
      print n
    }' "$log.env")
  caller=$(grep -E '^(FLUME_AGENT|SLUICE_PLACE|BOOM_DRIVE|ROLLWAY_DRIVE|HERDR_ENV|CLAUDE_CODE_ENTRYPOINT)=' "$log.env")
  if [ "$code" -eq 0 ] && [ "$blocks" -gt 0 ] && [ "$inside" = "$blocks" ] && [ -z "$caller" ]; then
    pass "$shell: each command of the run takes the four XDG folders under the run's folder, and none of the caller's session"
  else
    fail "$shell: a command of the run takes an XDG folder outside the run's folder, or the caller's session ($inside of $blocks; $caller): $said"
  fi
  reap

  # Scenario: The person's git configuration.
  ready git-configuration
  cat >"$home/.gitconfig" <<'EOF'
[user]
	signingkey = no-key-of-anyones
[commit]
	gpgsign = true
[gpg]
	program = false
EOF
  run git-configuration --keep
  folder=$(kept)
  if [ "$code" -eq 0 ] && [ -n "$folder" ] &&
    [ "$(git --git-dir="$folder/origin.git" log --format=%an main 2>/dev/null | sed -n 1p)" = Example ]; then
    pass "$shell: a home whose git signs each commit with a program that fails takes nothing from it, and the run's commits are made"
  else
    fail "$shell: a home whose git signs each commit with a program that fails stops the run, exit $code: $said"
  fi
  [ -n "$folder" ] && rm -rf "$folder"
  reap

  # Scenario: The claim's commands.
  run claim
  signing=$home/.ssh/id_ed25519_sk
  init=$(grep -nxF "boom --drive local init --person you --key $signing" "$log" | cut -d: -f1)
  propose=$(grep -n '^boom .*propose invariant the-readme-greets-its-reader ' "$log" | grep -e '--provenance ' | grep -v -e '--key' | cut -d: -f1)
  accept=$(grep -nxF "boom --drive local accept the-readme-greets-its-reader@3f9a0c1b2d4e --key $signing" "$log" | cut -d: -f1)
  if [ "$code" -eq 0 ] && [ -n "$init" ] && [ -n "$propose" ] && [ -n "$accept" ] &&
    [ "$init" -lt "$propose" ] && [ "$propose" -lt "$accept" ]; then
    pass "$shell: the claim is boom init, then an agent's propose with its provenance and no key, then the accept of the version the propose gave"
  else
    fail "$shell: the claim's commands are not boom init, an agent's propose and the accept of its version, in order, exit $code:
$(cat "$log")"
  fi
  reap

  # Scenario: The plan's commands.
  run plan
  draft=$case_dir/stub/draft.json
  propose=$(grep -nx 'rollway --json --drive local propose .*draft\.json' "$log" | cut -d: -f1)
  approve=$(grep -nxF "rollway --drive local approve 5d0c9a7e3b1f4a2c8e6d0b9a7c5e3f1a --key $home/.ssh/id_ed25519_sk" "$log" | cut -d: -f1)
  plan=$(grep -nxF "rollway --json --drive local plan" "$log" | cut -d: -f1)
  if [ "$code" -eq 0 ] && [ -n "$propose" ] && [ -n "$approve" ] && [ -n "$plan" ] &&
    [ "$propose" -lt "$approve" ] && [ "$approve" -lt "$plan" ] &&
    [ "$(grep -c '"goal"' "$draft")" -eq 1 ] && [ "$(grep -c '"points"' "$draft")" -eq 1 ] &&
    grep -qF '"name": "greet-the-reader"' "$draft" && grep -qF '"kind": "greet"' "$draft" &&
    grep -qF '"claims": ["the-readme-greets-its-reader@3f9a0c1b2d4e"]' "$draft"; then
    pass "$shell: the plan is Rollway's propose of one bolt with one unit that names the claim, then the approve of the proposal it gave, then the plan"
  else
    fail "$shell: the plan's commands are not Rollway's propose of one unit on the claim, its approve and the plan, in order, exit $code:
$(cat "$log")
$(cat "$draft" 2>/dev/null)"
  fi
  reap

  # Scenario: The run's signed acts.
  run signed
  signing=$home/.ssh/id_ed25519_sk
  keyed=$(grep -e "--key" "$log")
  touched=$(printf '%s\n' "$said" | awk '/waits for a touch/ { if ((getline line) > 0) print line }' | cut -d' ' -f1-5)
  if [ "$code" -eq 0 ] && [ "$keyed" = "boom --drive local init --person you --key $signing
boom --drive local accept the-readme-greets-its-reader@3f9a0c1b2d4e --key $signing
rollway --drive local approve 5d0c9a7e3b1f4a2c8e6d0b9a7c5e3f1a --key $signing" ] &&
    [ "$touched" = '$ boom --drive local init
$ boom --drive local accept
$ rollway --drive local approve' ]; then
    pass "$shell: boom init, boom accept and rollway approve alone take the key, without .pub, and the run names a touch before each"
  else
    fail "$shell: the key goes to another command, or a signed act has no touch before it, exit $code:
$keyed
$touched"
  fi
  reap

  # Scenario: The key's files after a run.
  ready key-files
  before=$(cd "$home/.ssh" && ls -A && cksum ./*)
  run key-files
  after=$(cd "$home/.ssh" && ls -A && cksum ./*)
  if [ "$code" -eq 0 ] && [ "$before" = "$after" ]; then
    pass "$shell: the key's folder holds the same files, byte for byte, after a run"
  else
    fail "$shell: a run changes the key's folder, exit $code:
$before
$after"
  fi
  reap

  # Scenario: The run's stand-ins. The output's headings, its stand-in
  # lines, each with the claim in its closing parentheses, read whole, the
  # first touch line, Rollway's propose and Flume's launch, in order.
  run stand-ins
  marks=$(printf '%s\n' "$said" | awk '
    /^(Claim|Plan|Launch|Merge)$/ { heading = $0; next }
    /^stand-in: / {
      line = $0
      sub(/\.$/, "", line)
      claim = ""
      if (match(line, /\([^()]*\)$/)) claim = substr(line, RSTART + 1, RLENGTH - 2)
      print heading " " claim
      next
    }
    /^Your key waits for a touch/ && !touched { touched = 1; print "touch"; next }
    index($0, "$ rollway --json --drive local propose ") == 1 { print "propose"; next }
    index($0, "$ flume launch ") == 1 { print "launch" }')
  sequence='Claim a-tool-takes-the-named-drive-else-its-repositorys-else-the-default
Claim timbers-key-store-decides-which-key-signs
touch
Plan a-planning-run-plans-new-work-by-reasoning-and-changed-work-by-cheap-packets
propose
Launch flume-never-names-a-bolt
launch'
  if [ "$code" -eq 0 ] && [ "$marks" = "$sequence" ]; then
    pass "$shell: the run marks four stand-ins, the drive's and the key's under Claim before the first touch, the draft's under Plan before Rollway's propose, and the launch's under Launch before flume launch, each naming its claim"
  else
    fail "$shell: the run's stand-in lines are not the four, each under its step, before its command and naming its claim, exit $code:
$marks"
  fi
  reap

  # Scenario: The launch's commands.
  run launch
  host=$(grep -nxF "flume host --every 2s" "$log" | cut -d: -f1)
  launch=$(grep -nxF 'flume launch --kind greet --name greet --brief Greet the reader, as the claim says: "The README greets its reader." --recipient you' "$log" | cut -d: -f1)
  stage=$(grep -nx "the stage runs in $tmp/claim-to-main\..*/shop" "$log" | cut -d: -f1)
  marked=$(printf '%s\n' "$said" | awk 'index($0, "$ flume launch ") == 1 { print previous; exit } { previous = $0 }')
  if [ "$code" -eq 0 ] && [ -n "$host" ] && [ -n "$launch" ] && [ -n "$stage" ] &&
    [ "$host" -lt "$launch" ] && [ "$launch" -lt "$stage" ]; then
    case $marked in
    "stand-in: "*Rollway*) pass "$shell: the launch is flume host, then flume launch by the plan's kind, name and words, then the run of the line the status printed, and the stand-in line before flume launch names Rollway" ;;
    *) fail "$shell: the line before flume launch is no stand-in line that names Rollway: $marked" ;;
    esac
  else
    fail "$shell: the launch's commands are not flume host, flume launch by the plan's unit and the stage's line, in order, exit $code:
$(cat "$log")"
  fi
  reap

  # Scenario: The default stage.
  run default-stage --keep
  folder=$(kept)
  origin=${folder:-$tmp}/origin.git
  flume_toml=$(git --git-dir="$origin" show "$(git --git-dir="$origin" rev-list --max-parents=0 main 2>/dev/null):.config/flume.toml" 2>/dev/null)
  if [ "$code" -eq 0 ] && printf '%s\n' "$flume_toml" | grep -qx 'machine = "command"' &&
    printf '%s\n' "$flume_toml" | grep -qxF 'params = { command = ["bin/greet"] }' &&
    ! grep -qs 'accounts' "$folder/config/flume/config.toml"; then
    pass "$shell: by default the kind's one stage is a command stage, and Flume's settings name no account"
  else
    fail "$shell: by default the kind's stage is no command stage, or Flume's settings name an account, exit $code:
$flume_toml"
  fi
  [ -n "$folder" ] && rm -rf "$folder"
  reap

  # Scenario: The agent's stage.
  with="boom rollway flume sluice claude"
  run agent-stage --agent --keep
  with="boom rollway flume sluice"
  folder=$(kept)
  origin=${folder:-$tmp}/origin.git
  first=$(git --git-dir="$origin" rev-list --max-parents=0 main 2>/dev/null)
  flume_toml=$(git --git-dir="$origin" show "$first:.config/flume.toml" 2>/dev/null)
  if [ "$code" -eq 0 ] && printf '%s\n' "$flume_toml" | grep -qx 'machine = "stage"' &&
    git --git-dir="$origin" cat-file -e "$first:.config/prompts/greet.md" 2>/dev/null &&
    grep -qxF 'accounts = [{ name = "you", program = "claude" }]' "$folder/config/flume/config.toml" &&
    ! grep -q CLAUDE_CONFIG_DIR "$folder/config/flume/config.toml"; then
    pass "$shell: with --agent the kind's one stage is an agent's, with its prompt, and Flume's settings hold one account, claude, with no CLAUDE_CONFIG_DIR"
  else
    fail "$shell: with --agent the kind's stage is no agent's, or Flume's settings hold no account claude in the person's own home, exit $code:
$flume_toml
$(cat "$folder/config/flume/config.toml" 2>/dev/null)"
  fi
  [ -n "$folder" ] && rm -rf "$folder"
  reap

  # Scenario: The merge.
  run merge
  stage=$(grep -n '^flume wait greet--greet --stage main.greet#1/1 ' "$log" | cut -d: -f1)
  submission=$(grep -n '^flume wait greet--greet --submission ' "$log" | cut -d: -f1)
  case $said in
  *"chore(land): #1 greet/greet"*"Hello, reader."*) shown=yes ;;
  *) shown='' ;;
  esac
  if [ "$code" -eq 0 ] && [ -n "$stage" ] && [ -n "$submission" ] && [ "$stage" -lt "$submission" ] && [ -n "$shown" ]; then
    pass "$shell: the merge waits on the stage, then on the submission, and shows the landed commit and the README's greeting from the origin's main"
  else
    fail "$shell: the merge does not wait on the stage and the submission, or shows no landed commit and greeting, exit $code: $said"
  fi
  reap

  # Scenario: A failed step.
  extra="STUB_APPROVE_EXIT=1"
  run failed-step
  extra=''
  case $said in
  *"the stub refuses the approve"*"the step Plan failed: rollway --drive local approve "*) named=yes ;;
  *) named='' ;;
  esac
  if [ "$code" -eq 1 ] && [ -n "$named" ] && [ -z "$(ls -A "$tmp")" ] && [ -z "$(left)" ]; then
    pass "$shell: a step that fails exits 1, naming the step and its command's words, removes its folder and leaves no process"
  else
    fail "$shell: a step that fails exits $code, names no step or words, leaves its folder or a process: $said"
  fi
  reap

  # Scenario: An interrupt.
  extra="STUB_STAGE_HANGS=1"
  run_in_background interrupt
  extra=''
  if logs '^flume wait greet--greet --stage '; then
    sleep 0.2
    kill -TERM "$running"
    ended
    if [ -z "$(ls -A "$tmp")" ] && [ -z "$(left)" ]; then
      pass "$shell: TERM while Flume waits on the stage ends the run, which removes its folder and leaves no process"
    else
      fail "$shell: TERM while Flume waits on the stage leaves the run's folder or a process, exit $code: $(cat "$case_dir/said")"
    fi
  else
    kill -KILL "$running" 2>/dev/null
    fail "$shell: the run never waits on the stage: $(cat "$case_dir/said")"
  fi
  reap

  # Scenario: The drive of each command.
  extra="BOOM_DRIVE=elsewhere ROLLWAY_DRIVE=elsewhere"
  run drive
  extra=''
  elsewhere=$(grep -E '^(boom|rollway) ' "$log" | grep -vxE '(boom|rollway) --version' | grep -v -e '--drive local')
  if [ "$code" -eq 0 ] && grep -q '^boom .*--drive local' "$log" &&
    grep -q '^rollway .*--drive local' "$log" && [ -z "$elsewhere" ]; then
    pass "$shell: each boom and rollway command runs on the drive local, whatever drive the caller names"
  else
    fail "$shell: a boom or rollway command runs on a drive but local, exit $code:
$elsewhere"
  fi
  reap
done

exit "$status"
