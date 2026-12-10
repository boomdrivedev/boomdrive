#!/bin/sh
# The nix project's type check and test: the nix devenv.nix pins evaluates
# nix/tests, offline and read-only, against a dummy store whose store
# directory is none of the host's. So it computes every path and writes
# none, reads the flake's inputs where the devenv shell fetched them
# (BOOMDRIVE_FLAKE_INPUTS) as plain files, and needs neither the network
# nor the nix daemon, which the gate's sandbox denies. Its configuration,
# caches and state are a scratch folder's, never the host's or the home's.
# The test also runs the activation's cases, nix/tests/activate.sh, the
# way in's, nix/tests/way-in.sh, the login lines' of the check caches,
# nix/tests/caches.sh, the places' compiler cache server's refresh's,
# nix/tests/caches-refresh.sh, millpond's tick's,
# nix/tests/millpond-tick.sh, the bound's of each interval job,
# nix/tests/interval-bound.sh, and the store trees' check's,
# nix/tests/store-trees.sh, by sh in scratch folders. The type check also
# runs nix/store-trees.sh on nix/tests' `trees`, each store version that
# nix/stores.nix offers, so the gate holds each recorded tree to the
# tool's own folder at its tag. Each failure is one line,
# nix: <case>: <what>.
set -eu

case ${1:-} in
typecheck | test) check=$1 ;;
*)
  echo "usage: sh nix/check.sh typecheck|test" >&2
  exit 2
  ;;
esac

if [ -z "${BOOMDRIVE_FLAKE_INPUTS:-}" ]; then
  echo "nix: $check: BOOMDRIVE_FLAKE_INPUTS is not set: the devenv shell sets it" >&2
  exit 1
fi

scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
mkdir "$scratch/conf"
unset NIX_CONFIG NIX_PATH
NIX_CONF_DIR="$scratch/conf"
NIX_USER_CONF_FILES="$scratch/conf/nix.conf"
XDG_CACHE_HOME="$scratch/cache"
XDG_CONFIG_HOME="$scratch/config"
XDG_DATA_HOME="$scratch/data"
XDG_STATE_HOME="$scratch/state"
export NIX_CONF_DIR NIX_USER_CONF_FILES XDG_CACHE_HOME XDG_CONFIG_HOME \
  XDG_DATA_HOME XDG_STATE_HOME

# The attribute `$1` of nix/tests, evaluated as a string.
evaluated() {
  nix eval --raw --offline --read-only --impure \
    --store 'dummy://?store=/boomdrive-check/store' \
    --extra-experimental-features nix-command \
    --file nix/tests "$1"
}

failures=$(evaluated "$check")
if [ "$check" = typecheck ]; then
  offered=$(evaluated trees)
  trees=$(printf '%s\n' "$offered" | sh nix/store-trees.sh)
  failures=$(printf '%s\n%s\n' "$failures" "$trees" | sed '/^$/d')
fi
if [ "$check" = test ]; then
  activation=$(sh nix/tests/activate.sh)
  wayIn=$(sh nix/tests/way-in.sh)
  caches=$(sh nix/tests/caches.sh)
  refresh=$(sh nix/tests/caches-refresh.sh)
  tick=$(sh nix/tests/millpond-tick.sh)
  bound=$(sh nix/tests/interval-bound.sh)
  trees=$(sh nix/tests/store-trees.sh)
  failures=$(printf '%s\n%s\n%s\n%s\n%s\n%s\n%s\n%s\n' "$failures" "$activation" "$wayIn" "$caches" "$refresh" "$tick" "$bound" "$trees" | sed '/^$/d')
fi

if [ -n "$failures" ]; then
  printf '%s\n' "$failures"
  exit 1
fi
echo "nix: $check: every case holds"
