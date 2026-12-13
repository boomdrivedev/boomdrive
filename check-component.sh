#!/bin/sh
# shellcheck disable=SC2016 # awk programs name their own $fields.
# The component flake and the notes leave out the same paths, the site's
# (boomdrives-version-is-git-cliffs-from-its-conventional-commits): each
# file git tracks is held by a pattern of the component flake's paths in
# .config/timber.toml, which timber's publish versions, or by one of
# cliff.toml's exclude_paths under [git], which the notes leave out, and
# never by both. So a landing that changes only the site makes no version
# and is in no notes, and every other landing is read by timber's publish
# and git-cliff alike. It fails, with one line for each file that neither
# holds and each that both hold, naming it. Each pattern is tested with
# the shell's case, whose `*` matches `/` too, as timber's and
# git-cliff's glob matching do. root:component runs it on the tree, and
# root:releases on scratch repositories with each break planted.
#
#   sh check-component.sh [<root>]
#
# <root> is the folder this script is in where it is not given.
set -u

[ $# -le 1 ] || {
  echo "usage: check-component.sh [<root>]" >&2
  exit 2
}
root=${1:-$(dirname "$0")}

status=0
fail() {
  echo "component: $*" >&2
  status=1
}

# The strings of the array `$1` in the TOML table that `$2`'s awk test
# picks, a line each: every table `[[component]]` whose name is flake, or
# the table `[git]`.
strings() {
  awk -v key="$1" -v pick="$2" '
    function flush() {
      if (pick == "flake" && table == "[[component]]" && name == "flake") printf "%s", found
      if (pick == "git" && table == "[git]") printf "%s", found
      found = ""
      name = ""
    }
    /^\[/ {
      flush()
      table = $0
      sub(/[[:space:]]*(#.*)?$/, "", table)
      next
    }
    /^name[[:space:]]*=/ {
      value = $0
      sub(/^name[[:space:]]*=[[:space:]]*"/, "", value)
      sub(/".*/, "", value)
      name = value
    }
    $0 ~ "^" key "[[:space:]]*=" { inside = 1 }
    inside {
      line = $0
      sub(/#.*/, "", line)
      while (match(line, /"[^"]*"/)) {
        found = found substr(line, RSTART + 1, RLENGTH - 2) "\n"
        line = substr(line, RSTART + RLENGTH)
      }
      if (line ~ /\]/) inside = 0
    }
    END { flush() }
  '
}

paths=$(strings paths flake <"$root/.config/timber.toml") || exit 1
excluded=$(strings exclude_paths git <"$root/cliff.toml") || exit 1
[ -n "$paths" ] ||
  fail ".config/timber.toml declares no [[component]] flake with paths"
[ -n "$excluded" ] ||
  fail "cliff.toml gives no exclude_paths under [git]"

# Whether one of the patterns `$2`, a line each, holds the file `$1`. The
# patterns are split at newlines alone, and never expanded as file names.
holds() {
  for pattern in $2; do
    # shellcheck disable=SC2254 # the pattern is matched as a pattern.
    case $1 in
    $pattern) return 0 ;;
    esac
  done
  return 1
}
set -f
IFS='
'

files=$(git -C "$root" -c core.quotepath=off ls-files) || {
  fail "git ls-files does not list $root's files"
  exit 1
}

# Each tracked file that neither holds or both hold, a line each.
found=$(printf '%s\n' "$files" | while IFS= read -r file; do
  [ -n "$file" ] || continue
  in_paths=no
  in_excluded=no
  holds "$file" "$paths" && in_paths=yes
  holds "$file" "$excluded" && in_excluded=yes
  if [ "$in_paths" = no ] && [ "$in_excluded" = no ]; then
    echo "$file is in neither the component flake's paths in .config/timber.toml nor cliff.toml's exclude_paths"
  elif [ "$in_paths" = yes ] && [ "$in_excluded" = yes ]; then
    echo "$file is in both the component flake's paths in .config/timber.toml and cliff.toml's exclude_paths"
  fi
done)
if [ -n "$found" ]; then
  printf '%s\n' "$found" | while IFS= read -r line; do
    echo "component: $line" >&2
  done
  status=1
fi

if [ "$status" -eq 0 ]; then
  echo "component: the component flake's paths and cliff.toml's exclude_paths leave out the same paths, the site's, and hold every tracked file between them"
fi
exit "$status"
