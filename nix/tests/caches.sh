#!/bin/sh
# The login lines' cases (design Decision 4 of the change
# an-agents-checks-share-the-hosts-caches-with-the-merge-queue), which
# nix/check.sh test runs beside the evaluated ones: each runs
# nix/modules/caches.sh by sh in a scratch folder of its own, after the
# four variables caches.nix writes before it, the set's user's home,
# rustc's wrapper, the compiler cache and the places' socket, with a
# scratch HOME, from an environment of the case's own. Where the case's
# places' server answers, a socket is made at its path by node, which the
# devenv shell pins. Each run prints, as the lines leave them, each
# variable the lines may set, `<name>=<value>` where it is exported and
# `<name> unset` where it is not, then each of the four that is still
# set. It prints each failure as one line, nix: <case>: <what>, and
# nothing where every case holds.
set -eu

lines=$(cd "$(dirname "$0")/../modules" && pwd)/caches.sh
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
cases=0

# A case's folder: the set's user's home, rustc's wrapper, the compiler
# cache and the places' socket's path, short enough for a socket.
fresh() {
  cases=$((cases + 1))
  dir=$scratch/$cases
  home=$dir/alice
  wrapper=$dir/bin/boomdrive-sccache-places
  cache=$dir/sccache
  socket=$dir/places.sock
  mkdir -p "$home"
}

# The places' server answering: a socket at its path, which outlives node.
# A node that fails is told by the case that finds no socket.
answering() {
  node -e 'require("net").createServer().listen(process.argv[1], () => process.exit(0))' "$socket" || true
}

# The lines run by sh, as a login runs them, with HOME `$1` and the
# variables `$2...`, each `<name>=<value>`, and nothing else but PATH.
login() {
  shellHome=$1
  shift
  {
    printf "boomdrive_caches_home='%s'\n" "$home"
    printf "boomdrive_caches_wrapper='%s'\n" "$wrapper"
    printf "boomdrive_caches_dir='%s'\n" "$cache"
    printf "boomdrive_caches_socket='%s'\n" "$socket"
    cat "$lines"
    cat <<'REPORT'
for variable in MOON_CACHE_SHARED_WORKTREE_CACHE MOON_CACHE RUSTC_WRAPPER SCCACHE_DIR SCCACHE_SERVER_UDS SCCACHE_LOCAL_RW_MODE; do
  if value=$(printenv "$variable"); then
    echo "$variable=$value"
  else
    echo "$variable unset"
  fi
done
for variable in boomdrive_caches_home boomdrive_caches_wrapper boomdrive_caches_dir boomdrive_caches_socket; do
  eval "set=\${$variable+set}"
  if [ -n "$set" ]; then
    echo "$variable set"
  fi
done
REPORT
  } >"$dir/login.sh"
  env -i PATH="$PATH" HOME="$shellHome" "$@" sh "$dir/login.sh"
}

# A failure of the case `$1` where the lines leave `$2`, not `$3`.
leaves() {
  if [ "$2" != "$3" ]; then
    echo "nix: $1: the lines leave $(printf '%s' "$2" | tr '\n' ' '), not $(printf '%s' "$3" | tr '\n' ' ')"
  fi
}

named="The set's user, its places' server answering"
fresh
answering
if [ -S "$socket" ]; then
  leaves "$named" "$(login "$home" RUSTC_WRAPPER=before)" "MOON_CACHE_SHARED_WORKTREE_CACHE=true
MOON_CACHE=read
RUSTC_WRAPPER=$wrapper
SCCACHE_DIR=$cache
SCCACHE_SERVER_UDS=$socket
SCCACHE_LOCAL_RW_MODE=READ_ONLY"
else
  echo "nix: $named: node made no socket at $socket"
fi

# Nothing at the places' socket's path, nor a file that is no socket.
named="The set's user, no places' server"
fresh
expected="MOON_CACHE_SHARED_WORKTREE_CACHE=true
MOON_CACHE=read
RUSTC_WRAPPER=before
SCCACHE_DIR=before
SCCACHE_SERVER_UDS unset
SCCACHE_LOCAL_RW_MODE unset"
leaves "$named" "$(login "$home" RUSTC_WRAPPER=before SCCACHE_DIR=before)" "$expected"
: >"$socket"
leaves "$named" "$(login "$home" RUSTC_WRAPPER=before SCCACHE_DIR=before)" "$expected"

named="Another user"
fresh
answering
leaves "$named" "$(login "$dir/bob" MOON_CACHE=before RUSTC_WRAPPER=before)" "MOON_CACHE_SHARED_WORKTREE_CACHE unset
MOON_CACHE=before
RUSTC_WRAPPER=before
SCCACHE_DIR unset
SCCACHE_SERVER_UDS unset
SCCACHE_LOCAL_RW_MODE unset"
