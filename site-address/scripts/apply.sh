#!/bin/sh
# site-address:apply: the user's apply of the site's address, from their
# Mac (design Decision 6 of the change the-site-serves-at-boomdrive-dev).
# It is the only way the program is applied, and it runs in no layer and
# never in CI. It:
#   - refuses --yes and -y, wherever they are, so that Alchemy shows its
#     plan and asks before it applies; refuses any stage but boomdrive-dev,
#     by --stage or ALCHEMY_STAGE; refuses any argument of its own but
#     --stage before `--`, since what follows `--` is alchemy deploy's; and
#     refuses to run unless ALCHEMY_TELEMETRY_DISABLED is 1, as the devenv
#     shell sets it: each with exit 2, running nothing;
#   - unsets every Cloudflare credential and CI from its caller's
#     environment, so that Alchemy's own profile alone signs in to
#     Cloudflare, `default` unless ALCHEMY_PROFILE names another: a
#     variable would win over it, and CI turns profiles off;
#   - reads the user's GitHub token from `gh auth token`, and where gh gives
#     none, exits 1 naming `gh auth login`; it gives the token to Alchemy's
#     process alone, as GITHUB_TOKEN, and writes it nowhere;
#   - runs `alchemy deploy --stage boomdrive-dev` on the project's
#     alchemy.run.ts, with what follows `--` and no command around it, in
#     the state folder, boomdrive/site-address under XDG_STATE_HOME, or
#     under ~/.local/state where XDG_STATE_HOME is unset or empty, made
#     where missing: Alchemy keeps the stage's state there, under
#     `.alchemy/`, outside every checkout, every place and every clone of
#     the host (the-hosts-clones-hold-only-what-is-made-again). The state
#     holds no secret.
# Run it as the project's task, in the devenv shell:
#
#   moon run site-address:apply [-- [--stage boomdrive-dev] [-- <alchemy deploy's flags>]]
#
# `-- -- --dry-run` shows the plan alone, and `-- -- --adopt` finds the
# records and the domain again after a lost state.
set -eu

stage=boomdrive-dev

refuse() {
  echo "site-address: apply: $*" >&2
  exit 2
}

staged() {
  [ "$1" = "$stage" ] || refuse "it applies the stage $stage alone, and refuses the stage $1$2"
}

project=$(cd "$(dirname "$0")/.." && pwd -P)

# What it is asked for: its own words before `--`, alchemy deploy's after
# it. A --stage naming boomdrive-dev is dropped, since the apply names it
# itself.
past=false
named=false
for arg; do
  shift
  if $named; then
    named=false
    staged "$arg" ""
    continue
  fi
  case $arg in
  --yes | -y | --yes=*) refuse "it refuses $arg: Alchemy shows its plan and asks before it applies" ;;
  --stage) named=true ;;
  --stage=*) staged "${arg#--stage=}" "" ;;
  --)
    if $past; then
      set -- "$@" "$arg"
    else
      past=true
    fi
    ;;
  *)
    $past || refuse "it takes no argument $arg of its own: alchemy deploy's go after --"
    set -- "$@" "$arg"
    ;;
  esac
done
if $named; then refuse "--stage names no stage"; fi
[ -z "${ALCHEMY_STAGE:-}" ] || staged "$ALCHEMY_STAGE" ", which ALCHEMY_STAGE names"

[ "${ALCHEMY_TELEMETRY_DISABLED:-}" = 1 ] ||
  refuse "ALCHEMY_TELEMETRY_DISABLED is not 1: Alchemy's telemetry is off wherever it runs, as the devenv shell sets it"

unset CLOUDFLARE_API_TOKEN CLOUDFLARE_API_KEY CLOUDFLARE_EMAIL CLOUDFLARE_ACCOUNT_ID CI ALCHEMY_STAGE

token=$(gh auth token --hostname github.com 2>/dev/null) || token=""
if [ -z "$token" ]; then
  echo "site-address: apply: gh gives no GitHub token: sign in with gh auth login, then apply again" >&2
  exit 1
fi

state=${XDG_STATE_HOME:-$HOME/.local/state}/boomdrive/site-address
mkdir -p "$state"
cd "$state"
GITHUB_TOKEN=$token
export GITHUB_TOKEN
exec "$project/node_modules/.bin/alchemy" deploy --stage "$stage" --config "$project/alchemy.run.ts" "$@"
