#!/bin/sh
# aws-codebuild:install: the packages bun.lock locks, installed with no
# network from the cache that the devenv shell fetches and gives as
# BOOMDRIVE_AWS_CODEBUILD_PACKAGES, as site-address/scripts/install.sh installs
# the site's address's. The store keeps the cache read-only, and bun copies a
# folder's mode with it, so bun reads a writable copy, in a scratch folder
# removed after.
set -eu

if [ -z "${BOOMDRIVE_AWS_CODEBUILD_PACKAGES:-}" ]; then
  echo "aws-codebuild: install: BOOMDRIVE_AWS_CODEBUILD_PACKAGES is not set: the devenv shell sets it" >&2
  exit 1
fi

scratch=$(mktemp -d "${TMPDIR:-/tmp}/aws-codebuild-install.XXXXXX")
trap 'chmod -R u+w "$scratch" && rm -rf "$scratch"' EXIT
cp -R "$BOOMDRIVE_AWS_CODEBUILD_PACKAGES" "$scratch/cache"
chmod -R u+w "$scratch/cache"
bun install --frozen-lockfile --offline --cache-dir "$scratch/cache"
