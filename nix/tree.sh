#!/bin/sh
# nix:tree: the runner's package names the root tree of the flake's whole
# tracked source, so two commits that hold one tree give one runner, and a
# change to any tracked file gives another
# (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree).
# It clones the commit the checkout is at into a scratch folder, makes a
# second commit of the same tree and a third that adds a line to
# README.md, and for the host's system evaluates the runner at each,
# builds it at the first and the second, and builds its tree at the first
# and the third. It holds that the two builds give one path and the third
# commit another, that each built tree is git's tree of its commit, and
# that the built runner's --version names the first commit's tree. git
# and nix keep their home, caches and configuration in the scratch folder,
# which it removes (a-test-reads-no-file-of-its-hosts-home). Each failure
# is one line, nix: tree: <what>, and it exits 1 after it.
set -eu

fail() {
  echo "nix: tree: $*"
  exit 1
}

checkout=$PWD
scratch=$(mktemp -d)
trap 'chmod -R u+w "$scratch" 2>/dev/null; rm -rf "$scratch"' EXIT
mkdir "$scratch/home" "$scratch/conf"
echo 'experimental-features = nix-command flakes' >"$scratch/conf/nix.conf"
unset NIX_CONFIG NIX_PATH
HOME="$scratch/home"
GIT_CONFIG_NOSYSTEM=1
NIX_CONF_DIR="$scratch/conf"
NIX_USER_CONF_FILES="$scratch/conf/nix.conf"
XDG_CACHE_HOME="$scratch/cache"
XDG_CONFIG_HOME="$scratch/config"
XDG_DATA_HOME="$scratch/data"
XDG_STATE_HOME="$scratch/state"
export HOME GIT_CONFIG_NOSYSTEM NIX_CONF_DIR NIX_USER_CONF_FILES \
  XDG_CACHE_HOME XDG_CONFIG_HOME XDG_DATA_HOME XDG_STATE_HOME

# The check is of the commit the checkout is at, so a change to its
# tracked files fails it before it builds anything.
changes=$(git status --porcelain --untracked-files=no) ||
  fail "git cannot read the checkout's status"
[ -z "$changes" ] ||
  fail "the checkout's tracked files hold changes that no commit holds: commit them first"
head=$(git rev-parse HEAD) || fail "the checkout is at no commit"

clone="$scratch/clone"
git clone --quiet --depth 1 "file://$checkout" "$clone" ||
  fail "git cannot clone the checkout"
first=$(git -C "$clone" rev-parse HEAD)
[ "$first" = "$head" ] ||
  fail "the clone is at $first, not the checkout's commit $head"

# A command run as one fixed author and committer, `who`, at one date.
as() {
  who=$1
  shift
  GIT_AUTHOR_NAME=$who GIT_AUTHOR_EMAIL="$who@nix-tree.invalid" \
    GIT_AUTHOR_DATE='@1767225600 +0000' \
    GIT_COMMITTER_NAME=$who GIT_COMMITTER_EMAIL="$who@nix-tree.invalid" \
    GIT_COMMITTER_DATE='@1767225600 +0000' "$@"
}

second=$(as second git -C "$clone" commit-tree -p "$first" \
  -m 'nix:tree: the same tree' "$first^{tree}") ||
  fail "git cannot make a second commit of the first one's tree"
git -C "$clone" checkout --quiet --detach "$first" ||
  fail "git cannot check out $first"
echo 'A line that nix:tree adds.' >>"$clone/README.md"
git -C "$clone" add README.md
as third git -C "$clone" commit --quiet -m 'nix:tree: one more line' ||
  fail "git cannot make a third commit that changes README.md"
third=$(git -C "$clone" rev-parse HEAD)

system=$(nix eval --raw --impure --expr builtins.currentSystem </dev/null) ||
  fail "nix cannot name the host's system"
runner="git+file://$clone#packages.$system.boomdrive"

# The path of the runner, or of its attribute `$3`, at the commit `$2`:
# evaluated where `$1` is eval, and built where it is build.
at() {
  git -C "$clone" checkout --quiet --detach "$2" || return 1
  case $1 in
  eval) nix eval --raw "$runner.outPath$3" </dev/null ;;
  build) nix build --no-link --print-out-paths "$runner$3" </dev/null ;;
  esac
}

evaluated=$(at eval "$third" '') || fail "nix cannot evaluate the runner at $third"
built=$(at build "$first" '') || fail "nix cannot build the runner at $first"
again=$(at build "$second" '') || fail "nix cannot build the runner at $second"
[ "$built" = "$again" ] ||
  fail "the runner is $built at $first and $again at $second, a commit of the same tree"
[ "$evaluated" != "$built" ] ||
  fail "the runner is $built at $third, which changes README.md, as at $first"

firstTree=$(git -C "$clone" rev-parse "$first^{tree}")
thirdTree=$(git -C "$clone" rev-parse "$third^{tree}")
builtFirst=$(at build "$first" .tree) || fail "nix cannot build the runner's tree at $first"
builtThird=$(at build "$third" .tree) || fail "nix cannot build the runner's tree at $third"
[ "$(cat "$builtFirst")" = "$firstTree" ] ||
  fail "the runner's tree at $first is $(cat "$builtFirst"), not git's $firstTree"
[ "$(cat "$builtThird")" = "$thirdTree" ] ||
  fail "the runner's tree at $third is $(cat "$builtThird"), not git's $thirdTree"
[ "$firstTree" != "$thirdTree" ] ||
  fail "the trees of $first and $third, which changes README.md, are one, $firstTree"

version=$("$built/bin/boomdrive" --version) ||
  fail "$built/bin/boomdrive --version fails"
line=$(printf '%s\n' "$version" | head -n 1)
case $line in
*"$firstTree"*) ;;
*) fail "the runner's version, $line, does not name the tree $firstTree" ;;
esac

echo "nix: tree: one runner, $built, at two commits of the tree $firstTree"
