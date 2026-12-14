#!/bin/sh
# Boomdrive's notes and the tree's checks of its version
# (boomdrives-version-is-git-cliffs-from-its-conventional-commits), proven
# in scratch repositories made in a temporary directory: the notes that
# `git cliff --unreleased --tag <tag>` renders under the tree's
# cliff.toml, as timber's publish renders each version's
# (a-versions-notes-are-rendered-by-the-version-rules-tool), the flake's
# with Moving a host and Tools and the policy library's with the groups
# alone, after a tag
# on main and after one on a release commit off it, which the tags made
# before timber's publish name; release-preview's notes since the newest
# tag; check-commits.sh under the tree's .versionrc; and
# check-versions.sh on scratch copies of the files it reads, with each
# break planted (no-file-of-a-tree-carries-a-version;
# a-versions-tag-names-the-commit-that-main-landed); and
# check-component.sh on scratch repositories that track an empty file at
# each path the tree tracks, with the tree's .config/timber.toml and
# cliff.toml, with each break planted, so the component flake's paths are
# every path but the site's and the policy library's, and the library's
# component holds the library's. The scratch
# repositories' git reads no configuration of the host's, and their names
# are neutral (no-private-text-or-real-host-name-in-the-repository).
set -eu

tree=$(pwd)
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT

GIT_CONFIG_GLOBAL=/dev/null
GIT_CONFIG_NOSYSTEM=1
GIT_AUTHOR_NAME=Ada
GIT_AUTHOR_EMAIL=ada@example.com
GIT_COMMITTER_NAME=Ada
GIT_COMMITTER_EMAIL=ada@example.com
export GIT_CONFIG_GLOBAL GIT_CONFIG_NOSYSTEM GIT_AUTHOR_NAME GIT_AUTHOR_EMAIL \
  GIT_COMMITTER_NAME GIT_COMMITTER_EMAIL

status=0
fail() {
  echo "check-releases: $*" >&2
  status=1
}
pass() {
  echo "check-releases: $*"
}

# A scratch repository `$1` on main, holding the tree's cliff.toml,
# .versionrc and check-commits.sh, untracked, and no commit yet. It is
# `$dir`.
repo() {
  dir="$scratch/$1"
  git init -q -b main "$dir"
  cp "$tree/cliff.toml" "$tree/.versionrc" "$tree/check-commits.sh" "$dir/"
  files=0
}

# A commit of a file of its own, its message the arguments, a paragraph
# each.
commit() {
  files=$((files + 1))
  echo "$1" >"$dir/file-$files"
  git -C "$dir" add "file-$files"
  message=""
  for paragraph in "$@"; do
    message="$message$paragraph

"
  done
  git -C "$dir" commit -q -m "$message"
}

# A commit of a file of its own under `$3`, site/ where none is given, and
# of one beside the root's files too where `$1` is `both`, its message
# `$2`.
site_commit() {
  files=$((files + 1))
  folder=${3:-site}
  mkdir -p "$dir/$folder"
  echo "$2" >"$dir/$folder/page-$files"
  git -C "$dir" add "$folder/page-$files"
  if [ "$1" = both ]; then
    echo "$2" >"$dir/file-$files"
    git -C "$dir" add "file-$files"
  fi
  git -C "$dir" commit -q -m "$2"
}

# The notes `git cliff --unreleased --tag $1` renders in `$dir` under the
# tree's cliff.toml; git-cliff's own lines go to `$dir.log`.
notes() {
  (cd "$dir" && git cliff --unreleased --tag "$1" 2>>"$dir.log")
}

# The first line of the notes `$1` that is not empty.
heading() {
  printf '%s\n' "$1" | sed -n '/./{p;q;}'
}

# The lines of the section `### $2` of the notes `$1`, less the empty ones.
section() {
  printf '%s\n' "$1" | awk -v heading="### $2" '
    $0 == heading { inside = 1; next }
    inside && /^### / { exit }
    inside && NF { print }
  '
}

# The headings of the notes `$1`, each followed by a |.
headings() {
  printf '%s\n' "$1" | grep '^### ' | tr '\n' '|'
}

