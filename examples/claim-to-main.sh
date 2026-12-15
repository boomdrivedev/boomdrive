#!/bin/sh
# claim-to-main.sh: boomdrive's example of the family at work. One run, on
# a throwaway repository, shows boom, Rollway, Flume and sluice take one
# claim to main: boom proposes a claim and the person's key accepts it,
# Rollway plans one unit on it and the key approves the plan, Flume
# launches the unit, and sluice lands its commit on main. The person's
# own security key signs, with a touch for each signed act
# (timbers-key-store-decides-which-key-signs-and-an-ssh-key-is-the-fallback).
# It reads no file but its own and the key's public half, so a copy of it
# alone runs. `--help` says what it needs.
#
#   sh claim-to-main.sh [--key <path>] [--agent] [--keep]
set -u

me=claim-to-main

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
