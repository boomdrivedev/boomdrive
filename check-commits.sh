#!/bin/sh
# Every commit since the newest release tag is a Conventional Commit
# (.versionrc), every commit where there is none, since timber's publish
# names each version from them and git-cliff renders its notes
# (cliff.toml;
# boomdrives-version-is-git-cliffs-from-its-conventional-commits): one
# git-cliff cannot read is in no notes. Merge commits are not checked,
# nor one `git revert` wrote, whose subject opens `Revert "`, which
# git-cliff leaves out too. root:commits runs it in every branch's gate,
# for each candidate, so no commit reaches main or a bolt that git-cliff
# cannot read.
#
# The newest release tag is the newest v<major>.<minor>.<patch> by
# version, wherever its commit is. timber's publish tags a commit that
# main landed (a-versions-tag-names-the-commit-that-main-landed), and
# <tag>..HEAD is the commits main took since it. The tags made before
# timber's publish name release commits, cut from a commit of main, off
# main's history, which `git describe` never reaches; <tag>..HEAD leaves
# out everything the release commit's parent reaches, so it is the
# commits main took since the one the release was cut from, the range
# git-cliff's --unreleased reads.
set -eu

last=$(git tag --list 'v*' --sort=-v:refname |
  grep -E -x -m 1 'v[0-9]+\.[0-9]+\.[0-9]+' || true)
exec convco check --ignore-reverts --config .versionrc ${last:+"$last..HEAD"}
