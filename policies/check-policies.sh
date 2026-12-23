#!/bin/sh
# The policy library's type check, policies:typecheck. Each policy names
# the version of its format, and is read against that format's schema
# alone, policies/format/<version>.schema.json; a policy that names no
# format, or one the library does not define, is refused, naming its file
# and the version, and no other schema is read in its place
# (a-policy-names-its-format-and-every-released-format-stays-readable).
# Each schema admits its own version alone, so a policy that uses a later
# format's key must name that format. It fails with one line for each
# refusal, naming the file, and taplo's own words for what a schema
# refuses.
#
#   sh policies/check-policies.sh [<policy>...]
#
# The policies are each *.toml beside this script where none is given;
# the schemas are always the ones under format/ beside it, so a copy of
# the folder checks its own.
set -u

library=$(dirname "$0")
formats=$library/format

status=0
fail() {
  echo "policies: $*" >&2
  status=1
}

# taplo with no configuration of the tree's and no colour, saying only
# what it refuses.
taplo_quiet() {
  RUST_LOG=error taplo --colors never "$@"
}

# taplo's words for each thing a schema refuses, once each, with the line
# and column of its first place in the policy.
refusals() {
  awk '
    /^error:/ {
      show = !seen[$0]++
      if (show) print "  " $0
      next
    }
    show && /┌─/ {
      sub(/^[^┌]*┌─[[:space:]]*/, "")
      print "    at " $0
      show = 0
    }
  '
}

# Each schema admits its own version alone: its format is the const of
# the version its file names, and is required.
for schema in "$formats"/*.schema.json; do
  [ -e "$schema" ] || continue
  version=$(basename "$schema" .schema.json)
  case $version in
  '' | 0* | *[!0-9]*)
    fail "$schema: a schema is named <version>.schema.json, the version a whole number from 1"
    continue
    ;;
  esac
  if ! jq -e --argjson version "$version" \
    '.properties.format.const == $version and ((.required // []) | index("format")) != null' \
    "$schema" >/dev/null 2>&1; then
    fail "$schema: its format admits another version than $version, or none: format $version's schema requires format and gives it the const $version"
  fi
done

if [ $# -eq 0 ]; then
  for policy in "$library"/*.toml; do
    [ -e "$policy" ] && set -- "$@" "$policy"
  done
  [ $# -gt 0 ] || fail "$library: holds no policy"
fi

for policy in "$@"; do
  if ! words=$(taplo_quiet get -f "$policy" -o json 2>&1 >/dev/null); then
    fail "$policy: taplo cannot read it as TOML: $words"
    continue
  fi
  if ! version=$(taplo_quiet get -f "$policy" format 2>/dev/null); then
    fail "$policy: names no format: a policy names the version of its format in format"
    continue
  fi
  case $version in
  '' | 0* | *[!0-9]*) schema= ;;
  *) schema=$formats/$version.schema.json ;;
  esac
  if [ -z "$schema" ] || [ ! -f "$schema" ]; then
    fail "$policy: names format $version, which $formats does not define"
    continue
  fi
  if ! words=$(taplo_quiet lint --no-auto-config --schema "file://$(cd "$formats" && pwd)/$version.schema.json" "$policy" 2>&1); then
    fail "$policy: format $version's schema refuses it:
$(printf '%s\n' "$words" | refusals)"
  fi
done

exit $status
