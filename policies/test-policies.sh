#!/bin/sh
# The policy library's tests, policies:test. The type check refuses each
# wrong policy under cases/, naming the case's file and the words its
# first comment gives, and passes each case whose first comment says it
# passes; and it refuses a schema that admits another version than its
# own, on a scratch copy of the library
# (a-policy-names-its-format-and-every-released-format-stays-readable).
# It fails with one line for each case that does not hold.
#
#   sh policies/test-policies.sh
set -u

library=$(dirname "$0")
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT

status=0
fail() {
  echo "test-policies: $*" >&2
  status=1
}
pass() {
  echo "test-policies: $*"
}

# Its input with each `$1` taken out, so the words a refusal must hold are
# never found in a case's own file name.
without() {
  awk -v gone="$1" '{
    while ((at = index($0, gone)) > 0)
      $0 = substr($0, 1, at - 1) substr($0, at + length(gone))
    print
  }'
}

# Each case's first comment: `# refused: <words>`, the words its refusal
# holds beside the case's file, or `# passes`.
for case in "$library"/cases/*.toml; do
  first=$(sed -n '1p' "$case")
  words=$(sh "$library/check-policies.sh" "$case" 2>&1)
  checked=$?
  case $first in
  '# refused: '*)
    expected=${first#'# refused: '}
    if [ $checked -eq 0 ]; then
      fail "$case: the type check passed it, and it is to be refused naming $expected"
    elif ! printf '%s\n' "$words" | grep -q -F -- "$case" ||
      ! printf '%s\n' "$words" | without "$case" | grep -q -F -- "$expected"; then
      fail "$case: the type check refused it without naming the file and $expected: $words"
    else
      pass "$case: refused, naming $expected"
    fi
    ;;
  '# passes'*)
    if [ $checked -ne 0 ]; then
      fail "$case: the type check refused it, and it is to pass: $words"
    else
      pass "$case: passes"
    fi
    ;;
  *)
    fail "$case: its first line says neither '# refused: <words>' nor '# passes'"
    ;;
  esac
done

# A copy of the library whose format 1 schema admits format 2 as well.
copy=$scratch/schema-admits-2/policies
mkdir -p "$copy"
cp -R "$library/format" "$library/check-policies.sh" "$library/recommended.toml" "$copy/"
jq '.properties.format = {"enum": [1, 2]}' "$library/format/1.schema.json" >"$copy/format/1.schema.json"
if words=$(sh "$copy/check-policies.sh" 2>&1); then
  fail "a schema that admits format 2: the type check passed it, and it is to be refused naming 1.schema.json"
elif ! printf '%s\n' "$words" | grep -q -F '1.schema.json'; then
  fail "a schema that admits format 2: the type check refused it without naming 1.schema.json: $words"
else
  pass "a schema that admits format 2: refused, naming 1.schema.json"
fi

exit $status
