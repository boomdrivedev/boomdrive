#!/bin/sh
# claim-to-main.sh: boomdrive's example of the family at work. One run, on
# a throwaway repository, shows boom, Rollway, Flume and sluice take one
# claim to main: boom proposes a claim and the person's key accepts it,
# Rollway plans one unit on it and the key approves the plan, Flume
# launches the unit, and sluice lands its commit on main. The person's
# own security key signs, with a touch for each signed act
# (timbers-key-store-decides-which-key-signs-and-an-ssh-key-is-the-fallback).
# Four of the run's steps stand in for pieces of the family not yet built,
# and the run says so at each, with a line that starts `stand-in: `.
# It reads no file but its own and the key's public half, so a copy of it
# alone runs. `--help` says what it needs.
#
#   sh claim-to-main.sh [--key <path>] [--agent] [--keep]
set -u

me='claim-to-main'

help() {
  cat <<'EOF'
usage: claim-to-main.sh [--key <path>] [--agent] [--keep]

Shows boom, Rollway, Flume and sluice take one claim to main, on a
throwaway repository, with the commands of boomdrive's set on your PATH:

  Claim   boom proposes the claim the-readme-greets-its-reader as an
          agent, and you accept it.
  Plan    Rollway plans one unit that names the claim, and you approve
          the plan.
  Launch  Flume launches the unit and runs its stage. Rollway takes this
          step itself once it asks Flume to run each unit.
  Merge   sluice lands the unit's commit on main through the gate's one
          check.

It needs git, boom, rollway, flume and sluice on your PATH, OpenSSH's
ssh-keygen with security-key support, and a security key with an sk- key
on it. With --agent, it needs Claude Code, claude, signed in.

Your key signs three acts. Each asks for one touch, and for the key's PIN
where the key asks for one:

  1. boom init         registers your key in the run's own Boom store
  2. boom accept       accepts the claim
  3. rollway approve   approves the plan

Flags:
  --key <path>  the public key of your security key, of the type
                sk-ssh-ed25519@openssh.com or
                sk-ecdsa-sha2-nistp256@openssh.com
                (by default ~/.ssh/id_ed25519_sk.pub)
  --agent       Claude Code makes the change in the unit's stage, and
                spends tokens; by default a command makes it
  --keep        keeps the run's folder and prints its path
  --help        prints this help

The run reads nothing of yours but the key, and with --agent your Claude
Code home. It keeps all it makes in one folder, which it removes at its
end.
EOF
}

# A refusal of the command line: its words and the usage, exit 2.
refuse() {
  echo "$me: $*" >&2
  echo "usage: claim-to-main.sh [--key <path>] [--agent] [--keep]" >&2
  echo "       claim-to-main.sh --help" >&2
  exit 2
}

# A refusal of the key: its words and the two types it takes, exit 2.
refuse_key() {
  echo "$me: $*" >&2
  echo "$me: the run signs only with a security key, of the type sk-ssh-ed25519@openssh.com or sk-ecdsa-sha2-nistp256@openssh.com" >&2
  exit 2
}

key=$HOME/.ssh/id_ed25519_sk.pub
agent=''
keep=''
helped=''
given=' '
while [ $# -gt 0 ]; do
  case $1 in
  --key | --agent | --keep | --help)
    case $given in
    *" $1 "*) refuse "$1 is given twice" ;;
    esac
    given="$given$1 "
    ;;
  esac
  case $1 in
  --key)
    case ${2:---} in
    --*) refuse "--key takes a value" ;;
    esac
    key=$2
    shift
    ;;
  --agent) agent=yes ;;
  --keep) keep=yes ;;
  --help) helped=yes ;;
  *) refuse "$1 is no flag of the script" ;;
  esac
  shift
done
if [ -n "$helped" ]; then
  help
  exit 0
fi

# The key: a public key's file that reads, whose first word is one of
# the two security-key types. The script runs no ssh-keygen of its own.
case $key in
*.pub) ;;
*) refuse_key "--key takes the public key of a security key, a file whose name ends in .pub, and $key is none" ;;
esac
if [ ! -f "$key" ] || [ ! -r "$key" ]; then
  refuse_key "the key $key does not read"
