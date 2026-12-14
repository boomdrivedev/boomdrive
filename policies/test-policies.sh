#!/bin/sh
# shellcheck disable=SC2016 # jq and awk programs name their own $names.
# The policy library's tests, policies:test. The type check refuses each
# wrong policy under cases/, naming the case's file and the words its
# first comment gives, and passes each case whose first comment says it
# passes; and it refuses a schema that admits another version than its
# own, on a scratch copy of the library
# (a-policy-names-its-format-and-every-released-format-stays-readable).
# The plugin's cases, cases/plugin-*.toml, hold a plugin's policy of
# format 2 to only adding, its plugin's name and a check at each gate it
# names alone, and a repository's file to adding a plugin's policy by its
# name and the exact version of its release
# (a-plugin-gives-policies-that-require-its-own-checks).
# The recommended policy gives the decision's table: the tiers low,
# standard and critical alone, each with all seven gates, extending no
# policy and naming no approvers, and each gate as the table gives it
# (the-recommended-policy-gives-three-risk-tiers;
# every-gate-names-its-approvers-as-members); a copy whose critical tier
# has no deploy gate is refused, naming both; and a copy that names
# format 2 passes the type check and gives the same table, since a new
# format only adds
# (a-policy-names-its-format-and-every-released-format-stays-readable).
# The lint holds each format a library release holds unchanged, on
# scratch repositories whose git reads no configuration of the host's and
# whose names are neutral
# (no-private-text-or-real-host-name-in-the-repository). README.md names
# each key that each schema under format/ defines, as code
# (a-settings-names-are-settled-on-its-draft-documentation); a copy from
# which canary is gone is refused, naming canary and format 1, and one
# from which adds is gone, naming adds and format 2. The type check
# passes each fenced TOML example of README.md, a plugin's policy and a
# repository's file that adds it among them, and a copy whose plugin's
# example also names its gate's policy is refused, naming README.md and
# policy, so a plugin's author copies only a policy a reader takes
# (a-plugin-gives-policies-that-require-its-own-checks). It fails with
# one line for each case that does not hold.
#
#   sh policies/test-policies.sh
set -u

library=$(dirname "$0")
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