# The link the notes give the commit `$1` of `$dir`.
link() {
  id=$(git -C "$dir" rev-parse "$1")
  printf '([%s](https://github.com/boomdrivedev/boomdrive/commit/%s))' "$(printf '%s' "$id" | cut -c 1-7)" "$id"
}

# Whether the notes `$1` hold `$2` under Fixes, and nothing that matches
# `$3`, case aside.
fix_alone() {
  [ "$(section "$1" Fixes)" = "- $2" ] && ! printf '%s\n' "$1" | grep -q -i -e "$3"
}

# A release commit tagged `$1`, cut from main's tip in `$dir` as the
# workflow before timber's publish cut one: main's tree with a file of its
# own giving the version, main's tip its one parent, and main left where
# it was, so the tag is off main's history.
cut_release() {
  blob=$(printf '%s\n' "${1#v}" | git -C "$dir" hash-object -w --stdin)
  GIT_INDEX_FILE="$dir.index" git -C "$dir" read-tree HEAD
  GIT_INDEX_FILE="$dir.index" git -C "$dir" update-index --add --cacheinfo "100644,$blob,version"
  cut_tree=$(GIT_INDEX_FILE="$dir.index" git -C "$dir" write-tree)
  rm -f "$dir.index"
  cut_commit=$(git -C "$dir" commit-tree "$cut_tree" -p HEAD -m "chore(release): $1")
  git -C "$dir" tag "$1" "$cut_commit"
}

# Scenario: A release's notes.
repo notes
commit "feat: a start"
git -C "$dir" tag v0.1.0
commit "feat(boomdrive): a feature" "Co-Authored-By: Someone <someone@example.com>"
commit "fix(nix): a fix"
commit "docs(adr, architecture): a record"
commit "chore: a chore"
release_notes=$(notes v0.2.0)
case $(heading "$release_notes") in
"## v0.2.0 ("*) pass "the notes are headed v0.2.0" ;;
*) fail "the notes are not headed v0.2.0: $(heading "$release_notes")" ;;
esac
if [ "$(section "$release_notes" Features)" = "- **boomdrive**: A feature $(link HEAD~3)" ] &&
  [ "$(section "$release_notes" Fixes)" = "- **nix**: A fix $(link HEAD~2)" ] &&
  [ "$(section "$release_notes" Documentation)" = "- **adr, architecture**: A record $(link HEAD~1)" ] &&
  [ "$(headings "$release_notes")" = "### Features|### Fixes|### Documentation|### Moving a host|### Tools|" ]; then
  pass "the notes hold the feature, the fix and the record, each under its group, in order"
else
  fail "the notes do not hold the feature, the fix and the record, each under its group, in order:
$release_notes"
fi
if printf '%s\n' "$release_notes" | grep -q -i -e 'a chore' -e 'co-authored-by'; then
  fail "the notes hold the chore or the trailer:
$release_notes"
else
  pass "the notes hold nothing of the chore or the trailer"
fi

# Scenario: A library version's notes. timber hands the template the
# library's full tag, and its notes hold git-cliff's groups alone: Moving a
# host and Tools are the flake's.
repo library
commit "feat: a start"
git -C "$dir" tag v0.1.0
commit "feat(policies): a gate"
library_notes=$(notes policies-v0.2.0)
case $(heading "$library_notes") in
"## policies-v0.2.0 ("*) pass "a library version's notes are headed policies-v0.2.0" ;;
*) fail "a library version's notes are not headed policies-v0.2.0: $(heading "$library_notes")" ;;
esac
if [ "$(section "$library_notes" Features)" = "- **policies**: A gate $(link HEAD)" ] &&
  [ "$(headings "$library_notes")" = "### Features|" ]; then
  pass "a library version's notes hold the feature under Features, and no Moving a host and no Tools"
else
  fail "a library version's notes do not hold the feature under Features alone, or hold Moving a host or Tools:
$library_notes"
fi

# Scenario: The tools of a release.
repo tools
commit "feat: a start"
git -C "$dir" tag v0.1.0
commit "fix(nix): a fix"
tools_notes=$(notes v0.1.1)
tools_line=$(section "$tools_notes" Tools)
if [ "$(headings "$tools_notes")" = "### Fixes|### Moving a host|### Tools|" ] &&
  [ "$(printf '%s\n' "$tools_line" | wc -l | tr -d ' ')" -eq 1 ] &&
  printf '%s\n' "$tools_line" | grep -q -F 'versions.json' &&
  printf '%s\n' "$tools_line" | grep -q -F 'install.sh' &&
  ! printf '%s\n' "$tools_notes" | grep -q '^|'; then
  pass "the notes' Tools follows Moving a host, one line naming versions.json and install.sh, and no table"