fi
type=''
read -r type _ <"$key" || true
case $type in
sk-ssh-ed25519@openssh.com | sk-ecdsa-sha2-nistp256@openssh.com) ;;
*) refuse_key "the key $key is of the type ${type:-none}" ;;
esac

# The commands the run takes, each from the PATH.
needed="git boom rollway flume sluice"
[ -n "$agent" ] && needed="$needed claude"
lacked=''
for command in $needed; do
  command -v "$command" >/dev/null 2>&1 || lacked="$lacked $command"
done
if [ -n "$lacked" ]; then
  for command in $lacked; do
    echo "$me: the PATH has no $command" >&2
  done
  echo "$me: the run takes git, and boom, rollway, flume and sluice from boomdrive's set${agent:+, and claude, Claude Code}" >&2
  exit 2
fi

# The key as an absolute path, and the private key's path beside it, which
# boom and Rollway hand to ssh-keygen: the key handle, or the public half
# that finds the key in the person's agent.
case $key in
/*) ;;
*) key=$PWD/$key ;;
esac
signing_key=${key%.pub}
sluice_program=$(command -v sluice)

# The caller's session: no variable of Flume's, sluice's, boom's,
# Rollway's, herdr's, Rex's or Claude Code's reaches a command of the run,
# so a run inside an agent's session reaches none of it.
for name in $(env | awk -F= '/^(FLUME|SLUICE|BOOM|ROLLWAY|HERDR|REX|CLAUDE_CODE)_[A-Za-z0-9_]*=/ || /^CLAUDECODE=/ { print $1 }'); do
  unset "$name"
done

# The words of a command as a person would type them, each word with a
# space or a quote in it quoted. The run's words hold no double quote.
words_of() {
  line=''
  for word in "$@"; do
    case $word in
    *\'*) word="\"$word\"" ;;
    '' | *[!A-Za-z0-9_./:=@%+,~-]*) word="'$word'" ;;
    esac
    line="$line${line:+ }$word"
  done
  printf '%s' "$line"
}

# What the run is at, for a failure's words.
step="the run's setup"
child=''

# A failure of the run: what failed and its words, exit 1.
failed() {
  echo "$me: $step failed: $*" >&2
  exit 1
}

# Runs the command in $@ with its output kept in the folder, and the
# terminal on its standard input, as a child the run waits for, so an
# interrupt reaches the run at once. Sets $code; its output is in $out
# and $err.
run_quietly() {
  "$@" >"$out" 2>"$err" <&3 &
  child=$!
  code=0
  wait "$child" || code=$?
  child=''
}

# Runs the command in $@, printing it first and its words after. A
# command that fails ends the run, naming it, its exit and its words.
run() {
  echo "\$ $(words_of "$@")"
  run_quietly "$@"
  cat "$err" "$out"
  [ "$code" -eq 0 ] || failed "$(words_of "$@") exited $code"
}

# Runs the command in $@, printing it first and the words of its
# standard error after; its answer, in $out, is the run's to read. A
# command that fails ends the run, naming it, its exit and its words.
ask() {
  echo "\$ $(words_of "$@")"
  run_quietly "$@"
  if [ "$code" -ne 0 ]; then
    failed "$(words_of "$@") exited $code, saying:
$(cat "$out" "$err")"
  fi
  cat "$err"
}

# Runs the command in $@, which the person's key signs, after saying
# that the key waits for a touch and what the touch signs ($1).
signed() {
  echo "Your key waits for a touch, and its PIN where it asks one: the touch signs $1."
  shift
  run "$@"
}

# The first string of the key $1 in the JSON on standard input, after the
# first key $2 where it is given, unescaped. The run reads its answers
# with no program but the shell's own.
json_string() {
  tr -d '\n' | awk -v key="$1" -v after="${2:-}" '
    function hex(digits, n, i) {
      n = 0
      for (i = 1; i <= length(digits); i++)
        n = n * 16 + index("0123456789abcdef", tolower(substr(digits, i, 1))) - 1
      return n
    }
    {
      text = $0
      if (after != "") {
        i = index(text, "\"" after "\"")
        if (i == 0) exit
        text = substr(text, i + length(after) + 2)
      }
      if (!match(text, "\"" key "\"[ \t]*:[ \t]*\"")) exit
      text = substr(text, RSTART + RLENGTH)
      value = ""
      while (text != "") {
        c = substr(text, 1, 1)
        if (c == "\"") break
        if (c == "\\") {
          c = substr(text, 2, 1)
          if (c == "n") c = "\n"
          else if (c == "t") c = "\t"
          else if (c == "u") {
            c = sprintf("%c", hex(substr(text, 3, 4)))
            text = substr(text, 5)
          }
          text = substr(text, 3)
        } else
          text = substr(text, 2)
        value = value c
      }
      printf "%s", value
    }'
}

# The heading of a step of the run, and the step its failures name.
heading() {
  step="the step $1"
  echo
  echo "$1"
}

# Prints the line that marks a step of the run that stands in for a
# piece of the family not yet built: what the run does, the step that
# replaces it, and the claim that the step follows.
stand_in() {
  echo "stand-in: $*"
}

# Runs the command in $@ for the run's setup, printing nothing but a
# failure, which ends the run, naming the command, its exit and its words.
quietly() {
  run_quietly "$@"
  if [ "$code" -ne 0 ]; then
    failed "$(words_of "$@") exited $code, saying:
$(cat "$out" "$err")"
  fi
}

# The processes the run starts in the background, which keep running
# while it runs: flume host, and sluice's host process.
flume_host=''
sluice_host=''

# Stops the process $1, by TERM, and by KILL where it still runs five
# seconds later.
stop() {
  [ -n "$1" ] || return 0
  kill -TERM "$1" 2>/dev/null || return 0
  tries=0
  while kill -0 "$1" 2>/dev/null && [ "$tries" -lt 50 ]; do
    sleep 0.1
    tries=$((tries + 1))
  done
  kill -KILL "$1" 2>/dev/null
  wait "$1" 2>/dev/null
}

# Starts the command in $@ in the background, its words kept in the
# folder's file named $1.log, and prints it. Sets $started, its process.
start() {
  log=$1
  shift
  echo "\$ $(words_of "$@") &"
  "$@" >"$folder/$log.log" 2>&1 </dev/null &
  started=$!
}

# Waits up to a minute for the process $1, started as `start` does, to
# write words that match $3 to the log of $2, or for the file $3 where $3
# is a path. A process that ends first or never writes them ends the run.
ready() {
  tries=0
  while :; do
    case $3 in
    /*) [ -e "$3" ] && return 0 ;;
    *) grep -q "$3" "$folder/$2.log" 2>/dev/null && return 0 ;;
    esac
    kill -0 "$1" 2>/dev/null || failed "$2 ended, saying:
$(cat "$folder/$2.log")"
    tries=$((tries + 1))
    [ "$tries" -lt 300 ] || failed "$2 was not ready within a minute, saying:
$(cat "$folder/$2.log")"
    sleep 0.2
  done
}

# The end of the run, however it ends: each process the run started is
# stopped, the folder is removed unless --keep is given, and its path
# printed where it stays.
finish() {
  [ -n "$child" ] && stop "$child"
  stop "$flume_host"
  stop "$sluice_host"
  if [ -n "$keep" ]; then
    echo "$me: the run's folder stays: $folder"
    return
  fi
  # sluice keeps each place's scratch outside the folder, under the host
  # user's own /tmp/sluice-<uid>, in a folder of the repository's own,
  # named by the first 10 hex digits of the SHA-1 of the repository's git
  # folder: the run removes its repository's.
  if command -v sha1sum >/dev/null 2>&1; then
    key=$(printf '%s' "$shop/.git" | sha1sum | cut -c1-10)
  elif command -v shasum >/dev/null 2>&1; then
    key=$(printf '%s' "$shop/.git" | shasum -a 1 | cut -c1-10)
  else
    key=''
  fi
  case $key in
  [0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f])
    rm -rf "$(cd /tmp && pwd -P)/sluice-$(id -u)/$key"
    ;;
  esac
  rm -rf "$folder"
}

# One folder holds all the run makes: each tool's settings and stores, by
# the four XDG folders, git's settings, the repository and its origin.
tmp=${TMPDIR:-/tmp}
folder=$(mktemp -d "${tmp%/}/claim-to-main.XXXXXX") || {
  echo "$me: mktemp made no folder under $tmp" >&2
  exit 1
}
folder=$(cd "$folder" && pwd -P)
origin=$folder/origin.git
shop=$folder/shop
trap finish EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
out=$folder/out
err=$folder/err
exec 3<&0

# The run's environment, which every command of the run takes. git reads
# the folder's settings alone, so no setting of the person's signs or
# changes a commit.
mkdir -p "$folder/config" "$folder/data" "$folder/state" "$folder/cache" "$folder/bin"
cat >"$folder/gitconfig" <<'EOF'
[user]
	name = Example
	email = example@example.com
[init]
	defaultBranch = main
[commit]
	gpgsign = false
[tag]
	gpgsign = false
EOF
XDG_CONFIG_HOME=$folder/config
XDG_DATA_HOME=$folder/data
XDG_STATE_HOME=$folder/state
XDG_CACHE_HOME=$folder/cache
GIT_CONFIG_GLOBAL=$folder/gitconfig
GIT_CONFIG_NOSYSTEM=1
PATH=$folder/bin:$PATH
SHELL=$folder/bin/login-shell
export XDG_CONFIG_HOME XDG_DATA_HOME XDG_STATE_HOME XDG_CACHE_HOME
export GIT_CONFIG_GLOBAL GIT_CONFIG_NOSYSTEM PATH SHELL

# The same environment as a file of exports, which the folder's login
# shell and its sluice read: Flume makes a place ready under a scrubbed
# environment, with the PATH that `$SHELL -l` gives, and starts an agent
# with the environment it gives.
quoted() {
  printf "'%s'" "$(printf '%s' "$1" | sed "s/'/'\\\\''/g")"
}
value=''
for name in XDG_CONFIG_HOME XDG_DATA_HOME XDG_STATE_HOME XDG_CACHE_HOME \
  GIT_CONFIG_GLOBAL GIT_CONFIG_NOSYSTEM PATH SHELL; do
  eval "value=\$$name"
  echo "export $name=$(quoted "$value")"
done >"$folder/environment"
cat >"$SHELL" <<EOF
#!/bin/sh
# The run's login shell, which Flume runs as \`\$SHELL -l\`.
. $(quoted "$folder/environment")
case \${1:-} in
-l) shift ;;
-lc)
  shift
  set -- -c "\$@"
  ;;
esac
exec /bin/sh "\$@"
EOF
cat >"$folder/bin/sluice" <<EOF
#!/bin/sh
# sluice, in the run's environment wherever Flume runs it.
. $(quoted "$folder/environment")
exec $(quoted "$sluice_program") "\$@"
EOF
chmod 755 "$SHELL" "$folder/bin/sluice"

echo "The run keeps all it makes in $folder."
echo "The commands of your PATH:"
for command in $needed; do
  quietly "$command" --version
  echo "  $(sed -n 1p "$out")"
done

# The repository, shop, and its origin, a bare repository on disk whose
# HEAD names main. Its first commit holds Flume's settings, which declare
# the unit's kind, the kind's command, and sluice's, whose gate on main
# is one check that the README greets its reader.
quietly git init -q --bare "$origin"
quietly git --git-dir="$origin" symbolic-ref HEAD refs/heads/main
quietly git init -q "$shop"
mkdir -p "$shop/.config/bin"
cat >"$shop/README.md" <<'EOF'
# shop

A throwaway repository of boomdrive's example, claim-to-main.sh.
EOF
if [ -n "$agent" ]; then
  stage='machine = "stage"
params = { agents = [{}], deliverables = ["commits"], prompt = "prompts/greet.md" }'
else
  stage='machine = "command"
params = { command = ["bin/greet"] }'
fi
cat >"$shop/.config/flume.toml" <<EOF
# Flume's settings: a place is a git worktree, and sluice lands it.
[profiles]
place = "git-worktree"
merge_queue = "sluice"

# The unit's kind, whose one stage greets the reader, and whose place
# lands on main once the stage delivers.
[kinds.greet]
title = "Greet the reader"
lands = true

[kinds.greet.regions.main]
initial = "greet"

[kinds.greet.regions.main.states.greet]
$stage
transitions = [{ when = { final = "passed" }, to = "passed" }]

[kinds.greet.regions.main.states.passed]
final = true
EOF
cat >"$shop/.config/sluice.toml" <<'EOF'
# sluice's settings: main's gate is one check that the README greets its
# reader, and a landing pushes main to origin.
[tests]
runner = "command"
command = "grep -q '^Hello, reader' README.md"

[branches.main]
remote = "origin"
EOF
cat >"$shop/.config/bin/greet" <<'EOF'
#!/bin/sh
# The kind's command stage: it writes the greeting at the top of the
# README and commits it.
set -eu
{
  echo "Hello, reader."
  echo
  cat README.md
} >README.md.greeted
mv README.md.greeted README.md
git add README.md
git commit -q -m "docs: greet the reader"
EOF
chmod 755 "$shop/.config/bin/greet"
if [ -n "$agent" ]; then
  mkdir -p "$shop/.config/prompts"
  cat >"$shop/.config/prompts/greet.md" <<'EOF'
{{brief}}

The claim the-readme-greets-its-reader says: The README greets its
reader. Write the line `Hello, reader.` at the top of README.md, and
commit it. That commit is the stage's one deliverable.
EOF
  # Flume's settings in the folder: one pool of one account, Claude Code
  # in the person's own Claude Code home.
  mkdir -p "$XDG_CONFIG_HOME/flume"
  cat >"$XDG_CONFIG_HOME/flume/config.toml" <<'EOF'
[host]
pool = "you"

[pools.you]
strategy = "fill-first"
accounts = [{ name = "you", program = "claude" }]
EOF
fi
quietly git -C "$shop" add -A
quietly git -C "$shop" commit -q -m "chore: start the shop"
quietly git -C "$shop" remote add origin "$origin"
quietly git -C "$shop" push -q origin main
quietly git -C "$shop" remote set-head origin main
quietly git -C "$shop" checkout -q --detach
cd "$folder" || failed "the run cannot enter $folder"

# Claim: boom proposes the claim as an agent's, with its provenance and
# no key, and the person's key accepts the version that boom names. The
# run's Boom store is on the drive local, which syncs nothing.
heading Claim
# A stand-in: each boom and rollway command names the drive local, in
# place of the drive that each tool takes itself. Once each tool takes
# the host's default drive, the run names no drive
# (a-tool-takes-the-named-drive-else-its-repositorys-else-the-default).
stand_in "each boom and rollway command names --drive local. Once each tool takes the host's default drive, the run names no drive (a-tool-takes-the-named-drive-else-its-repositorys-else-the-default)."
# A stand-in: each act that the person's key signs names the key with
# --key, in place of the key that the person names once. Once each tool
# signs with the key that timber's key store holds for the person, no
# command takes --key (timbers-key-store-decides-which-key-signs).
stand_in "each act that your key signs names it with --key. Once each tool signs with the key that timber's key store holds for you, you name your key there once and no command takes --key (timbers-key-store-decides-which-key-signs)."
signed "the first entry of the run's Boom store, which registers your key as the person you" \
  boom --drive local init --person you --key "$signing_key"
ask boom --json --drive local propose invariant the-readme-greets-its-reader \
  "The README greets its reader." \
  --provenance "an agent of boomdrive's example, claim-to-main.sh, on a throwaway repository"
version=$(json_string version <"$out")
[ -n "$version" ] || failed "boom named no version of the claim: $(cat "$out")"
claim=the-readme-greets-its-reader@$version
signed "your accept of the claim $claim" \
  boom --drive local accept "$claim" --key "$signing_key"

# Plan: Rollway takes a draft of one bolt with one unit that names the
# claim, the person's key approves the proposal that Rollway names, and
# Rollway's plan gives the unit queued, with the name, kind and words that
# Flume's launch takes. Rollway's store is on the drive local too. Its
# rollway commands take --drive local and --key as the stand-ins marked
# under Claim.
heading Plan
# A stand-in: the run writes a draft of the plan and hands it to rollway
# propose, in place of a planning run. Once a planning run proposes the
# plan from the accepted claims, the run hands Rollway no draft
# (a-planning-run-plans-new-work-by-reasoning-and-changed-work-by-cheap-packets).
stand_in "the run hands rollway propose a draft of the plan. Once a planning run proposes the plan from the accepted claims, the run hands Rollway no draft (a-planning-run-plans-new-work-by-reasoning-and-changed-work-by-cheap-packets)."
draft=$folder/draft.json
cat >"$draft" <<EOF
{
  "bolts": [
    {
      "repository": "example/shop",
      "name": "greet-the-reader",
      "goal": "The README greets its reader."
    }
  ],
  "units": [
    {
      "repository": "example/shop",
      "bolt": "greet-the-reader",
      "name": "greet",
      "kind": "greet",
      "words": "Greet the reader at the top of the README, as the claim $claim says.",
      "points": 1,
      "claims": ["$claim"]
    }
  ]
}
EOF
echo "The draft of the plan, one bolt with one unit that names the claim:"
cat "$draft"
ask rollway --json --drive local propose "$draft"
proposal=$(json_string proposal <"$out")
[ -n "$proposal" ] || failed "Rollway named no proposal: $(cat "$out")"
echo "Rollway names the proposal $proposal."
signed "your yes on the proposal $proposal" \
  rollway --drive local approve "$proposal" --key "$signing_key"
ask rollway --json --drive local plan
unit=$(json_string name units <"$out")
kind=$(json_string kind units <"$out")
words=$(json_string words units <"$out")
if [ -z "$unit" ] || [ -z "$kind" ] || [ -z "$words" ]; then
  failed "Rollway's plan names no unit: $(cat "$out")"
fi
echo "Rollway's plan queues the unit $unit, of the kind $kind: $words"

# Launch: the run's own flume host, attached to no cloud, and sluice's
# host process, which a host's service manager runs and Flume asks to
# land each place, then Flume's launch of the unit by the plan's kind,
# name and words. Flume's terminal on a host with no multiplexer,
# printed, runs nothing: it prints the line of each start, which the run
# runs in your terminal.
heading Launch
start flume-host flume host --every 2s
flume_host=$started
ready "$flume_host" flume-host "keeps watch over the host"
start sluice-host sluice daemon
sluice_host=$started
ready "$sluice_host" sluice-host "$XDG_STATE_HOME/sluice/host/version"
cd "$shop" || failed "the run cannot enter $shop"
place=$kind--$unit
# A stand-in: the run launches the unit with flume launch by hand, in
# place of Rollway. Once Rollway asks Flume to run each unit, Rollway
# takes this step itself (flume-never-names-a-bolt).
stand_in "the run launches the unit with flume launch by hand. Once Rollway asks Flume to run each unit, Rollway takes this step itself (flume-never-names-a-bolt)."
run flume launch --kind "$kind" --name "$unit" --brief "$words" --recipient you
echo "Flume makes the place $place ready, and prints the line that runs its stage."
tries=0
while :; do
  run_quietly flume status "$place" --json
  printed=$(json_string printed <"$out")
  session=$(json_string stage agent <"$out")
  [ -n "$printed" ] && [ -n "$session" ] && break
  tries=$((tries + 1))
  if [ "$tries" -ge 300 ]; then
    run_quietly flume status "$place"
    failed "Flume printed no line for the stage of $place within five minutes:
$(cat "$out" "$err")"
  fi
  sleep 1
done
echo "\$ $printed"
code=0
sh -c "$printed" <&3 || code=$?
[ "$code" -eq 0 ] || failed "the run of the stage $session exited $code"

# Merge: Flume's waits on the stage's end and on the place's submission,
# which sluice lands on main through the gate's one check; a landing is
# never a person's act. The origin's main then holds the unit's commit.
heading Merge
run flume wait "$place" --stage "$session" --recipient you --confirm --timeout 10m
run flume wait "$place" --submission --recipient you --confirm --timeout 10m
echo "The origin's main, where sluice landed the unit's commit:"
run git --git-dir="$origin" log --format='%h %an: %s' main
run git --git-dir="$origin" show main:README.md
echo
echo "$me: the claim $claim holds on the origin's main."