# The table of the recommended policy, each gate with its defaults filled
# in as format 1 gives them, so a gate reads the same whether it writes a
# default or leaves it out. The checks a gate requires are a set.
table='
  def gates: ["submit", "bolt", "main", "beta", "stable", "deploy", "flaky"];
  def checks: (.require // []) | sort;
  def read($gate):
    if $gate == "submit" then {require: checks}
    elif $gate == "flaky" then
      (.reads // "quarantine") as $reads
      | {reads: $reads}
        + (if $reads == "quarantine" then {policy: (.policy // "auto")} else {} end)
    else
      {require: checks, policy: (.policy // "auto")}
      + (if $gate == "stable" then {ran_for: (.ran_for // null)} else {} end)
      + (if $gate == "deploy" then {canary: (.canary // false)} else {} end)
    end;
  def static: ["#check-static"];
  def unit: static + ["#check-unit"];
  def subcutaneous: unit + ["#check-subcutaneous"];
  def expected: {
    low: {
      submit: {require: unit},
      bolt: {require: static, policy: "auto"},
      main: {require: static, policy: "auto"},
      beta: {require: [], policy: "auto"},
      stable: {require: [], policy: "auto", ran_for: null},
      deploy: {require: [], policy: "auto", canary: false},
      flaky: {reads: "pass"}
    },
    standard: {
      submit: {require: subcutaneous},
      bolt: {require: subcutaneous, policy: "auto"},
      main: {require: subcutaneous, policy: "auto"},
      beta: {require: [], policy: "auto"},
      stable: {require: ["#check-contract", "#check-e2e"], policy: "auto", ran_for: null},
      deploy: {require: [], policy: "auto", canary: false},
      flaky: {reads: "quarantine", policy: "auto"}
    },
    critical: {
      submit: {require: subcutaneous},
      bolt: {require: (subcutaneous + ["#check-contract"]), policy: "auto"},
      main: {require: (subcutaneous + ["#check-contract", "#check-e2e"]), policy: "auto"},
      beta: {require: [], policy: "auto"},
      stable: {require: ["#check-ui"], policy: "manual", ran_for: "2d"},
      deploy: {require: ["#check-smoke"], policy: "auto", canary: true},
      flaky: {reads: "quarantine", policy: "manual"}
    }
  } | map_values(map_values(if has("require") then .require |= sort else . end));
  . as $policy
  | (if has("extends") then "it extends \($policy.extends), and the recommended policy extends none" else empty end),
    ([paths(type == "object" and has("approvers"))] | map(map(tostring) | join("."))[]
      | "\(.) names approvers, and the recommended policy names none"),
    (((($policy.tier // {}) | keys) - (expected | keys))[]
      | "it gives the tier \(.), which the table has not"),
    ((expected | to_entries[]) as {key: $tier, value: $gates}
    | if ($policy.tier[$tier] // null) == null then "it has no tier \($tier)"
      else
        ((($policy.tier[$tier] | keys) - gates)[] | "\($tier) names the gate \(.), which format 1 has not"),
        (gates[] as $gate
          | if ($policy.tier[$tier] | has($gate)) | not then "\($tier) has no \($gate) gate"
            else ($policy.tier[$tier][$gate] | read($gate)) as $read
            | if $read != $gates[$gate] then
                "\($tier)'"'"'s \($gate) gate is \($read | tojson), and the table gives \($gates[$gate] | tojson)"
              else empty end
            end)
      end)
'

# The ways the policy `$1` departs from the table, a line each.
departures() {
  RUST_LOG=error taplo --colors never get -f "$1" -o json | jq -r "$table"
}

found=$(departures "$library/recommended.toml")
if [ -n "$found" ]; then
  printf '%s\n' "$found" | while IFS= read -r line; do
    echo "test-policies: $library/recommended.toml: $line" >&2
  done
  status=1
else
  pass "$library/recommended.toml: gives the decision's table"
fi

# A copy of the recommended policy whose critical tier has no deploy gate.
mkdir -p "$scratch/no-deploy"
awk '
  /^\[/ { skip = ($0 == "[tier.critical.deploy]") }
  !skip
' "$library/recommended.toml" >"$scratch/no-deploy/recommended.toml"
found=$(departures "$scratch/no-deploy/recommended.toml")
if printf '%s\n' "$found" | grep -q 'critical.*deploy'; then
  pass "a critical tier with no deploy gate: refused, naming critical and deploy"
else
  fail "a critical tier with no deploy gate: the table test did not name critical and deploy: $found"
fi

# A copy of the recommended policy that names format 2, which holds each
# key of format 1 with its meaning, so the type check passes it and it
# gives the same table.
mkdir -p "$scratch/format-2"
sed 's/^format = 1$/format = 2/' "$library/recommended.toml" >"$scratch/format-2/recommended.toml"
if ! grep -q -x 'format = 2' "$scratch/format-2/recommended.toml"; then
  fail "the recommended policy under format 2: the copy names no format 2, since $library/recommended.toml has no line 'format = 1'"
elif ! words=$(sh "$library/check-policies.sh" "$scratch/format-2/recommended.toml" 2>&1); then
  fail "the recommended policy under format 2: the type check refused it: $words"
else
  found=$(departures "$scratch/format-2/recommended.toml")
  if [ -n "$found" ]; then
    printf '%s\n' "$found" | while IFS= read -r line; do
      echo "test-policies: the recommended policy under format 2: $line" >&2
    done
    status=1
  else
    pass "the recommended policy under format 2: the type check passes it, and it gives the decision's table"
  fi
fi

# A scratch repository `$1` on main, whose one commit holds the library's
# format 1 schema, tagged policies-v0.1.0 unless `$2` is `untagged`. It is
# `$dir`.
released() {
  dir=$scratch/$1
  git init -q -b main "$dir"
  mkdir -p "$dir/policies/format"
  cp "$library/format/1.schema.json" "$dir/policies/format/"
  git -C "$dir" add policies
  git -C "$dir" commit -q -m "feat(policies): format 1"
  [ "${2:-}" = untagged ] || git -C "$dir" tag policies-v0.1.0
}

# A later commit of each change in `$dir`, its message `$1`.
later() {
  git -C "$dir" add -A
  git -C "$dir" commit -q -m "$1"
}

# The lint on `$dir` fails, naming policies/format/1.schema.json and
# policies-v0.1.0, for the case `$1`.
refuses() {
  if words=$(sh "$library/check-formats.sh" "$dir" 2>&1); then
    fail "$1: the lint passed it, and it is to fail naming policies/format/1.schema.json and policies-v0.1.0"
  elif ! printf '%s\n' "$words" | grep -q -F 'policies/format/1.schema.json' ||
    ! printf '%s\n' "$words" | grep -q -F 'policies-v0.1.0'; then
    fail "$1: the lint failed without naming policies/format/1.schema.json and policies-v0.1.0: $words"
  else
    pass "$1: the lint fails, naming policies/format/1.schema.json and policies-v0.1.0"
  fi
}

# The lint on `$dir` passes, for the case `$1`.
admits() {
  if words=$(sh "$library/check-formats.sh" "$dir" 2>&1); then
    pass "$1: the lint passes"
  else
    fail "$1: the lint failed, and it is to pass: $words"
  fi
}

released changed
jq '.title = "Another title"' "$library/format/1.schema.json" >"$dir/policies/format/1.schema.json"
later "fix(policies): format 1's title"
refuses "a released schema changed"

released gone
git -C "$dir" rm -q policies/format/1.schema.json
later "fix(policies): no format 1"
refuses "a released schema gone"

released added
jq '.properties.format.const = 2' "$library/format/1.schema.json" >"$dir/policies/format/2.schema.json"
later "feat(policies): format 2"
admits "a new format beside a released one"

released laid-out
jq -c . "$library/format/1.schema.json" >"$dir/policies/format/1.schema.json"
later "style(policies): format 1 on one line"
admits "a released schema laid out again"

released untagged untagged
admits "no library release yet"

# The code of the documentation `$1`, a line each: each inline span, and
# each line of a fenced block.
code() {
  awk '
    /^```/ { fenced = !fenced; next }
    fenced { print; next }
    {
      line = $0
      while (match(line, /`[^`]+`/)) {
        print substr(line, RSTART + 1, RLENGTH - 2)
        line = substr(line, RSTART + RLENGTH)
      }
    }
  ' "$1"
}

# The keys that the documentation `$1` does not name as code, for each
# schema under `$2`, a line each: `<key> of format <version>`.
undocumented() {
  named=$(code "$1")
  for schema in "$2"/*.schema.json; do
    version=$(basename "$schema" .schema.json)
    for key in $(jq -r '[.. | objects | select(has("properties")) | .properties | keys[]] | unique[]' "$schema"); do
      printf '%s\n' "$named" | grep -q -E "(^|[^A-Za-z0-9_])$key([^A-Za-z0-9_]|\$)" ||
        echo "$key of format $version"
    done
  done
}

found=$(undocumented "$library/README.md" "$library/format")
if [ -n "$found" ]; then
  printf '%s\n' "$found" | while IFS= read -r line; do
    echo "test-policies: $library/README.md does not name the key $line" >&2
  done
  status=1
else
  pass "$library/README.md: names each key of each format"
fi

# A copy of the documentation from which canary is gone.
grep -v canary "$library/README.md" >"$scratch/README.md"
found=$(undocumented "$scratch/README.md" "$library/format")
if printf '%s\n' "$found" | grep -q -x 'canary of format 1'; then
  pass "documentation with no canary: refused, naming canary and format 1"
else
  fail "documentation with no canary: the documentation test did not name canary and format 1: $found"
fi

# A copy of the documentation from which each line naming adds is gone.
mkdir -p "$scratch/no-adds"
grep -v -w adds "$library/README.md" >"$scratch/no-adds/README.md"
found=$(undocumented "$scratch/no-adds/README.md" "$library/format")
if printf '%s\n' "$found" | grep -q -x 'adds of format 2'; then
  pass "documentation with no adds: refused, naming adds and format 2"
else
  fail "documentation with no adds: the documentation test did not name adds and format 2: $found"
fi

# Each fenced TOML block of the documentation `$1`, a file of its own
# under `$2`, example-<line>.toml by the line its block starts on.
examples() {
  mkdir -p "$2"
  awk -v dir="$2" '
    fenced && /^```/ { fenced = 0; close(file); next }
    /^```toml[[:space:]]*$/ { fenced = 1; file = dir "/example-" (NR + 1) ".toml"; printf "" >file; next }
    fenced { print >file }
  ' "$1"
}

# The type check's refusal of each example of the documentation `$1`,
# written under `$2`, a line for each, naming the documentation and the
# line its example starts on; nothing where the type check passes each.
refused_examples() {
  examples "$1" "$2"
  for example in "$2"/example-*.toml; do
    [ -e "$example" ] || continue
    at=$(basename "$example" .toml)
    if ! words=$(sh "$library/check-policies.sh" "$example" 2>&1); then
      echo "$1: the example at line ${at#example-} is refused: $words"
    fi
  done
}

# The documentation's examples, each a policy a reader takes, among them a
# plugin's policy and a repository's file that adds one, each of format 2.
found=$(refused_examples "$library/README.md" "$scratch/examples")
if [ -n "$found" ]; then
  printf '%s\n' "$found" | while IFS= read -r line; do
    echo "test-policies: $line" >&2
  done
  status=1
else
  kinds=$(for example in "$scratch/examples"/example-*.toml; do
    [ -e "$example" ] || continue
    RUST_LOG=error taplo --colors never get -f "$example" -o json |
      jq -r 'select(.format == 2) | if has("plugin") then "plugin" elif has("adds") then "adds" else empty end'
  done)
  if ! printf '%s\n' "$kinds" | grep -q -x plugin || ! printf '%s\n' "$kinds" | grep -q -x adds; then
    fail "$library/README.md: its examples hold no plugin's example of format 2 naming plugin, or none of a repository's file of format 2 naming adds"
  else
    pass "$library/README.md: the type check passes each example, a plugin's and a repository's file that adds it among them"
  fi
fi

# A copy of the documentation whose plugin's example also names its gate's
# policy, after the first require line of the block that names its plugin.
mkdir -p "$scratch/plugin-manual"
if ! awk '
  /^```/ { fenced = !fenced; plugin = 0; print; next }
  fenced && /^plugin[[:space:]]*=/ { plugin = 1 }
  { print }
  fenced && plugin && !done && /^require[[:space:]]*=/ { print "policy = \"manual\""; done = 1 }
  END { exit !done }
' "$library/README.md" >"$scratch/plugin-manual/README.md"; then
  fail "a plugin's example that names its gate's policy: $library/README.md has no plugin's example with a require line"
else
  found=$(refused_examples "$scratch/plugin-manual/README.md" "$scratch/plugin-manual/examples")
  if printf '%s\n' "$found" | grep -q -F 'README.md' &&
    printf '%s\n' "$found" | grep -q -F "'policy'"; then
    pass "a plugin's example that names its gate's policy: refused, naming README.md and policy"
  else
    fail "a plugin's example that names its gate's policy: the examples' test did not name README.md and policy: $found"
  fi
fi

exit $status
