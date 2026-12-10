#!/bin/sh
# The workflow release's asks of git-cliff, under cliff.toml, and its
# release commit, in the repository it runs in
# (boomdrives-version-is-git-cliffs-from-its-conventional-commits,
# a-release-tags-a-release-commit-off-main), so root:releases tests what
# the workflow runs:
#
#   release.sh next                    the tag of the next version, from
#                                      the commits since the newest v*
#                                      tag, or nothing where that version
#                                      is tagged already
#   release.sh notes <tag> <versions>  the notes of the same commits,
#                                      released as <tag>, naming the set's
#                                      versions
#   release.sh commit <tag>            the release commit of <tag>, cut
#                                      from HEAD, tagged <tag>
#
# notes names each tool of the set, its version and its least version,
# and each release the set holds back and why, from <versions>: a JSON
# object of each tool's `version`, `least` and `held`, as
# `nix eval --json .#lib.versions.<system>` prints it. It asks git-cliff
# for its context of the release, sets the release's extra.tools to an
# array of { name, version, least } and its extra.held to an array of
# { name, version, why } of each tool whose `held` is an object, each
# sorted by name with jq, and has git-cliff render that context under
# cliff.toml, so the notes stay git-cliff's
# (each-release-names-each-tools-least-version;
# the-set-holds-each-tool-to-its-record-of-the-clouds-its-hosts-sync-with).
# It refuses a versions file that is missing, is not a JSON object, names
# no tool, has a tool whose version or least is not a string, or has a
# tool whose held is neither absent, null, nor an object whose version
# and why are strings (exit 1), naming it and printing no notes.
#
# next and notes ask with --unreleased. A release's tag names its release
# commit, cut from a commit of main, off main's history, so git-cliff's
# walk of main's history never reaches it, and would read every commit
# since the first as unreleased; --unreleased starts the range at the
# newest tag, wherever its commit is: the commits main took since the one
# the release was cut from. Ask for the notes before the release commit
# is tagged, since the range then starts at the new tag.
#
# commit writes the version into HEAD's committed Cargo.toml, Cargo.lock
# and install.sh with set-version.sh, beside this script, and commits
# HEAD's tree with those three files as `chore(release): <tag>`, HEAD its one
# parent, by git's own identity, and tags it <tag>. It reads no file of
# the working tree, so nothing uncommitted reaches a release, and leaves
# the working tree, the index and every branch as they were. It refuses a
# tag that exists (exit 1) and one that is not v<major>.<minor>.<patch>
# (exit 2), making nothing. next and notes write nothing. git-cliff's own
# lines go to standard error.
set -eu

usage() {
  echo "usage: release.sh next | release.sh notes <tag> <versions> | release.sh commit <tag>" >&2
  exit 2
}

# The notes of the commits since the newest tag, released as the tag $1,
# with the tools of the versions file $2.
release_notes() {
  tag=$1
  versions=$2
  if ! [ -f "$versions" ]; then
    echo "release: $versions: no such versions file" >&2
    exit 1
  fi
  if ! jq -e -s '
    length == 1 and (.[0] | type == "object" and length > 0 and all(.[];
      type == "object" and (.version | type) == "string" and (.least | type) == "string"
      and (.held == null or (.held | type == "object"
        and (.version | type) == "string" and (.why | type) == "string"))))
  ' "$versions" >/dev/null 2>&1; then
    echo "release: $versions is not a versions file: a JSON object of each tool's version and least, each a string, and its held, null or the version and why of the release the set holds back" >&2
    exit 1
  fi
  context=$(git-cliff --unreleased --tag "$tag" --context)
  context=$(printf '%s\n' "$context" | jq --slurpfile versions "$versions" '
    ($versions[0] | to_entries | sort_by(.key)) as $entries
    | ($entries | map({ name: .key, version: .value.version, least: .value.least })) as $tools
    | ($entries | map(select(.value.held | type == "object")
      | { name: .key, version: .value.held.version, why: .value.held.why })) as $held
    | map(.extra = ((.extra // {}) + { tools: $tools, held: $held }))
  ')
  printf '%s\n' "$context" | git-cliff --from-context - --strip all
}

# The release commit of the tag $1, cut from HEAD.
release_commit() {
  tag=$1
  printf '%s\n' "$tag" | grep -Eqx 'v[0-9]+\.[0-9]+\.[0-9]+' || {
    echo "release: $tag is not a tag v<major>.<minor>.<patch>" >&2
    exit 2
  }
  if git rev-parse -q --verify "refs/tags/$tag" >/dev/null; then
    echo "release: $tag is a tag already" >&2
    exit 1
  fi
  head=$(git rev-parse --verify "HEAD^{commit}")
  work=$(mktemp -d)
  trap 'rm -rf "$work"' EXIT
  for file in Cargo.toml Cargo.lock install.sh; do
    git cat-file blob "$head:$file" >"$work/$file"
  done
  sh "$(dirname "$0")/set-version.sh" "${tag#v}" "$work"
  GIT_INDEX_FILE=$work/index git read-tree "$head"
  for file in Cargo.toml Cargo.lock install.sh; do
    mode=$(git ls-tree "$head" -- "$file" | awk '{ print $1 }')
    blob=$(git hash-object -w --no-filters "$work/$file")
    GIT_INDEX_FILE=$work/index git update-index --cacheinfo "$mode,$blob,$file"
  done
  tree=$(GIT_INDEX_FILE=$work/index git write-tree)
  commit=$(git commit-tree "$tree" -p "$head" -m "chore(release): $tag")
  git tag "$tag" "$commit"
  echo "release: $tag names $commit, cut from $head" >&2
}

case ${1:-} in
next)
  [ $# -eq 1 ] || usage
  tag=$(git-cliff --unreleased --bumped-version)
  if git rev-parse -q --verify "refs/tags/$tag" >/dev/null; then
    echo "release: $tag is released already" >&2
  else
    printf '%s\n' "$tag"
  fi
  ;;
notes)
  [ $# -eq 3 ] || usage
  release_notes "$2" "$3"
  ;;
commit)
  [ $# -eq 2 ] || usage
  release_commit "$2"
  ;;
*)
  usage
  ;;
esac
