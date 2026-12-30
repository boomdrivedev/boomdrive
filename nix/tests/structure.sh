#!/bin/sh
# The cases of the root that `check-structure` takes, which nix/check.sh
# test runs beside the evaluated ones: each runs
# nix/devenv/check-structure.sh by bash in a scratch copy of a repository's
# files, with .git or without, from the root and from a folder below it. A
# stand-in for LikeC4 writes down each command it is given and the drawing
# it finds, so a case reads what was checked. git looks for no repository
# above the scratch folder and reads no configuration of the host's. It
# prints each failure as one line, nix: <case>: <what>, and nothing where
# every case holds.
set -eu

program=$(cd "$(dirname "$0")/../devenv" && pwd)/check-structure.sh
scratch=$(cd "$(mktemp -d)" && pwd -P)
trap 'rm -rf "$scratch"' EXIT
cases=0

unset GIT_DIR GIT_WORK_TREE
GIT_CEILING_DIRECTORIES=$scratch
GIT_CONFIG_GLOBAL=/dev/null
GIT_CONFIG_NOSYSTEM=1
export GIT_CEILING_DIRECTORIES GIT_CONFIG_GLOBAL GIT_CONFIG_NOSYSTEM

mkdir "$scratch/bin"
cat >"$scratch/bin/likec4" <<'LIKEC4'
#!/bin/sh
echo "$1 $(cat structure/drawing.c4)" >>"$STRUCTURE_SEEN"
LIKEC4
chmod +x "$scratch/bin/likec4"

# A case's copy of a repository's files, its drawing a text of its own.
fresh() {
  cases=$((cases + 1))
  dir=$scratch/$cases
  root=$dir/root
  mkdir -p "$root/structure" "$root/below/it"
  echo "drawing-$cases" >"$root/structure/drawing.c4"
  : >"$dir/seen"
}

# The program run in the folder `$1`, its words and its exit kept.
check() {
  status=0
  words=$(cd "$1" && PATH="$scratch/bin:$PATH" STRUCTURE_SEEN="$dir/seen" bash "$program" 2>&1) || status=$?
}

# A failure of the case `$1` unless the whole drawing was checked.
checked() {
  if [ "$status" != 0 ]; then
    echo "nix: $1: check-structure exits $status: $(printf '%s' "$words" | tr '\n' ' ')"
  fi
  if [ "$(cat "$dir/seen")" != "validate drawing-$cases
format drawing-$cases" ]; then
    echo "nix: $1: LikeC4 is given $(tr '\n' ' ' <"$dir/seen"), not the drawing to validate and to format"
  fi
}

# A failure of the case `$1` unless the run failed with the words `$2` and
# LikeC4 was given nothing.
refused() {
  if [ "$status" != 1 ]; then
    echo "nix: $1: check-structure exits $status, not 1"
  fi
  case $words in
  *"$2"*) ;;
  *) echo "nix: $1: check-structure says $(printf '%s' "$words" | tr '\n' ' '), not $2" ;;
  esac
  if [ -s "$dir/seen" ]; then
    echo "nix: $1: LikeC4 is given $(tr '\n' ' ' <"$dir/seen"), not nothing"
  fi
}

fresh
check "$root"
checked "The structure's check without git, at the root"

fresh
check "$root/below/it"
refused "The structure's check without git, below the root" "can't find the root of the repository, so nothing is checked: git names none here, and $root/below/it holds no structure/"

fresh
rm "$root/structure/drawing.c4"
check "$root"
refused "The structure's check without git, with no drawing" "$root/structure holds no drawing"

fresh
git init -q -b main "$root"
check "$root"
checked "The structure's check with git, at the root"

fresh
git init -q -b main "$root"
check "$root/below/it"
checked "The structure's check with git, below the root"
