#!/bin/sh
# Each recorded tree of a store version is the tool's own folder's
# (the-set-holds-each-tool-to-its-record-of-the-clouds-its-hosts-sync-with;
# a-released-schema-version-never-changes): nix cannot compute a git tree,
# since a tree object holds raw object ids and a nix string holds no NUL
# byte. It reads one line for each offered version on standard input,
#
#   <tool> <version> <folder name> <folder path> <tree>
#
# and computes the git tree of the folder at <folder path> as git names it
# in a repository that commits it, by adding it to the index of a scratch
# repository and writing that index's tree. That git reads no
# configuration of the host's or the home's, and has no remote to reach.
# It prints one line for each folder that is missing or whose tree is not
# <tree>, nix: <case>: <what>, naming the tool, the version, the folder
# name and both trees, and nothing where every tree holds. It exits 0, as
# the evaluated cases do: nix/check.sh adds its lines to the failures.
set -eu

named="Each recorded tree is the tool's own"

scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_OBJECT_DIRECTORY \
  GIT_ALTERNATE_OBJECT_DIRECTORIES GIT_CONFIG GIT_CONFIG_PARAMETERS \
  GIT_CONFIG_COUNT GIT_NAMESPACE GIT_CEILING_DIRECTORIES
GIT_CONFIG_NOSYSTEM=1
GIT_CONFIG_GLOBAL=/dev/null
HOME=$scratch
XDG_CONFIG_HOME=$scratch
GIT_TERMINAL_PROMPT=0
export GIT_CONFIG_NOSYSTEM GIT_CONFIG_GLOBAL HOME XDG_CONFIG_HOME \
  GIT_TERMINAL_PROMPT
repository=$scratch/repository.git
git init -q --bare --template= "$repository"

# The git tree of the folder `$1`, as a repository that commits it names
# it: every file the folder holds, ignored or not, since a tool's tagged
# source holds only what its repository commits.
tree_of() {
  rm -f "$scratch/index"
  (
    cd "$1"
    GIT_DIR=$repository GIT_WORK_TREE=. GIT_INDEX_FILE=$scratch/index \
      git add --all --force -- . &&
      GIT_DIR=$repository GIT_INDEX_FILE=$scratch/index git write-tree
  )
}

while read -r tool version name path recorded; do
  if [ -z "$tool" ]; then
    continue
  fi
  if [ -z "$recorded" ]; then
    echo "nix: $named: the line $tool $version $name $path does not give a tool, a version, a folder name, a folder path and a tree"
  elif ! [ -d "$path" ]; then
    echo "nix: $named: $tool's version $version has no folder $name in its source, and nix/stores.nix records its tree $recorded"
  elif ! found=$(tree_of "$path" 2>"$scratch/error"); then
    echo "nix: $named: git computes no tree of $tool's version $version, $name: $(tr '\n' ' ' <"$scratch/error")"
  elif [ "$found" != "$recorded" ]; then
    echo "nix: $named: $tool's version $version, $name, has the tree $found, and nix/stores.nix records $recorded"
  fi
done
