#!/bin/sh
# The step publish of .github/workflows/publish.yml: timber's publish of
# $GITHUB_SHA, then its follow of each version the publish named, in its
# answer's order, whatever it answered of another component and whatever an
# earlier follow answered, as timber's action does
# (every-merge-and-each-deploy-runs-one-timber-workflow). A release of the
# flake that was followed gives the job cache its tag. The step ends with the
# exit code of timber's publish where that is not 0, with 1 where timber exits
# 0 and its answer is not ok of each component, whatever a follow answers, and
# else with the exit code of the first follow that failed. nix/tests/publish.sh
# runs it on timber's own answers.
set -eu

mkdir -p "$HOME/.config/timber"
cat >"$HOME/.config/timber/config.toml" <<EOF
[store]
registry = "$TIMBER_REGISTRY"

[landing]
branch = { remote = "origin" }

[signing]
signer = "main"
workflow = "github-actions"
EOF

# nix/inputs.nix gives the folder of timber-publish's file, fetched by the
# hash flake.lock holds.
timber_publish=$(nix eval --raw --file nix/inputs.nix paths.timber-publish)
timber() { "$timber_publish/timber" "$@"; }

answer=$RUNNER_TEMP/published.json
versions=$RUNNER_TEMP/versions
ended=0
timber publish "$GITHUB_SHA" --json >"$answer" || ended=$?
cat "$answer"

# An answer is one JSON document that says what it is. Any other names no
# version, whatever timber's exit code.
if ! jq -es 'length == 1 and (.[0] | type == "object" and (.answer | type == "string"))' "$answer" >/dev/null; then
  echo "timber's publish of $GITHUB_SHA gave no answer in JSON, so nothing is followed" >&2
  [ "$ended" -ne 0 ] || ended=1
  exit "$ended"
fi

# The exit code of timber's publish is the worst of its parts' answers. A part
# that is not ok under an exit code of 0 still ends the step red, and so does a
# version with no name.
if [ "$ended" -eq 0 ] && ! jq -e '
  .answer == "ok" and .value.policy.answer == "ok"
  and ([.value.components[]] | all(.answer == "ok" and (
    .value.published != "version"
    or ([.component, .value.version] | all(type == "string" and . != "")))))
' "$answer" >/dev/null; then
  echo "timber's publish of $GITHUB_SHA exited 0 and did not answer ok of each component" >&2
  ended=1
fi

# Each version that was published, a line of its component's name and itself.
# A whole refusal, of a head that sluice did not land among them, names none.
jq -r '
  select(.answer == "ok") | .value.components[]?
  | select(.answer == "ok" and .value.published == "version")
  | select([.component, .value.version] | all(type == "string" and . != ""))
  | "\(.component) \(.value.version)"
' "$answer" >"$versions"
grep -q '^flake ' "$versions" ||
  echo "timber's publish of $GITHUB_SHA named no version of the flake"

while read -r component version; do
  followed=0
  timber follow --component "$component" "$version" </dev/null || followed=$?
  if [ "$followed" -ne 0 ]; then
    echo "timber's follow of $component $version exited $followed" >&2
    [ "$ended" -ne 0 ] || ended=$followed
    continue
  fi
  case "$component $version" in
  "flake "*-*) echo "v$version is a prerelease, which the cache waits for the release of" ;;
  "flake "*) echo "tag=v$version" >>"$GITHUB_OUTPUT" ;;
  esac
done <"$versions"

exit "$ended"
