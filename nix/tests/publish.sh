#!/bin/sh
# The cases of the step publish of .github/workflows/publish.yml
# (every-merge-and-each-deploy-runs-one-timber-workflow), which
# nix/check.sh test runs beside the evaluated ones: each runs
# nix/publish.sh by sh in a scratch folder of its own, with a stand-in nix,
# which gives the folder of timber-publish, and in that folder a stand-in
# timber, which says each call, prints the case's answer to a publish and
# exits as the case says. The answers are timber's own, in
# nix/tests/publish-answers: the publish's of runs 51117484809 and
# 51110062046 of the workflow, and a refusal of a head that did not land,
# which timber gave in a scratch repository. A case that changes one says
# what it changes. It prints each failure as one line, nix: <case>: <what>,
# and nothing where every case holds.
set -eu

root=$(cd "$(dirname "$0")/../.." && pwd)
answers=$root/nix/tests/publish-answers
refused=$answers/run-51117484809-flake-ok-policies-refused.json
unreadable=$answers/run-51110062046-attempt-1-flake-unreadable-policies-ok.json
notLanded=$answers/head-not-landed.json
sha=a8e923855a932fbc4c65db021d4dcd8854f3eb62
published="publish $sha --json"
flake="follow --component flake 0.66.2"
policies="follow --component policies 0.1.1-pre.4"
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
cases=0

# Runs the step where timber's publish prints the file `$2` and exits `$3`,
# and its follow of the component `$4`, where one is named, exits `$5`. `$1`
# is the case's name.
run() {
  name=$1
  cases=$((cases + 1))
  dir=$scratch/$cases
  mkdir -p "$dir/bin" "$dir/timber" "$dir/home" "$dir/temp"
  : >"$dir/said"
  : >"$dir/output"
  cp "$2" "$dir/answer"
  cat >"$dir/bin/nix" <<EOF
#!/bin/sh
[ "\$*" = "eval --raw --file nix/inputs.nix paths.timber-publish" ] || exit 9
printf '%s' "$dir/timber"
EOF
  cat >"$dir/timber/timber" <<EOF
#!/bin/sh
echo "\$*" >>"$dir/said"
case "\$1 \${3:-}" in
"publish "*) cat "$dir/answer"; exit $3 ;;
"follow ${4:-none}") exit ${5:-0} ;;
esac
EOF
  chmod +x "$dir/bin/nix" "$dir/timber/timber"
  ended=0
  (
    cd "$root"
    PATH="$dir/bin:$PATH" HOME="$dir/home" RUNNER_TEMP="$dir/temp" \
      GITHUB_SHA=$sha GITHUB_OUTPUT="$dir/output" TIMBER_REGISTRY=ghcr.io/a/b \
      sh nix/publish.sh
  ) >"$dir/log" 2>&1 || ended=$?
}

fail() { echo "nix: $name: $1"; }

# The step ended with the exit code `$1`, gave the outputs `$2`, and ran
# timber with the rest of the arguments, a call each, in their order.
holds() {
  [ "$ended" -eq "$1" ] || fail "the step ended with $ended, not $1"
  [ "$(cat "$dir/output")" = "$2" ] ||
    fail "the step gave the outputs '$(tr '\n' ' ' <"$dir/output")', not '$2'"
  shift 2
  printf '%s\n' "$@" >"$dir/expected"
  cmp -s "$dir/expected" "$dir/said" ||
    fail "the step ran timber '$(paste -sd ';' "$dir/said")', not '$(paste -sd ';' "$dir/expected")'"
}

# The log opens with the whole of timber's answer, byte for byte.
logged() {
  [ -s "$dir/answer" ] || return 0
  head -c "$(($(wc -c <"$dir/answer")))" "$dir/log" | cmp -s - "$dir/answer" ||
    fail "the log does not open with timber's whole answer"
}

# An answer made of the tree's by a jq program, `$2`, of the file `$3`, under
# the name `$1`.
made() { jq "$2" "$3" >"$scratch/$1.json"; }
jq -s '.[0].value.components[1] = .[1].value.components[1] | .[0]' "$refused" "$unreadable" >"$scratch/both.json"

run "The flake published and the library refused" "$refused" 1
holds 1 "tag=v0.66.2" "$published" "$flake"
logged

run "The flake unreadable and the library published" "$unreadable" 3
holds 3 "" "$published" "$policies"
logged

run "Both components published" "$scratch/both.json" 0
holds 0 "tag=v0.66.2" "$published" "$flake" "$policies"
logged

run "A head that sluice did not land" "$notLanded" 1
holds 1 "" "$published"
logged

run "A follow of the flake that failed" "$scratch/both.json" 0 flake 3
holds 3 "" "$published" "$flake" "$policies"

run "A follow of the library that failed" "$scratch/both.json" 0 policies 4
holds 4 "tag=v0.66.2" "$published" "$flake" "$policies"

run "A refused component and a follow that failed" "$refused" 1 flake 3
holds 1 "" "$published" "$flake"

made prerelease '.value.components[0].value.version = "0.66.3-pre.1"' "$scratch/both.json"
run "A prerelease of the flake" "$scratch/prerelease.json" 0
holds 0 "" "$published" "follow --component flake 0.66.3-pre.1" "$policies"

made unchanged '.value.components[0].value = {published: "unchanged", component: "flake", last: "v0.66.2"}' "$scratch/both.json"
run "A flake that is unchanged" "$scratch/unchanged.json" 0
holds 0 "" "$published" "$policies"

made none '.value.components = []' "$scratch/both.json"
run "A landing that touched no component" "$scratch/none.json" 0
holds 0 "" "$published"

# The components in the other order: each version is its component's by name.
made reversed '.value.components |= reverse' "$scratch/both.json"
run "The library answered first" "$scratch/reversed.json" 0
holds 0 "tag=v0.66.2" "$published" "$policies" "$flake"

# timber's exit code is the worst of its answers; an exit code of 0 beside a
# refusal is no pass.
run "A refused component under an exit code of 0" "$refused" 0
holds 1 "tag=v0.66.2" "$published" "$flake"

made nameless 'del(.value.components[0].value.version)' "$scratch/both.json"
run "A version with no name" "$scratch/nameless.json" 0
holds 1 "" "$published" "$policies"

: >"$scratch/empty"
echo "error: unexpected argument" >"$scratch/words"
head -c 3000 "$refused" >"$scratch/cut"
cat "$refused" "$refused" >"$scratch/twice"
echo '[]' >"$scratch/list"
for answer in empty words cut twice list; do
  run "An answer that is no JSON document of timber's: $answer" "$scratch/$answer" 2
  holds 2 "" "$published"
  logged
  run "An answer that is no JSON document of timber's, exit code 0: $answer" "$scratch/$answer" 0
  holds 1 "" "$published"
done
