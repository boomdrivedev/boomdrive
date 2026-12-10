#!/bin/sh
# The cases of the check that each recorded tree of a store version is the
# tool's own folder's
# (the-set-holds-each-tool-to-its-record-of-the-clouds-its-hosts-sync-with),
# which nix/check.sh test runs beside the evaluated ones: each runs
# nix/store-trees.sh on a line of the case's, in a scratch folder of its
# own, against a folder `schema/v1` that a scratch repository commits, of
# a file, an executable file and a folder of its own. That repository's
# git reads no configuration of the host's or the home's. It prints each
# failure as one line, nix: <case>: <what>, and nothing where every case
# holds.
set -eu

trees=$(cd "$(dirname "$0")/.." && pwd)/store-trees.sh
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_CONFIG_PARAMETERS GIT_CONFIG_COUNT
GIT_CONFIG_NOSYSTEM=1
GIT_CONFIG_GLOBAL=/dev/null
GIT_AUTHOR_NAME=Ada
GIT_AUTHOR_EMAIL=ada@example.com
GIT_COMMITTER_NAME=Ada
GIT_COMMITTER_EMAIL=ada@example.com
export GIT_CONFIG_NOSYSTEM GIT_CONFIG_GLOBAL GIT_AUTHOR_NAME GIT_AUTHOR_EMAIL \
  GIT_COMMITTER_NAME GIT_COMMITTER_EMAIL

# A tool's source, committed: schema/v1 of a file, an executable file and a
# folder of its own, and its tree as the commit names it.
source=$scratch/source
mkdir -p "$source/schema/v1/events"
printf '%s\n' '{"type": "object"}' >"$source/schema/v1/store.json"
printf '%s\n' '#!/bin/sh' 'exit 0' >"$source/schema/v1/check.sh"
chmod +x "$source/schema/v1/check.sh"
printf '%s\n' '{"type": "string"}' >"$source/schema/v1/events/ended.json"
git init -q "$source"
git -C "$source" add schema
git -C "$source" commit -q -m "a schema"
own=$(git -C "$source" rev-parse HEAD:schema/v1)
other=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa

# What nix/store-trees.sh prints for the line `$1`.
checked() {
  printf '%s\n' "$1" | sh "$trees"
}

# A failure of the case `$1` unless `$2` is one line that holds each of
# the words after it.
one() {
  named=$1
  found=$2
  shift 2
  if [ "$(printf '%s\n' "$found" | sed '/^$/d' | wc -l | tr -d ' ')" != 1 ]; then
    echo "nix: $named: the check gives $(printf '%s' "$found" | tr '\n' ' '), not one line"
    return
  fi
  for word in "$@"; do
    case $found in
    *"$word"*) ;;
    *) echo "nix: $named: the check gives $found, which does not name $word" ;;
    esac
  done
}

one "A tree other than the folder's" \
  "$(checked "boom 1 schema/v1 $source/schema/v1 $other")" \
  boom "version 1" schema/v1 "$own" "$other"

one "A missing folder" \
  "$(checked "sluice 6 schema/v6 $source/schema/v6 $own")" \
  sluice "version 6" schema/v6

found=$(checked "boom 1 schema/v1 $source/schema/v1 $own")
if [ -n "$found" ]; then
  echo "nix: The folder's own tree: the check gives $(printf '%s' "$found" | tr '\n' ' ')"
fi
