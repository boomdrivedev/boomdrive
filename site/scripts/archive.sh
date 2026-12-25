#!/bin/sh
# site:archive: the built site as dist/boomdrive-site.tar.gz at the repository's
# root, which timber publishes. It runs in the pool on bun alone, so it fetches
# its packages and crew's skill itself, which the devenv shell gives elsewhere.
set -eu

scratch=$(mktemp -d "${TMPDIR:-/tmp}/site-archive.XXXXXX")
trap 'rm -rf "$scratch"' EXIT

bun scripts/crew-skill.ts ../devenv.lock "$scratch/SKILL.md"
# Without wrangler, which timber's apply installs. The sandbox may refuse bun its
# cache in the home.
bun install --frozen-lockfile --production --cache-dir "$scratch/cache"
BOOMDRIVE_CREW_SKILL="$scratch/SKILL.md" ASTRO_TELEMETRY_DISABLED=1 \
  bun ./node_modules/astro/bin/astro.mjs build
mkdir -p ../dist
tar -czf ../dist/boomdrive-site.tar.gz -C dist .
bun scripts/archive-holds.ts ../dist/boomdrive-site.tar.gz