else
  fail "the notes' Tools does not follow Moving a host, or is not one line naming versions.json and install.sh, or the notes hold a table:
$tools_notes"
fi

# Scenario: Two steps.
repo twosteps
commit "feat: a start"
git -C "$dir" tag v0.1.0
commit "fix(nix): the set takes Flume v0.39.0" "Host-move: Run flume host attach again."
commit "feat: a feature" "host-move: Remove the old socket."
steps_notes=$(notes v0.2.0)
want_steps="- Run flume host attach again. $(link HEAD~1)
- Remove the old socket. $(link HEAD)"
if [ "$(section "$steps_notes" "Moving a host")" = "$want_steps" ] &&
  [ "$(headings "$steps_notes")" = "### Features|### Fixes|### Moving a host|### Tools|" ]; then
  pass "the notes' Moving a host follows the groups, holding both steps in the commits' order, each with its commit's link"
else
  fail "the notes' Moving a host does not follow the groups, or does not hold both steps in the commits' order, each with its commit's link:
$steps_notes"
fi

# Scenario: No step.
repo nostep
commit "feat: a start"
git -C "$dir" tag v0.1.0
commit "fix(nix): a fix"
no_step_notes=$(notes v0.1.1)
if [ "$(section "$no_step_notes" "Moving a host")" = "A host takes no step by hand to move to this release." ]; then
  pass "the notes' Moving a host says a host takes no step by hand, where no commit names one"
else
  fail "the notes' Moving a host does not say a host takes no step by hand, where no commit names one:
$no_step_notes"
fi

# Scenario: A chore that names a step.
repo chorestep
commit "feat: a start"
git -C "$dir" tag v0.1.0
commit "fix(nix): a fix"
commit "chore(nix): a chore" "Host-move: Restart the host."
chore_notes=$(notes v0.1.1)
if [ "$(section "$chore_notes" "Moving a host")" = "- Restart the host. $(link HEAD)" ] &&
  [ "$(headings "$chore_notes")" = "### Fixes|### Moving a host|### Tools|" ] &&
  ! printf '%s\n' "$chore_notes" | grep -q -i 'a chore'; then
  pass "a chore that names a step has its step under Moving a host and its subject in no group"
else
  fail "a chore that names a step does not have its step under Moving a host alone, or its subject is in a group:
$chore_notes"
fi

# Scenario: A change to the site alone.
repo site
commit "feat: a start"
git -C "$dir" tag v0.1.0
commit "fix(nix): a fix"
site_commit alone "feat(site): a page"
site_notes=$(notes v0.1.1)
if fix_alone "$site_notes" "**nix**: A fix $(link HEAD~1)" 'a page'; then
  pass "the notes hold the fix under Fixes and nothing of a page that changes only site/"
else
  fail "the notes do not hold the fix under Fixes, or hold a page that changes only site/:
$site_notes"
fi

# Scenario: A change to the site's address alone.
repo address
commit "feat: a start"
git -C "$dir" tag v0.1.0
commit "fix(nix): a fix"
site_commit alone "feat(site-address): a record" site-address
address_notes=$(notes v0.1.1)
if fix_alone "$address_notes" "**nix**: A fix $(link HEAD~1)" 'a record'; then
  pass "the notes hold the fix under Fixes and nothing of a record that changes only site-address/"
else
  fail "the notes do not hold the fix under Fixes, or hold a record that changes only site-address/:
$address_notes"
fi

# Scenario: A change to the site and the runner.
repo both
commit "feat: a start"
git -C "$dir" tag v0.1.0
site_commit both "fix: both"
both_notes=$(notes v0.1.1)
if [ "$(section "$both_notes" Fixes)" = "- Both $(link HEAD)" ]; then
  pass "the notes hold a fix that changes site/ and a file outside it under Fixes"
else
  fail "the notes do not hold a fix that changes site/ and a file outside it under Fixes:
$both_notes"
fi

# Scenario: The notes after a release commit.
repo cutnotes
commit "feat: a start"
cut_release v0.1.0
commit "fix(nix): a fix"
cut_notes=$(notes v0.1.1)
if fix_alone "$cut_notes" "**nix**: A fix $(link HEAD)" 'a start'; then
  pass "the notes after v0.1.0's release commit hold the fix under Fixes and nothing of the start"
else
  fail "the notes after v0.1.0's release commit do not hold the fix under Fixes, or hold the start:
$cut_notes"
fi

# Scenario: The notes after a tag on main.
repo mainnotes
commit "feat: a start"
git -C "$dir" tag v0.1.0
commit "fix(nix): a fix"
main_notes=$(notes v0.1.1)
if fix_alone "$main_notes" "**nix**: A fix $(link HEAD)" 'a start'; then
  pass "the notes after v0.1.0 on a commit of main hold the fix under Fixes and nothing of the start"
else
  fail "the notes after v0.1.0 on a commit of main do not hold the fix under Fixes, or hold the start:
$main_notes"
fi

# Scenario: The preview. release-preview, devenv.nix's, shows the notes
# since the newest tag, headed Unreleased and naming no version, and
# writes nothing.
repo preview
commit "fix: a start"
git -C "$dir" tag v0.1.0
commit "feat: a feature"
if ! command -v release-preview >/dev/null; then
  fail "release-preview is not on PATH: run this in the devenv shell"
else
  status_before=$(git -C "$dir" status --porcelain --untracked-files=all)
  preview=$(cd "$dir" && release-preview 2>>"$dir.log" || true)
  if [ "$(heading "$preview")" = "## Unreleased" ] &&
    [ "$(section "$preview" Features)" = "- A feature $(link HEAD)" ] &&
    ! printf '%s\n' "$preview" | grep -q 'v[0-9]' &&
    [ "$(git -C "$dir" status --porcelain --untracked-files=all)" = "$status_before" ]; then
    pass "release-preview shows the notes since v0.1.0 headed Unreleased, naming no version, and writes nothing"
  else
    fail "release-preview does not show the notes since v0.1.0 headed Unreleased, names a version, or writes something:
$preview"
  fi
fi

# Scenario: A commit that is not conventional.
repo unconventional
commit "feat: a start"
git -C "$dir" tag v0.1.0
commit "Add a feature"
if said=$(cd "$dir" && sh check-commits.sh 2>&1); then
  fail "check-commits.sh passes 'Add a feature' after v0.1.0"
else
  case $said in
  *"Add a feature"*) pass "check-commits.sh fails 'Add a feature' after v0.1.0, naming it" ;;
  *) fail "check-commits.sh fails 'Add a feature' after v0.1.0 without naming it: $said" ;;
  esac
fi

# Scenario: Merges, reverts and several scopes.
repo allowed
commit "feat: a start"
git -C "$dir" tag v0.1.0
git -C "$dir" switch -q -c side
commit "feat: a side's feature"
git -C "$dir" switch -q main
commit "fix: a fix"
git -C "$dir" merge -q --no-ff --no-edit side
git -C "$dir" revert --no-edit HEAD~1 >/dev/null
commit "docs(adr, architecture): a record"
if said=$(cd "$dir" && sh check-commits.sh 2>&1); then
  pass "check-commits.sh passes a merge, a revert and several scopes"
else
  fail "check-commits.sh fails a merge, a revert or several scopes: $said"
fi

# Scenario: Before the newest release.
repo before
commit "Add a feature"
commit "feat: a start"
git -C "$dir" tag v0.1.0
commit "fix: a fix"
if said=$(cd "$dir" && sh check-commits.sh 2>&1); then
  pass "check-commits.sh passes 'Add a feature' before v0.1.0"
else
  fail "check-commits.sh fails 'Add a feature' before v0.1.0: $said"
fi

# Scenario: Before a release commit.
repo cutbefore
commit "Add a feature"
commit "feat: a start"
cut_release v0.1.0
commit "fix: a fix"
if said=$(cd "$dir" && sh check-commits.sh 2>&1); then
  pass "check-commits.sh passes 'Add a feature' before v0.1.0's release commit"
