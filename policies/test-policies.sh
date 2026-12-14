#!/bin/sh
# shellcheck disable=SC2016 # jq and awk programs name their own $names.
# The policy library's tests, policies:test. The type check refuses each
# wrong policy under cases/, naming the case's file and the words its
# first comment gives, and passes each case whose first comment says it
# passes; and it refuses a schema that admits another version than its
# own, on a scratch copy of the library
# (a-policy-names-its-format-and-every-released-format-stays-readable).
# The recommended policy gives the decision's table: the tiers low,
# standard and critical alone, each with all seven gates, extending no
# policy and naming no approvers, and each gate as the table gives it
# (the-recommended-policy-gives-three-risk-tiers;
# every-gate-names-its-approvers-as-members); a copy whose critical tier
# has no deploy gate is refused, naming both. It fails with one line for
# each case that does not hold.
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

exit $status
