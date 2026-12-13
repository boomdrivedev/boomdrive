#!/bin/sh
# shellcheck disable=SC2016 # awk programs name their own $fields.
# No file of the tree names Boomdrive's version, and no workflow line
# makes a commit, a tag or a release (no-file-of-a-tree-carries-a-version;
# a-versions-tag-names-the-commit-that-main-landed): timber's publish,
# which the workflow publish runs, names and tags each version of the set
# from its Conventional Commits.
# It fails, with one line for each finding that names the file and what
# it found, where Cargo.toml's [workspace.package] gives a version, where
# a crate that [workspace] members lists gives a version or
# version.workspace in its [package], where install.sh sets version= at
# any indent, where a line of a workflow under .github/workflows/ runs
# git commit, git tag, git push or gh release, and where cliff.toml names
# an output under [changelog] or holds a [bump]. It reads no Cargo.lock,
# whose 0.0.0 for each crate is cargo's record of a crate that names no
# version. root:versions runs it on the tree, and root:releases on
# scratch copies with each break planted.
#
#   sh check-versions.sh [<root>]
#
# <root> is the folder this script is in where it is not given.
set -u

[ $# -le 1 ] || {
  echo "usage: check-versions.sh [<root>]" >&2
  exit 2
}
root=${1:-$(dirname "$0")}

status=0
fail() {
  echo "versions: $*" >&2
  status=1
}

# $1 without its leading blanks.
trimmed() {
  printf '%s\n' "$1" | sed 's/^[[:space:]]*//'
}

# The version Cargo.toml gives under [workspace.package], or nothing.
workspace=$(awk '
  /^\[/ { section = $0 }
  section == "[workspace.package]" && /^version[[:space:]]*=/ {
    sub(/^version[[:space:]]*=[[:space:]]*/, "")
    print
    exit
  }
' "$root/Cargo.toml") || exit 1
[ -z "$workspace" ] ||
  fail "Cargo.toml gives version = $workspace under [workspace.package]"

# The paths [workspace] members lists, a line each.
members=$(awk '
  /^\[/ { section = $0 }
  section == "[workspace]" && /^members *= *\[/ { inside = 1 }
  inside {
    line = $0
    sub(/#.*/, "", line)
    while (match(line, /"[^"]*"/)) {
      print substr(line, RSTART + 1, RLENGTH - 2)
      line = substr(line, RSTART + RLENGTH)
    }
    if (line ~ /\]/) inside = 0
  }
' "$root/Cargo.toml")
[ -n "$members" ] || fail "Cargo.toml lists no members under [workspace]"

for member in $members; do
  manifest=$member/Cargo.toml
  if [ ! -f "$root/$manifest" ]; then
    fail "$manifest, of a member Cargo.toml lists, is not there"
    continue
  fi
  # Each line of the crate's [package] that gives it a version.
  awk '
    /^\[/ { section = $0 }
    section == "[package]" && /^version([[:space:]]*=|\.workspace)/ { print }
  ' "$root/$manifest" | while IFS= read -r line; do
    echo "versions: $manifest gives $line under [package]" >&2
    echo failed
  done | grep -q failed && status=1
done

# The install's version=, at any indent.
grep -n '^[[:space:]]*version=' "$root/install.sh" | while IFS= read -r line; do
  echo "versions: install.sh sets $(trimmed "${line#*:}") at line ${line%%:*}" >&2
  echo failed
done | grep -q failed && status=1

# Each line of a workflow that makes a commit, a tag or a release, or
# pushes, its comments aside.
if [ -d "$root/.github/workflows" ]; then
  for workflow in "$root"/.github/workflows/*; do
    [ -f "$workflow" ] || continue
    name=.github/workflows/${workflow##*/}
    grep -nE '(^|[^[:alnum:]_-])(git[[:space:]]+(commit|tag|push)|gh[[:space:]]+release)([^[:alnum:]_-]|$)' "$workflow" |
      grep -vE '^[0-9]+:[[:space:]]*#' | while IFS= read -r line; do
      echo "versions: $name runs, at line ${line%%:*}: $(trimmed "${line#*:}")" >&2
      echo failed
    done | grep -q failed && status=1
  done
fi

# cliff.toml's output under [changelog], and its [bump].
awk '
  /^\[/ { section = $0 }
  section == "[changelog]" && /^output[[:space:]]*=/ { print "output" }
  /^\[bump\]/ { print "[bump]" }
' "$root/cliff.toml" | while IFS= read -r key; do
  if [ "$key" = output ]; then
    echo "versions: cliff.toml names an output under [changelog], so a release would take a commit of its changelog" >&2
  else
    echo "versions: cliff.toml holds [bump], and timber's version rule gives the bump" >&2
  fi
  echo failed
done | grep -q failed && status=1

if [ "$status" -eq 0 ]; then
  echo "versions: no manifest, install.sh or cliff.toml names a version, and no workflow line makes a commit, a tag or a release: timber's publish, which the workflow publish runs, tags each version"
fi
exit "$status"