else
  fail "check-commits.sh fails 'Add a feature' before v0.1.0's release commit: $said"
fi

# Scenario: After a release commit.
repo cutafter
commit "feat: a start"
cut_release v0.1.0
commit "Add a feature"
if said=$(cd "$dir" && sh check-commits.sh 2>&1); then
  fail "check-commits.sh passes 'Add a feature' after v0.1.0's release commit"
else
  case $said in
  *"Add a feature"*) pass "check-commits.sh fails 'Add a feature' after v0.1.0's release commit, naming it" ;;
  *) fail "check-commits.sh fails 'Add a feature' after v0.1.0's release commit without naming it: $said" ;;
  esac
fi

# Scenario: After a tag on main.
repo mainafter
commit "feat: a start"
git -C "$dir" tag v0.1.0
commit "fix: a fix"
commit "Add a feature"
if said=$(cd "$dir" && sh check-commits.sh 2>&1); then
  fail "check-commits.sh passes 'Add a feature' after v0.1.0 on a commit of main"
else
  case $said in
  *"Add a feature"*) pass "check-commits.sh fails 'Add a feature' after v0.1.0 on a commit of main, naming it" ;;
  *) fail "check-commits.sh fails 'Add a feature' after v0.1.0 on a commit of main without naming it: $said" ;;
  esac
fi

# A scratch copy `$1` of the files check-versions.sh reads: the tree's
# Cargo.toml, each crate's Cargo.toml, install.sh, cliff.toml and each
# workflow, laid out as the tree lays them. It is `$copy`.
copy_of() {
  copy="$scratch/$1"
  mkdir -p "$copy/.github/workflows"
  cp "$tree/Cargo.toml" "$tree/install.sh" "$tree/cliff.toml" "$copy/"
  cp "$tree"/.github/workflows/* "$copy/.github/workflows/"
  for manifest in "$tree"/crates/*/Cargo.toml; do
    crate=${manifest%/Cargo.toml}
    crate=${crate##*/}
    mkdir -p "$copy/crates/$crate"
    cp "$manifest" "$copy/crates/$crate/"
  done
}

# Whether check-versions.sh fails the copy, saying each of the words
# after `$1`, the case's name; it passes or fails the case.
refused() {
  what=$1
  shift
  if said=$(sh "$tree/check-versions.sh" "$copy" 2>&1); then
    fail "check-versions.sh passes $what"
    return
  fi
  for word in "$@"; do
    case $said in
    *"$word"*) ;;
    *)
      fail "check-versions.sh fails $what without naming $word: $said"
      return
      ;;
    esac
  done
  pass "check-versions.sh fails $what, naming $*"
}

# Scenarios: The tree, The tree's workflows, The tree's cliff.toml.
copy_of tree
if said=$(sh "$tree/check-versions.sh" "$copy" 2>&1); then
  pass "check-versions.sh passes a copy of the tree's manifests, install.sh, cliff.toml and workflows"
else
  fail "check-versions.sh fails a copy of the tree: $said"
fi
if [ ! -e "$tree/release.sh" ] && [ ! -e "$tree/set-version.sh" ]; then
  pass "the tree holds no release.sh and no set-version.sh"
else
  fail "the tree holds release.sh or set-version.sh"
fi

# Scenario: A version under the workspace.
copy_of workspace
awk '{ print } /^\[workspace\.package\]$/ { print "version = \"0.8.0\"" }' \
  "$tree/Cargo.toml" >"$copy/Cargo.toml"
refused "a Cargo.toml that gives version 0.8.0 under [workspace.package]" Cargo.toml 0.8.0

# Scenario: A crate that takes the workspace's version.
copy_of crate
awk '{ print } /^\[package\]$/ { print "version.workspace = true" }' \
  "$tree/crates/boomdrive-control/Cargo.toml" >"$copy/crates/boomdrive-control/Cargo.toml"
refused "a crate's manifest that gives version.workspace = true" crates/boomdrive-control/Cargo.toml

# Scenario: An install that names a version.
copy_of install
printf 'version=0.8.0\n' >>"$copy/install.sh"
refused "an install.sh with the line version=0.8.0" install.sh 0.8.0

