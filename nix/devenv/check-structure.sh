#!/usr/bin/env bash
# The command `check-structure` of structure.nix, which gives it its programs and,
# as `$1`, the folder of the shared part, or nothing in the repository that holds it.
# The root is the one git names. Where git names none, as in a build on a
# repository's files alone, it is the present folder, which has to hold
# `structure/`: a folder below the root is refused.
set -euo pipefail

shared=${1:-}
if ! root="$(git rev-parse --show-toplevel 2>/dev/null)"; then
  root="$PWD"
  if [ ! -d "$root/structure" ]; then
    echo "check-structure: can't find the root of the repository, so nothing is checked: git names none here, and $root holds no structure/. Run it at the root." >&2
    # Git's own reason, which can be another than a missing .git.
    git rev-parse --show-toplevel >&2 || true
    exit 1
  fi
fi
# LikeC4 passes a folder that holds no drawing.
if [ ! -d "$root/structure" ] || [ -z "$(find "$root/structure" -name '*.c4' -print -quit)" ]; then
  echo "$root/structure holds no drawing" >&2
  exit 1
fi
copy="$(mktemp -d)"
trap 'rm -rf "$copy"' EXIT
# LikeC4 prints a file's real path, which the lines below shorten.
cd "$copy"
real="$(pwd -P)"
cp -R "$root/structure" structure
if [ -n "$shared" ]; then
  mkdir .structure
  ln -s "$shared" .structure/boomdrive
fi
likec4_here() {
  likec4 "$@" 2>&1 | sed "s#$real/##g"
}
failed=0
likec4_here validate structure --max-warnings 0 || failed=1
likec4_here format --check structure || failed=1
exit "$failed"
