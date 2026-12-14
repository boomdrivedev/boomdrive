#!/bin/sh
# The policy library's lint, policies:lint. A released format never
# changes, so every policy keeps its meaning under the format it names
# (a-policy-names-its-format-and-every-released-format-stays-readable):
# each format schema that the newest library release, the newest
# policies-v* tag by version, holds is the same JSON value at the checked
# revision, and is still there. It compares values, never bytes, so a
# change of layout alone is no change. The newest tag is enough, since
# each release holds every earlier one's schemas. It fails with one line
# for each schema that changed or is gone, naming it and the tag; with no
# library release yet, it passes.
#
#   sh policies/check-formats.sh [<root>]
#
# <root> is the repository this script is in where it is not given.
set -u

[ $# -le 1 ] || {
  echo "usage: check-formats.sh [<root>]" >&2
  exit 2
}
root=${1:-$(dirname "$0")/..}

status=0
fail() {
  echo "policies: $*" >&2
  status=1
}

# A prerelease sorts before its release, as SemVer orders them.
tag=$(git -C "$root" -c versionsort.suffix=- tag --list 'policies-v*' --sort=-version:refname | head -n 1)
if [ -z "$tag" ]; then
  echo "policies: no format is released yet: the repository has no policies-v* tag"
  exit 0
fi

released=$(git -C "$root" ls-tree -r --name-only "$tag" -- policies/format/ | grep '\.schema\.json$')
for schema in $released; do
  if [ ! -f "$root/$schema" ]; then
    fail "$schema: $tag released it, and it is gone: a released format never changes"
    continue
  fi
  then_value=$(git -C "$root" show "$tag:$schema" | jq -S . 2>&1)
  now_value=$(jq -S . "$root/$schema" 2>&1)
  if [ "$then_value" != "$now_value" ]; then
    fail "$schema: it changed since $tag released it: a released format never changes, and a new one is a schema of its own"
  fi
done

[ $status -ne 0 ] || echo "policies: each format $tag released is unchanged"
exit $status