# Scenario: A workflow that releases.
copy_of workflow
# shellcheck disable=SC2016 # the workflow's own line, which its step expands.
printf '%s\n' 'name: release' 'on: push' 'jobs:' '  release:' '    runs-on: ubuntu-latest' \
  '    steps:' '      - run: gh release create "$TAG"' >"$copy/.github/workflows/release.yml"
# shellcheck disable=SC2016 # the line as the check names it.
refused "a workflow that runs gh release create" .github/workflows/release.yml 'gh release create "$TAG"'

# Scenario: A changelog file.
copy_of changelog
awk '{ print } /^\[changelog\]$/ { print "output = \"CHANGELOG.md\"" }' \
  "$tree/cliff.toml" >"$copy/cliff.toml"
refused "a cliff.toml that names an output under [changelog]" cliff.toml output

# Scenario: A bump of git-cliff's own.
copy_of bump
printf '\n[bump]\ninitial_tag = "v0.1.0"\n' >>"$copy/cliff.toml"
refused "a cliff.toml that holds [bump]" cliff.toml "[bump]"

# A scratch repository `$1` that tracks an empty file at each path git
# tracks in the tree, with the tree's .config/timber.toml and cliff.toml
# in place of their empty files. It is `$dir`.
component_repo() {
  dir="$scratch/$1"
  git init -q -b main "$dir"
  git -C "$tree" -c core.quotepath=off ls-files >"$dir.files"
  (
    cd "$dir"
    sed -n 's|/[^/]*$||p' "$dir.files" | sort -u | tr '\n' '\0' | xargs -0 mkdir -p
    tr '\n' '\0' <"$dir.files" | xargs -0 touch
  )
  cp "$tree/.config/timber.toml" "$dir/.config/timber.toml"
  cp "$tree/cliff.toml" "$dir/cliff.toml"
  git -C "$dir" add -A
}

# Whether check-component.sh fails `$dir`, naming `$2`; `$1` is the case's
# name. It passes or fails the case.
component_refused() {
  if said=$(sh "$tree/check-component.sh" "$dir" 2>&1); then
    fail "check-component.sh passes $1"
    return
  fi
  case $said in
  *"component: $2"*) pass "check-component.sh fails $1, naming $2" ;;
  *) fail "check-component.sh fails $1 without naming $2: $said" ;;
  esac
}

# Scenario: The tree, on a copy of its tracked paths.
component_repo component
if said=$(sh "$tree/check-component.sh" "$dir" 2>&1); then
  pass "check-component.sh passes a copy of the tree's tracked paths"
else
  fail "check-component.sh fails a copy of the tree's tracked paths: $said"
fi

# Scenario: A file outside the component.
component_repo outside
: >"$dir/notes.txt"
git -C "$dir" add notes.txt
component_refused "a copy that tracks notes.txt at its root" notes.txt

# Scenario: The site in the component.
component_repo sitein
awk '{ print } /^paths = \[$/ { print "  \"site/**\"," }' \
  "$tree/.config/timber.toml" >"$dir/.config/timber.toml"
component_refused "a copy whose component's paths also hold site/**" site/

# Scenario: A workflow of the runner's.
component_repo audit
: >"$dir/.github/workflows/audit.yml"
git -C "$dir" add .github/workflows/audit.yml
component_refused "a copy that tracks .github/workflows/audit.yml" .github/workflows/audit.yml

# Scenario: The library in the flake.
component_repo libraryin
awk '{ print } /^paths = \[$/ { print "  \"policies/**\"," }' \
  "$tree/.config/timber.toml" >"$dir/.config/timber.toml"
component_refused "a copy whose component flake's paths also hold policies/**" policies/

# Scenario: The library with no paths of its own.
component_repo nolibrary
awk '
  function flush() {
    if (table !~ /\nname = "policies"\n/) printf "%s", table
    table = ""
  }
  /^\[/ {
    flush()
    collecting = ($0 == "[[component]]")
  }
  collecting { table = table $0 "\n"; next }
  { print }
  END { flush() }
' "$tree/.config/timber.toml" >"$dir/.config/timber.toml"
if grep -q 'name = "policies"' "$dir/.config/timber.toml"; then
  fail "the copy with no component policies still declares it"
fi
component_refused "a copy whose .config/timber.toml declares no component policies" policies/

exit "$status"
