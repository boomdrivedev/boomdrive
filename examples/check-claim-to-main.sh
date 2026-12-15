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
  chmod head tail wc sleep date dirname basename id uname cut sort ls touch git; do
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
stubs=$scratch/stubs
mkdir -p "$stubs"
for stub in boom rollway flume sluice claude; do
  cat >"$stubs/$stub" <<EOF
#!/bin/sh
echo "$stub \$*" >>"\$STUB_LOG"
EOF
done
chmod +x "$stubs"/*

shells="sh"
[ -n "${BOOMDRIVE_MAC_SH:-}" ] && shells="sh mac"

# Runs the script under the shell `$shell` for the scenario `$1`, from the
# folder of keys, with the stubs `$with` names and the arguments after
# it, and no terminal on its standard input. Sets $code, $said, $log and
# $tmp, the folder the script's mktemp makes its folder in.
run() {
  case_dir=$scratch/$shell/$1
  shift
  home=$case_dir/home
  bin=$case_dir/bin
  tmp=$case_dir/tmp
  log=$case_dir/log
  mkdir -p "$home/.ssh" "$bin" "$tmp"
  cp "$keys/sk.pub" "$home/.ssh/id_ed25519_sk.pub"
  : >"$log"
  for stub in $with; do
    cp "$stubs/$stub" "$bin/$stub"
  done
  if [ "$shell" = mac ]; then
    runner="$BOOMDRIVE_MAC_SH --posix"
  else
    runner="sh"
  fi
  code=0
  # shellcheck disable=SC2086 # $runner is a shell and its flag.
  said=$(cd "$keys" && env -i HOME="$home" PATH="$bin:$tools" TMPDIR="$tmp" \
    STUB_LOG="$log" \
    $runner "$script" "$@" 2>&1 </dev/null) || code=$?
}

# Whether the scenario's run made no folder and ran no stub.
untouched() {
  [ ! -s "$log" ] && [ -z "$(ls -A "$tmp")" ]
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
done

exit "$status"
