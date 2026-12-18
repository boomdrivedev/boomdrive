#!/bin/sh
# The activation's cases, which nix/check.sh test runs beside the
# evaluated ones: each runs nix/modules/activate.sh by sh in a scratch
# folder of its own, with a scratch HOME, millpond's host configuration in
# a store of its own, and a stub of id first on PATH, which answers from
# the case's folder the user running it, alice unless `user` says another,
# and its uid, the system's own unless `uid` says another. The plugins'
# cases add a stub of herdr, run by its path as the modules run
# it, that records its arguments and the HERDR_* variables it sees, and
# refuses the plugin `refuse` names, saying `manifest not found`. herdr's
# configuration's cases write the set's file, the modules' own, copied to
# the case's store, into the case's home, or under an XDG_CONFIG_HOME of
# the case's, and SecretSpec's file's cases write the set's file the same
# way, beside SecretSpec's earlier path in the case's home. The managed document's cases write in a scratch folder standing for Claude
# Code's managed-settings.d, as the case's own user. The signing's cases
# add stubs of security, codesign and openssl, described at freshSign, and
# a keychain that is a word they take, never a keychain. Each case runs
# with a TMPDIR of its own. It prints each failure as one line, nix:
# <case>: <what>, and nothing where every case holds.
set -eu

activate=$(cd "$(dirname "$0")/../modules" && pwd)/activate.sh
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
cases=0
uid=$(id -u)

# A case's folder: its home, millpond's host configuration, the stubs and
# their calls.
fresh() {
  cases=$((cases + 1))
  dir=$scratch/$cases
  home=$dir/home
  file=$dir/store/millpond-config.toml
  target=$home/.config/millpond/config.toml
  aside=$target.before-nix
  calls=$dir/calls
  mkdir -p "$home" "$dir/store" "$dir/bin"
  echo 'declarations = []' >"$file"
  echo alice >"$dir/user"
  echo "$uid" >"$dir/uid"
  cat >"$dir/bin/id" <<STUB
#!/bin/sh
case \${1:-} in
-u) cat "$dir/uid" ;;
*) cat "$dir/user" ;;
esac
STUB
  chmod +x "$dir/bin/id"
}

# activate.sh with `$@` in the case's folder, with no XDG_CONFIG_HOME: its
# status, output and error.
run() {
  status=0
  mkdir -p "$dir/tmp"
  (
    unset XDG_CONFIG_HOME
    HOME=$home TMPDIR=$dir/tmp PATH=$dir/bin:$PATH sh "$activate" "$@" >"$dir/out" 2>"$dir/err"
  ) || status=$?
  out=$(cat "$dir/out")
  err=$(cat "$dir/err")
}

# A failure of the case `$1`, saying `$2`, where the test after them fails.
expect() {
  named=$1
  what=$2
  shift 2
  if ! "$@"; then
    echo "nix: $named: $what"
  fi
}

linked() {
  [ -L "$target" ] && [ "$(readlink "$target")" = "$file" ]
}
holds() {
  [ "$(cat "$1" 2>/dev/null)" = "$2" ]
}
missing() {
  [ ! -e "$1" ] && [ ! -L "$1" ]
}
# `$1` names `$2`, then `$3`.
names() {
  case $1 in *"$2"*"$3"*) ;; *) return 1 ;; esac
}

# The stubs' calls, on one line.
called() {
  if [ -e "$calls" ]; then
    paste -s -d ';' "$calls"
  fi
}

# What every step holds to that runs no stub: it called none.
quiet() {
  expect "$1" "the step called $(called)" missing "$calls"
}

named="millpond in an empty home"
fresh
run millpond "$file"
expect "$named" "millpond exits $status: $err" [ "$status" -eq 0 ]
expect "$named" "$target is no link to $file" linked
expect "$named" "millpond says \"$out\", not that it linked $target" \
  [ "$out" = "boomdrive: linked $target to $file" ]
expect "$named" "millpond moved something aside" missing "$aside"
quiet "$named"

named="A person's own millpond file"
fresh
mkdir -p "$(dirname "$target")"
echo 'host = "own"' >"$target"
run millpond "$file"
expect "$named" "millpond exits $status: $err" [ "$status" -eq 0 ]
expect "$named" "$target is no link to $file" linked
expect "$named" "$aside does not hold the person's file" \
  holds "$aside" 'host = "own"'
expect "$named" "millpond says \"$out\", not both paths" \
  [ "$out" = "boomdrive: moved $target to $aside
boomdrive: linked $target to $file" ]
quiet "$named"

fresh
mkdir -p "$target"
echo 'kept' >"$target/inside"
run millpond "$file"
expect "$named" "millpond of a folder exits $status: $err" [ "$status" -eq 0 ]
expect "$named" "$target is no link to $file, where a folder was" linked
expect "$named" "$aside does not hold the person's folder" holds "$aside/inside" kept
quiet "$named"

named="millpond already linked"
fresh
mkdir -p "$(dirname "$target")"
ln -s "$file" "$target"
run millpond "$file"
expect "$named" "millpond exits $status: $err" [ "$status" -eq 0 ]
expect "$named" "$target is no link to $file" linked
expect "$named" "millpond says \"$out$err\"" [ -z "$out$err" ]
expect "$named" "millpond moved something aside" missing "$aside"
quiet "$named"

named="millpond linked to another file"
fresh
mkdir -p "$(dirname "$target")"
ln -s "$dir/store/another.toml" "$target"
run millpond "$file"
expect "$named" "millpond exits $status: $err" [ "$status" -eq 0 ]
expect "$named" "$target is no link to $file" linked
expect "$named" "millpond says \"$out\", not that it linked $target" \
  [ "$out" = "boomdrive: linked $target to $file" ]
expect "$named" "millpond moved the other link aside" missing "$aside"
quiet "$named"

named="A millpond file moved aside before"
fresh
mkdir -p "$(dirname "$target")"
echo 'host = "own"' >"$target"
echo 'host = "older"' >"$aside"
run millpond "$file"
expect "$named" "millpond exits $status, not 1" [ "$status" -eq 1 ]
expect "$named" "millpond changed $target" holds "$target" 'host = "own"'
expect "$named" "millpond changed $aside" holds "$aside" 'host = "older"'
expect "$named" "millpond's refusal \"$err\" names not both paths" \
  names "$err" "$target" "$aside"
expect "$named" "millpond says \"$out\"" [ -z "$out" ]
quiet "$named"

# A case's herdr stub, and two plugins in its store.
freshPlugins() {
  fresh
  herdr=$dir/store/herdr/bin/herdr
  first=$dir/store/flume-herdr-plugin
  second=$dir/store/sluice-herdr-plugin
  mkdir -p "$(dirname "$herdr")" "$first" "$second"
  : >"$dir/refuse"
  cat >"$herdr" <<STUB
#!/bin/sh
echo "herdr \$*" >>"$calls"
env | grep '^HERDR_' >>"$dir/herdr-env" || true
if [ "\$3" = "\$(cat "$dir/refuse")" ]; then
  echo "manifest not found" >&2
  exit 1
fi
echo "linked \$3"
STUB
  chmod +x "$herdr"
}

named="Each plugin linked"
freshPlugins
HERDR_SOCKET_PATH=$dir/herdr.sock
HERDR_ENV=1
export HERDR_SOCKET_PATH HERDR_ENV
run plugins "$herdr" "$first" "$second"
unset HERDR_SOCKET_PATH HERDR_ENV
expect "$named" "plugins exits $status: $err" [ "$status" -eq 0 ]
expect "$named" "plugins called $(called), not herdr plugin link for each plugin in order" \
  holds "$calls" "herdr plugin link $first
herdr plugin link $second"
expect "$named" "herdr saw $(cat "$dir/herdr-env" 2>/dev/null)" [ ! -s "$dir/herdr-env" ]
expect "$named" "plugins says \"$out$err\"" [ -z "$out$err" ]

named="A link herdr refuses"
freshPlugins
echo "$first" >"$dir/refuse"
run plugins "$herdr" "$first" "$second"
expect "$named" "plugins exits $status, not 0" [ "$status" -eq 0 ]
expect "$named" "plugins said \"$err\", not one line naming $first and manifest not found" \
  [ "$err" = "boomdrive: herdr did not link $first: manifest not found" ]
expect "$named" "plugins called $(called), not the second plugin's link after the first" \
  holds "$calls" "herdr plugin link $first
herdr plugin link $second"

named="plugins' usage"
freshPlugins
run plugins "$herdr"
expect "$named" "plugins with no plugin exits $status, not 2" [ "$status" -eq 2 ]
expect "$named" "plugins with no plugin called $(called)" missing "$calls"

# `$1` has the mode `$2`, as find reads it.
moded() {
  [ -n "$(find "$1" -prune -perm "$2")" ]
}

# A case of herdr's configuration
# (the-set-starts-herdrs-pane-shells-in-login-mode): the set's file in the
# case's store, the modules' own, and herdr's file in the case's home,
# where herdr reads it with no XDG_CONFIG_HOME.
freshHerdr() {
  fresh
  setsFile=$dir/store/herdr-config.toml
  cp "$(dirname "$activate")/herdr-config.toml" "$setsFile" 2>/dev/null || : >"$setsFile"
  herdrs=$home/.config/herdr
  herdrsFile=$herdrs/config.toml
}
# activate.sh with `$@` as run gives it, with XDG_CONFIG_HOME `$xdg`.
runXdg() {
  status=0
  mkdir -p "$dir/tmp"
  (
    XDG_CONFIG_HOME=$xdg
    export XDG_CONFIG_HOME
    HOME=$home TMPDIR=$dir/tmp PATH=$dir/bin:$PATH sh "$activate" "$@" >"$dir/out" 2>"$dir/err"
  ) || status=$?
  out=$(cat "$dir/out")
  err=$(cat "$dir/err")
}
# `$1` is a regular file whose bytes are `$2`'s.
same() {
  [ -f "$1" ] && [ ! -L "$1" ] && cmp -s "$1" "$2"
}
# The names in the folder `$1`, on one line.
entries() {
  find "$1" -mindepth 1 -maxdepth 1 -exec basename {} \; 2>/dev/null | sort | paste -s -d ' ' -
}
# The folder `$1` holds the one entry config.toml.
alone() {
  [ "$(entries "$1")" = config.toml ]
}

named="The set's file holds login mode"
freshHerdr
expect "$named" "the set's file is not [terminal] shell_mode = \"login\": $(cat "$setsFile")" \
  [ "$(sed -e 's/#.*//' -e '/^[[:space:]]*$/d' "$setsFile")" = '[terminal]
shell_mode = "login"' ]

named="herdr's file in a home with none"
freshHerdr
run herdr "$setsFile"
expect "$named" "herdr exits $status: $err" [ "$status" -eq 0 ]
expect "$named" "$herdrsFile is not the set's file, byte for byte" same "$herdrsFile" "$setsFile"
expect "$named" "$herdrsFile does not have the mode 0644" moded "$herdrsFile" 0644
expect "$named" "$herdrs holds $(entries "$herdrs"), not config.toml alone" \
  alone "$herdrs"
expect "$named" "herdr says \"$out\", not that it wrote $herdrsFile" \
  [ "$out" = "boomdrive: wrote $herdrsFile" ]
expect "$named" "herdr says \"$err\"" [ -z "$err" ]
quiet "$named"

named="herdr's file under XDG_CONFIG_HOME"
freshHerdr
xdg=$dir/xdg
xdgFile=$xdg/herdr/config.toml
runXdg herdr "$setsFile"
expect "$named" "herdr exits $status: $err" [ "$status" -eq 0 ]
expect "$named" "$xdgFile is not the set's file, byte for byte" same "$xdgFile" "$setsFile"
expect "$named" "herdr wrote $herdrsFile, outside XDG_CONFIG_HOME" missing "$herdrsFile"
expect "$named" "herdr says \"$out\", not that it wrote $xdgFile" \
  [ "$out" = "boomdrive: wrote $xdgFile" ]
quiet "$named"

named="A home's own herdr file"
freshHerdr
mkdir -p "$herdrs"
printf '%s\n' '[terminal]' 'shell_mode = "non_login"' '' '[theme]' 'name = "own"' >"$herdrsFile"
chmod 0600 "$herdrsFile"
cp -p "$herdrsFile" "$dir/own.toml"
run herdr "$setsFile"
expect "$named" "herdr exits $status: $err" [ "$status" -eq 0 ]
expect "$named" "herdr changed $herdrsFile, the home's own" same "$herdrsFile" "$dir/own.toml"
expect "$named" "herdr changed the mode of $herdrsFile" moded "$herdrsFile" 0600
expect "$named" "$herdrs holds $(entries "$herdrs"), not config.toml alone" \
  alone "$herdrs"
expect "$named" "herdr says \"$out$err\"" [ -z "$out$err" ]
quiet "$named"

freshHerdr
mkdir -p "$herdrs"
: >"$herdrsFile"
run herdr "$setsFile"
expect "$named" "herdr wrote over an empty $herdrsFile" [ ! -s "$herdrsFile" ]
expect "$named" "herdr of an empty file says \"$out$err\"" [ -z "$out$err" ]

named="A home's own herdr link"
freshHerdr
mkdir -p "$herdrs"
echo '[terminal]' >"$dir/store/own-herdr.toml"
ln -s "$dir/store/own-herdr.toml" "$herdrsFile"
run herdr "$setsFile"
expect "$named" "herdr exits $status: $err" [ "$status" -eq 0 ]
expect "$named" "$herdrsFile is no longer the home's link" \
  [ "$(readlink "$herdrsFile")" = "$dir/store/own-herdr.toml" ]
expect "$named" "herdr changed the file the home's link names" \
  holds "$dir/store/own-herdr.toml" '[terminal]'
expect "$named" "herdr says \"$out$err\"" [ -z "$out$err" ]

freshHerdr
mkdir -p "$herdrs"
ln -s "$dir/store/gone.toml" "$herdrsFile"
run herdr "$setsFile"
expect "$named" "$herdrsFile is no longer the home's link to nothing" \
  [ "$(readlink "$herdrsFile")" = "$dir/store/gone.toml" ]
expect "$named" "herdr wrote through the home's link to nothing" missing "$dir/store/gone.toml"
expect "$named" "herdr of a link to nothing says \"$out$err\"" [ -z "$out$err" ]

named="A folder where herdr's file goes"
freshHerdr
mkdir -p "$herdrsFile"
run herdr "$setsFile"
expect "$named" "herdr exits $status: $err" [ "$status" -eq 0 ]
expect "$named" "herdr changed the folder $herdrsFile" [ -z "$(entries "$herdrsFile")" ]
expect "$named" "herdr says \"$out$err\"" [ -z "$out$err" ]

named="herdr's file it cannot write"
freshHerdr
: >"$home/.config"
run herdr "$setsFile"
expect "$named" "herdr exits $status, not 0" [ "$status" -eq 0 ]
expect "$named" "herdr's refusal \"$err\" does not name $herdrsFile" \
  names "$err" "boomdrive: did not write $herdrsFile: " ""
expect "$named" "herdr says \"$out\"" [ -z "$out" ]

named="herdr's usage"
freshHerdr
run herdr
expect "$named" "herdr with no file exits $status, not 2" [ "$status" -eq 2 ]
expect "$named" "herdr with no file wrote $herdrsFile" missing "$herdrsFile"
run herdr "$setsFile" "$setsFile"
expect "$named" "herdr with two files exits $status, not 2" [ "$status" -eq 2 ]
expect "$named" "herdr with two files wrote $herdrsFile" missing "$herdrsFile"

# A case of SecretSpec's file
# (the-set-writes-secretspecs-provider-only-where-a-user-has-none): the
# set's file in the case's store, as secretspec.nix renders it, and
# SecretSpec's user-global file in the case's home, where SecretSpec reads
# it with no XDG_CONFIG_HOME, beside its earlier path on macOS.
freshSecretspec() {
  fresh
  setsFile=$dir/store/secretspec-config.toml
  printf '%s\n' '# Written by the boomdrive flake' '' '[defaults]' 'provider = "onepassword+token://drive-keys"' >"$setsFile"
  secretspecs=$home/.config/secretspec
  secretspecsFile=$secretspecs/config.toml
  earlier="$home/Library/Application Support/secretspec/config.toml"
}

named="A home with no file"
freshSecretspec
run secretspec "$setsFile"
expect "$named" "secretspec exits $status: $err" [ "$status" -eq 0 ]
expect "$named" "$secretspecsFile is not the set's file, byte for byte" same "$secretspecsFile" "$setsFile"
expect "$named" "$secretspecsFile does not have the mode 0644" moded "$secretspecsFile" 0644
expect "$named" "$secretspecs holds $(entries "$secretspecs"), not config.toml alone" \
  alone "$secretspecs"
expect "$named" "secretspec says \"$out\", not that it wrote $secretspecsFile" \
  [ "$out" = "boomdrive: wrote $secretspecsFile" ]
expect "$named" "secretspec says \"$err\"" [ -z "$err" ]
expect "$named" "secretspec wrote at SecretSpec's earlier path" missing "$earlier"
quiet "$named"

named="A home's own file"
freshSecretspec
mkdir -p "$secretspecs"
printf '%s\n' '[defaults]' 'provider = "keyring"' >"$secretspecsFile"
chmod 0600 "$secretspecsFile"
cp -p "$secretspecsFile" "$dir/own.toml"
run secretspec "$setsFile"
expect "$named" "secretspec exits $status: $err" [ "$status" -eq 0 ]
expect "$named" "secretspec changed $secretspecsFile, the home's own" same "$secretspecsFile" "$dir/own.toml"
expect "$named" "secretspec changed the mode of $secretspecsFile" moded "$secretspecsFile" 0600
expect "$named" "$secretspecs holds $(entries "$secretspecs"), not config.toml alone" \
  alone "$secretspecs"
expect "$named" "secretspec says \"$out$err\"" [ -z "$out$err" ]
quiet "$named"

freshSecretspec
mkdir -p "$secretspecs"
printf '%s\n' '[defaults]' 'provider = "keyring"' >"$dir/store/own-secretspec.toml"
ln -s "$dir/store/own-secretspec.toml" "$secretspecsFile"
run secretspec "$setsFile"
expect "$named" "secretspec of a link exits $status: $err" [ "$status" -eq 0 ]
expect "$named" "$secretspecsFile is no longer the home's link" \
  [ "$(readlink "$secretspecsFile")" = "$dir/store/own-secretspec.toml" ]
expect "$named" "secretspec changed the file the home's link names" \
  holds "$dir/store/own-secretspec.toml" '[defaults]
provider = "keyring"'
expect "$named" "secretspec of a link says \"$out$err\"" [ -z "$out$err" ]

freshSecretspec
mkdir -p "$secretspecs"
ln -s "$dir/store/gone.toml" "$secretspecsFile"
run secretspec "$setsFile"
expect "$named" "secretspec of a link to nothing exits $status: $err" [ "$status" -eq 0 ]
expect "$named" "$secretspecsFile is no longer the home's link to nothing" \
  [ "$(readlink "$secretspecsFile")" = "$dir/store/gone.toml" ]
expect "$named" "secretspec wrote through the home's link to nothing" missing "$dir/store/gone.toml"
expect "$named" "secretspec of a link to nothing says \"$out$err\"" [ -z "$out$err" ]

freshSecretspec
mkdir -p "$secretspecsFile"
run secretspec "$setsFile"
expect "$named" "secretspec of a folder exits $status: $err" [ "$status" -eq 0 ]
expect "$named" "secretspec changed the folder $secretspecsFile" [ -z "$(entries "$secretspecsFile")" ]
expect "$named" "secretspec of a folder says \"$out$err\"" [ -z "$out$err" ]

named="A home's own file at SecretSpec's earlier path"
freshSecretspec
mkdir -p "$(dirname "$earlier")"
printf '%s\n' '[defaults]' 'provider = "keyring"' >"$earlier"
cp -p "$earlier" "$dir/own.toml"
run secretspec "$setsFile"
expect "$named" "secretspec exits $status: $err" [ "$status" -eq 0 ]
expect "$named" "secretspec wrote $secretspecsFile beside the home's file at $earlier" \
  missing "$secretspecsFile"
expect "$named" "secretspec changed $earlier, the home's own" same "$earlier" "$dir/own.toml"
expect "$named" "secretspec says \"$out$err\"" [ -z "$out$err" ]
quiet "$named"

named="XDG_CONFIG_HOME set"
freshSecretspec
xdg=$dir/xdg
xdgFile=$xdg/secretspec/config.toml
mkdir -p "$xdg"
runXdg secretspec "$setsFile"
expect "$named" "secretspec exits $status: $err" [ "$status" -eq 0 ]
expect "$named" "$xdgFile is not the set's file, byte for byte" same "$xdgFile" "$setsFile"
expect "$named" "secretspec wrote under $home/.config, outside XDG_CONFIG_HOME" \
  missing "$home/.config"
expect "$named" "secretspec says \"$out\", not that it wrote $xdgFile" \
  [ "$out" = "boomdrive: wrote $xdgFile" ]
quiet "$named"

named="A write that fails"
freshSecretspec
: >"$home/.config"
run secretspec "$setsFile"
expect "$named" "secretspec exits $status, not 0" [ "$status" -eq 0 ]
expect "$named" "secretspec's refusal \"$err\" does not name $secretspecsFile" \
  names "$err" "boomdrive: did not write $secretspecsFile: " ""
expect "$named" "secretspec's refusal \"$err\" does not say why" \
  [ -n "${err#"boomdrive: did not write $secretspecsFile: "}" ]
expect "$named" "secretspec says \"$err\", not one line" [ "$(printf '%s\n' "$err" | wc -l | tr -d ' ')" -eq 1 ]
expect "$named" "secretspec says \"$out\"" [ -z "$out" ]

named="secretspec's usage"
freshSecretspec
run secretspec
expect "$named" "secretspec with no file exits $status, not 2" [ "$status" -eq 2 ]
expect "$named" "secretspec with no file wrote $secretspecsFile" missing "$secretspecsFile"
run secretspec "$setsFile" "$setsFile"
expect "$named" "secretspec with two files exits $status, not 2" [ "$status" -eq 2 ]
expect "$named" "secretspec with two files wrote $secretspecsFile" missing "$secretspecsFile"

# A case of the install into Claude Code's homes
# (the-set-installs-its-plugins-into-claude-code-only-by-claude-codes-own-commands):
# a marketplace in the case's store listing flume at 0.31.0, timber at
# 0.7.0, sluice at 0.116.8 and worktrunk at 0.82.0, and stubs of flume,
# run by its path, and of claude, first on PATH. flume records its calls with the others, and for
# `--json status` prints `status.json`, an empty pool by default, or
# refuses where the case removed it, exiting 1. claude records each call,
# after the CLAUDE_CONFIG_DIR it sees or `unset`, in `claude-calls`; for
# `plugin list --json` it prints the home's `plugins.json`,
# `$CLAUDE_CONFIG_DIR/plugins.json` or else `$HOME/.claude/plugins.json`,
# or `[]` where there is none; and it refuses the call whose line in
# `claude-calls` is the first line of `refuse`, printing
# `{"outcome":"failed","message":"<words>"}` with the words of its second
# line and exiting 1. jq is the shell's own.
if ! jq=$(command -v jq); then
  echo "nix: Claude Code's homes: found no jq on PATH for the step's cases"
  jq=jq
fi
freshClaude() {
  fresh
  flume=$dir/store/flume/bin/flume
  market=$dir/store/boomdrive-claude-plugins
  claudes=$dir/claude-calls
  mkdir -p "$(dirname "$flume")" "$market/.claude-plugin"
  cat >"$market/.claude-plugin/marketplace.json" <<'JSON'
{"name":"boomdrive","plugins":[
{"name":"flume","version":"0.31.0","source":"./plugins/flume"},
{"name":"timber","version":"0.7.0","source":"./plugins/timber"},
{"name":"sluice","version":"0.116.8","source":"./plugins/sluice"},
{"name":"worktrunk","version":"0.82.0","source":"./plugins/worktrunk"}]}
JSON
  statusOf ""
  cat >"$flume" <<STUB
#!/bin/sh
echo "flume \$*" >>"$calls"
if [ "\$*" = "--json status" ] && [ -e "$dir/status.json" ]; then
  cat "$dir/status.json"
  exit 0
fi
echo '{"refused":{"refusal":{"reason":"no host configuration"}}}'
exit 1
STUB
  cat >"$dir/bin/claude" <<STUB
#!/bin/sh
seen=\${CLAUDE_CONFIG_DIR-unset}
echo "\$seen claude \$*" >>"$claudes"
if [ "\$seen claude \$*" = "\$(sed -n 1p "$dir/refuse" 2>/dev/null)" ]; then
  printf '{"outcome":"failed","message":"%s"}\n' "\$(sed -n 2p "$dir/refuse")"
  echo "refused" >&2
  exit 1
fi
if [ "\$*" = "plugin list --json" ]; then
  cat "\${CLAUDE_CONFIG_DIR:-\$HOME/.claude}/plugins.json" 2>/dev/null || echo '[]'
  exit 0
fi
echo '{"outcome":"ok"}'
STUB
  chmod +x "$flume" "$dir/bin/claude"
  # The two calls every home gets first.
  firstTwo="claude plugin marketplace add $market --json;claude plugin list --json"
}

# Flume's status, its one pool holding the accounts `$1`.
statusOf() {
  printf '{"status":{"host":{"pools":[{"name":"work","accounts":[%s]}]}}}\n' "$1" >"$dir/status.json"
}
# An account named `$1` of the program `$2`, whose home is the JSON `$3`.
accountOf() {
  printf '{"name":"%s","program":"%s","running":0,"bound":null,"spent_until":null,"home":%s}' "$1" "$2" "$3"
}
# The home `$1` (the default home's .claude where empty) lists the
# plugins `$2`, each `<id> <version>`, as `claude plugin list --json`.
listing() {
  into=${1:-$home/.claude}
  mkdir -p "$into"
  printf '%s\n' "$2" | "$jq" -R -s '
    split("\n") | map(select(length > 0) | split(" ") | {id: .[0], version: .[1], scope: "user", enabled: true})
  ' >"$into/plugins.json"
}
# The step with the plugins `$@` to install, then `--` and those to remove.
runClaude() {
  run claude "$flume" "$jq" "$market" "$@"
}
# The homes claude was called in, by the CLAUDE_CONFIG_DIR each saw, in
# the order first called.
homesCalled() {
  if [ -e "$claudes" ]; then
    awk '!seen[$1]++ { print $1 }' "$claudes" | paste -s -d ' ' -
  fi
}
# The calls in the home `$1`, `unset` for the default, on one line.
callsIn() {
  if [ -e "$claudes" ]; then
    awk -v home="$1" '$1 == home { $1 = ""; sub(/^ /, ""); print }' "$claudes" | paste -s -d ';' -
  fi
}
named="Two accounts and the default home"
freshClaude
statusOf "$(accountOf work-1 claude "\"$dir/a\""),$(accountOf work-2 claude "\"$dir/b\"")"
runClaude flume
expect "$named" "claude exits $status: $err" [ "$status" -eq 0 ]
expect "$named" "claude ran in $(homesCalled), not the default home, then $dir/a, then $dir/b" \
  [ "$(homesCalled)" = "unset $dir/a $dir/b" ]
expect "$named" "claude says \"$out$err\"" [ -z "$out$err" ]

named="An account with no home"
freshClaude
statusOf "$(accountOf work-1 claude null),$(accountOf work-2 claude "\"$dir/a\"")"
runClaude flume
expect "$named" "claude ran in $(homesCalled), not the default home once, then $dir/a" \
  [ "$(homesCalled)" = "unset $dir/a" ]
expect "$named" "the default home got $(callsIn unset)" \
  [ "$(callsIn unset)" = "$firstTwo;claude plugin install flume@boomdrive --json" ]

named="Two accounts sharing one home"
freshClaude
statusOf "$(accountOf work-1 claude "\"$dir/a\""),$(accountOf work-2 claude "\"$dir/a\"")"
runClaude flume
expect "$named" "claude ran in $(homesCalled), not the default home, then $dir/a" \
  [ "$(homesCalled)" = "unset $dir/a" ]
expect "$named" "$dir/a got $(callsIn "$dir/a"), not its commands once" \
  [ "$(callsIn "$dir/a")" = "$firstTwo;claude plugin install flume@boomdrive --json" ]

named="An account of another program"
freshClaude
statusOf "$(accountOf other-1 codex "\"$dir/c\""),$(accountOf work-1 claude "\"$dir/a\"")"
runClaude flume
expect "$named" "claude ran in $(homesCalled), not the default home, then $dir/a" \
  [ "$(homesCalled)" = "unset $dir/a" ]

named="Flume's status cannot be read"
freshClaude
rm "$dir/status.json"
runClaude flume
expect "$named" "claude exits $status, not 0" [ "$status" -eq 0 ]
expect "$named" "claude ran in $(homesCalled), not the default home alone" \
  [ "$(homesCalled)" = unset ]
expect "$named" "claude said \"$err\", not one line that Flume's status could not be read" \
  [ "$(printf '%s\n' "$err" | wc -l | tr -d ' ')" -eq 1 ]
expect "$named" "claude said \"$err\"" names "$err" "could not read Flume's status" "no host configuration"

named="A fresh home"
freshClaude
runClaude flume timber -- sluice
expect "$named" "the default home got $(callsIn unset), not the marketplace, the list and the install of flume and timber" \
  [ "$(callsIn unset)" = "$firstTwo;claude plugin install flume@boomdrive --json;claude plugin install timber@boomdrive --json" ]

named="Nothing differs"
freshClaude
listing "" "flume@boomdrive 0.31.0
timber@boomdrive 0.7.0"
runClaude flume timber -- sluice
expect "$named" "the default home got $(callsIn unset), not the marketplace and the list alone" \
  [ "$(callsIn unset)" = "$firstTwo" ]
expect "$named" "claude says \"$out$err\"" [ -z "$out$err" ]

named="A new build of a plugin"
freshClaude
listing "" "flume@boomdrive 0.31.0
timber@boomdrive 0.6.0"
runClaude flume timber
expect "$named" "the default home got $(callsIn unset), not timber's update alone" \
  [ "$(callsIn unset)" = "$firstTwo;claude plugin update timber@boomdrive --scope user --json" ]

named="A plugin to remove"
freshClaude
statusOf "$(accountOf work-1 claude "\"$dir/a\"")"
listing "" "flume@boomdrive 0.31.0
sluice@boomdrive 0.116.8"
listing "$dir/a" "flume@boomdrive 0.31.0"
runClaude flume -- sluice worktrunk
expect "$named" "the default home got $(callsIn unset), not sluice's uninstall alone" \
  [ "$(callsIn unset)" = "$firstTwo;claude plugin uninstall sluice@boomdrive --json" ]
expect "$named" "$dir/a got $(callsIn "$dir/a"), not the marketplace and the list alone" \
  [ "$(callsIn "$dir/a")" = "$firstTwo" ]

named="The home's own plugins"
freshClaude
listing "" "flume@boomdrive 0.31.0
plannotator@plannotator 0.28.61
foo@other 1.0.0"
runClaude flume worktrunk -- sluice
expect "$named" "the default home got $(callsIn unset), not worktrunk@boomdrive's install alone" \
  [ "$(callsIn unset)" = "$firstTwo;claude plugin install worktrunk@boomdrive --json" ]
expect "$named" "claude named the home's own plugins: $(callsIn unset)" \
  [ -z "$(grep -e 'plannotator@plannotator' -e 'foo@other' "$claudes")" ]

named="No Claude Code"
freshClaude
rm "$dir/bin/claude"
bare=$(
  printf '%s\n' "$PATH" | tr ':' '\n' | while IFS= read -r each; do
    if [ -n "$each" ] && [ ! -x "$each/claude" ]; then
      printf '%s:' "$each"
    fi
  done
)
status=0
mkdir -p "$dir/tmp"
HOME=$home TMPDIR=$dir/tmp PATH=$dir/bin:${bare%:} sh "$activate" claude "$flume" "$jq" "$market" flume \
  >"$dir/out" 2>"$dir/err" || status=$?
out=$(cat "$dir/out")
err=$(cat "$dir/err")
expect "$named" "claude exits $status, not 0" [ "$status" -eq 0 ]
expect "$named" "claude said \"$err\", not one line that no claude was found" \
  [ "$err" = "boomdrive: found no claude on PATH, so no Claude Code home has the set's plugins" ]
expect "$named" "claude ran $(called)" missing "$calls"

named="A command refused"
freshClaude
statusOf "$(accountOf work-1 claude "\"$dir/a\"")"
printf '%s\n%s\n' "$dir/a claude plugin install timber@boomdrive --json" "no such plugin" >"$dir/refuse"
runClaude timber flume
expect "$named" "claude exits $status, not 0" [ "$status" -eq 0 ]
expect "$named" "claude said \"$err\", not one line naming $dir/a, the command and Claude Code's words" \
  [ "$err" = "boomdrive: Claude Code refused \`claude plugin install timber@boomdrive --json\` in $dir/a: no such plugin" ]
expect "$named" "$dir/a got $(callsIn "$dir/a"), not the commands after the one refused" \
  [ "$(callsIn "$dir/a")" = "$firstTwo;claude plugin install timber@boomdrive --json;claude plugin install flume@boomdrive --json" ]

named="Every command held"
freshClaude
statusOf "$(accountOf work-1 claude "\"$dir/a\"")"
listing "$dir/a" "timber@boomdrive 0.6.0
sluice@boomdrive 0.116.8"
runClaude flume timber -- sluice
expect "$named" "claude exits $status: $err" [ "$status" -eq 0 ]
expect "$named" "claude says \"$out$err\"" [ -z "$out$err" ]

named="claude's usage"
freshClaude
run claude "$flume" "$jq" "$market"
expect "$named" "claude with no plugin exits $status, not 2" [ "$status" -eq 2 ]
expect "$named" "claude with no plugin ran claude" missing "$claudes"

# The only Claude Code commands the step runs are five:
# `plugin marketplace add`, `plugin list`, `plugin install`,
# `plugin update` and `plugin uninstall`
# (the-set-installs-its-plugins-into-claude-code-only-by-claude-codes-own-commands).
# They are read in activate.sh, where each of its calls of Claude Code is
# one of them and `claude` runs in one place, and in every call the cases
# above recorded.
named="The step's commands"
read=$(grep -v '^[[:space:]]*#' "$activate" | grep -E '(^|[[:space:]])ask [a-z]' | sed 's/^[[:space:]]*//')
# The patterns name activate.sh's own words, its `$` among them, as written.
# shellcheck disable=SC2016
others=$(printf '%s\n' "$read" | grep -vE '^(if )?ask (plugin marketplace add "\$marketplace" --json|plugin list --json|plugin install "\$plugin@boomdrive" --json|plugin update "\$plugin@boomdrive" --scope user --json|plugin uninstall "\$plugin@boomdrive" --json)( |;|$)' || true)
expect "$named" "activate.sh asks Claude Code $others" [ -z "$others" ]
expect "$named" "activate.sh asks Claude Code $(printf '%s\n' "$read" | wc -l | tr -d ' ') times, not the five commands once each" \
  [ "$(printf '%s\n' "$read" | wc -l | tr -d ' ')" -eq 5 ]
# shellcheck disable=SC2016
expect "$named" "activate.sh runs claude in more than one place" \
  [ "$(grep -c '"\$claude"' "$activate")" -eq 1 ]
recorded=$(cat "$scratch"/*/claude-calls 2>/dev/null | awk '{ $1 = ""; sub(/^ /, ""); print }')
others=$(printf '%s\n' "$recorded" | grep -vE '^claude (plugin marketplace add [^ ]+ --json|plugin list --json|plugin install [a-z-]+@boomdrive --json|plugin update [a-z-]+@boomdrive --scope user --json|plugin uninstall [a-z-]+@boomdrive --json)$' || true)
expect "$named" "the cases recorded $others" [ -z "$others" ]
for command in "plugin marketplace add" "plugin list" "plugin install" "plugin update" "plugin uninstall"; do
  expect "$named" "no case recorded claude $command" names "$recorded" "claude $command" ""
done

# A case's managed telemetry document: its source in the case's store,
# read-only as the store keeps it, and its path in a scratch folder that
# stands for Claude Code's managed-settings.d, missing until a case makes
# it.
freshManaged() {
  fresh
  document=$dir/store/10-boomdrive-telemetry.json
  settings=$dir/ClaudeCode/managed-settings.d
  managed=$settings/10-boomdrive-telemetry.json
  echo '{"env":{"CLAUDE_CODE_ENABLE_TELEMETRY":"1"}}' >"$document"
  chmod 0444 "$document"
}
# The path is a regular file holding the source's bytes, mode 0644.
documented() {
  [ -f "$managed" ] && [ ! -L "$managed" ] && cmp -s "$document" "$managed" && moded "$managed" 0644
}
# What the folder holds, by name, inode and mode.
listing() {
  ls -lai "$settings"
}

named="A fresh host"
freshManaged
run managed "$managed" "$document"
expect "$named" "managed exits $status: $err" [ "$status" -eq 0 ]
expect "$named" "$settings is not made with mode 0755" moded "$settings" 0755
expect "$named" "$managed is not a regular file of mode 0644 holding the document" documented
expect "$named" "managed says \"$out\", not one line naming $managed" \
  [ "$out" = "boomdrive: wrote $managed" ]
expect "$named" "managed says \"$err\" on standard error" [ -z "$err" ]
expect "$named" "managed left a temporary file: $(find "$settings" -name '*.??????')" \
  [ -z "$(find "$settings" -name '*.??????')" ]
quiet "$named"

named="Nothing differs"
freshManaged
run managed "$managed" "$document"
before=$(listing)
run managed "$managed" "$document"
expect "$named" "managed exits $status: $err" [ "$status" -eq 0 ]
expect "$named" "managed says \"$out$err\" again" [ -z "$out$err" ]
expect "$named" "managed wrote the document again" [ "$(listing)" = "$before" ]

named="A document that differs"
freshManaged
mkdir -p "$settings"
echo '{"env":{}}' >"$managed"
chmod 0644 "$managed"
run managed "$managed" "$document"
expect "$named" "managed exits $status: $err" [ "$status" -eq 0 ]
expect "$named" "$managed is not written again where its bytes differ" documented
expect "$named" "managed says \"$out\", not one line naming $managed" \
  [ "$out" = "boomdrive: wrote $managed" ]
run managed "$managed" "$document"
chmod 0600 "$managed"
run managed "$managed" "$document"
expect "$named" "$managed is not written again where its mode differs" documented
expect "$named" "managed says \"$out\", not one line naming $managed, where its mode differs" \
  [ "$out" = "boomdrive: wrote $managed" ]

named="A link where the document goes"
freshManaged
mkdir -p "$settings" "$dir/store/old"
echo '{"env":{"OTEL_LOG_USER_PROMPTS":"1"}}' >"$dir/store/old/10-boomdrive-telemetry.json"
ln -s "$dir/store/old/10-boomdrive-telemetry.json" "$managed"
run managed "$managed" "$document"
expect "$named" "managed exits $status: $err" [ "$status" -eq 0 ]
expect "$named" "$managed is still a link" [ ! -L "$managed" ]
expect "$named" "$managed is not a regular file of mode 0644 holding the document" documented
expect "$named" "managed wrote through the link" \
  holds "$dir/store/old/10-boomdrive-telemetry.json" '{"env":{"OTEL_LOG_USER_PROMPTS":"1"}}'

named="A folder it cannot write"
freshManaged
mkdir -p "$settings"
chmod 0500 "$settings"
run managed "$managed" "$document"
chmod 0755 "$settings"
expect "$named" "managed exits $status, not 0" [ "$status" -eq 0 ]
expect "$named" "managed said \"$err\", not one line naming $managed" \
  [ "$(printf '%s\n' "$err" | wc -l | tr -d ' ')" = 1 ]
expect "$named" "managed said \"$err\", not one line naming $managed" \
  names "$err" "did not write" "$managed"
expect "$named" "managed says \"$out\"" [ -z "$out" ]
expect "$named" "managed wrote $managed" missing "$managed"

named="The document removed"
freshManaged
mkdir -p "$settings"
cp "$document" "$managed"
echo '{"env":{"OTEL_RESOURCE_ATTRIBUTES":"host=own"}}' >"$settings/20-own.json"
echo '{"permissions":{}}' >"$dir/ClaudeCode/managed-settings.json"
run managed "$managed"
expect "$named" "managed exits $status: $err" [ "$status" -eq 0 ]
expect "$named" "managed left $managed" missing "$managed"
expect "$named" "managed changed the host's own document" \
  holds "$settings/20-own.json" '{"env":{"OTEL_RESOURCE_ATTRIBUTES":"host=own"}}'
expect "$named" "managed changed the host's own managed-settings.json" \
  holds "$dir/ClaudeCode/managed-settings.json" '{"permissions":{}}'
expect "$named" "managed says \"$out\", not one line naming $managed" \
  [ "$out" = "boomdrive: removed $managed" ]
expect "$named" "managed says \"$err\" on standard error" [ -z "$err" ]
quiet "$named"

freshManaged
mkdir -p "$settings"
ln -s "$document" "$managed"
run managed "$managed"
expect "$named" "managed of a link exits $status: $err" [ "$status" -eq 0 ]
expect "$named" "managed left the link $managed" missing "$managed"
expect "$named" "managed removed the link's target" [ -f "$document" ]

named="Nothing to remove"
freshManaged
mkdir -p "$settings"
echo '{"env":{}}' >"$settings/20-own.json"
before=$(listing)
run managed "$managed"
expect "$named" "managed exits $status: $err" [ "$status" -eq 0 ]
expect "$named" "managed says \"$out$err\"" [ -z "$out$err" ]
expect "$named" "managed changed the folder" [ "$(listing)" = "$before" ]

freshManaged
run managed "$managed"
expect "$named" "managed with no folder exits $status: $err" [ "$status" -eq 0 ]
expect "$named" "managed with no folder says \"$out$err\"" [ -z "$out$err" ]
expect "$named" "managed with no folder made $settings" missing "$settings"

named="managed's usage"
freshManaged
run managed
expect "$named" "managed with no path exits $status, not 2" [ "$status" -eq 2 ]
run managed "$managed" "$document" more
expect "$named" "managed with a word after the source exits $status, not 2" [ "$status" -eq 2 ]
expect "$named" "managed's usage made $settings" missing "$settings"

# The identities the signing's cases name: the one security's import makes,
# one the keychain holds already, and another.
made=5E4D3C2B1A0F9E8D7C6B5A4F3E2D1C0B9A8F7E6D
held=0F1E2D3C4B5A69788796A5B4C3D2E1F00F1E2D3C
other=9A8B7C6D5E4F30211203F4E5D6C7B8A99A8B7C6D

# A case of the signing: the keychain, a word the stubs take; the folder,
# with a space in its path as on macOS, and not made yet; the program, a
# build of flume in the case's store, with `flume.version` beside it saying
# 0.57.1, as Flume's package by `withVersion` has it; and stubs of
# security, codesign
# and openssl, which record their calls. security's find-identity lists the
# lines of `identities` in its own form. Its import refuses with the words
# of `refuse-import` where that is there, and adds the identity $made to
# `identities` once it has imported both the key and the certificate
# openssl wrote. codesign's --verify passes where the file holds `signed
# <SHA-1>` of its requirement's leaf, and its --force --sign appends
# `signed <SHA-1>` to the file, or refuses with the words of `refuse-sign`
# where that is there. openssl writes `key` to its -keyout file and `cert`
# to its -out file, and records their folder in `openssl-folder` and its
# configuration in `openssl.cnf`. mv refuses where its last argument is the
# path on the first line of `refuse-move`, saying the lines after it, and
# otherwise runs the system's own mv, found before the stubs are first on
# PATH.
freshSign() {
  fresh
  keychain=$dir/keychain
  folder="$dir/Application Support/Boomdrive"
  program=$dir/store/flume/bin/flume
  given=$dir/store/flume/bin/flume.version
  copy=$folder/flume
  source=$folder/flume.source
  version=$folder/flume.version
  mkdir -p "$(dirname "$folder")" "$(dirname "$program")"
  echo "the flume" >"$program"
  echo 0.57.1 >"$given"
  chmod 0444 "$given"
  : >"$dir/identities"
  echo "$made" >"$dir/made"
  command -v mv >"$dir/system-mv"
  cat >"$dir/bin/security" <<'STUB'
#!/bin/sh
here=${0%/bin/*}
echo "security $*" >>"$here/calls"
case $1 in
find-identity)
  echo 'Policy: Code Signing'
  echo '  Matching identities'
  cat "$here/identities"
  echo "     $(wc -l <"$here/identities" | tr -d ' ') identities found"
  echo
  echo '  Valid identities only'
  echo '     0 valid identities found'
  ;;
import)
  if [ -e "$here/refuse-import" ]; then
    cat "$here/refuse-import" >&2
    exit 1
  fi
  case $2 in
  */key.pem) [ "$(cat "$2")" != key ] || : >"$here/imported-key" ;;
  */cert.pem) [ "$(cat "$2")" != cert ] || : >"$here/imported-cert" ;;
  esac
  if [ -e "$here/imported-key" ] && [ -e "$here/imported-cert" ]; then
    echo "  1) $(cat "$here/made") \"Boomdrive runner\" (CSSMERR_TP_NOT_TRUSTED)" >>"$here/identities"
  fi
  ;;
*) exit 64 ;;
esac
STUB
  cat >"$dir/bin/codesign" <<'STUB'
#!/bin/sh
here=${0%/bin/*}
echo "codesign $*" >>"$here/calls"
for file; do :; done
case $1 in
--verify)
  sha=${3#*H\"}
  sha=${sha%\"*}
  grep -qx "signed $sha" "$file" 2>/dev/null
  ;;
--force)
  if [ -e "$here/refuse-sign" ]; then
    cat "$here/refuse-sign" >&2
    exit 1
  fi
  echo "signed $3" >>"$file"
  ;;
*) exit 64 ;;
esac
STUB
  cat >"$dir/bin/openssl" <<'STUB'
#!/bin/sh
here=${0%/bin/*}
echo "openssl $*" >>"$here/calls"
while [ $# -gt 0 ]; do
  case $1 in
  -config) config=$2 ;;
  -keyout) key=$2 ;;
  -out) cert=$2 ;;
  esac
  shift
done
echo key >"$key"
echo cert >"$cert"
dirname "$key" >"$here/openssl-folder"
cp "$config" "$here/openssl.cnf"
STUB
  cat >"$dir/bin/mv" <<'STUB'
#!/bin/sh
here=${0%/bin/*}
echo "mv $*" >>"$here/calls"
for last; do :; done
if [ -e "$here/refuse-move" ] && [ "$last" = "$(sed -n 1p "$here/refuse-move")" ]; then
  sed 1d "$here/refuse-move" >&2
  exit 1
fi
exec "$(cat "$here/system-mv")" "$@"
STUB
  chmod +x "$dir/bin/security" "$dir/bin/codesign" "$dir/bin/openssl" "$dir/bin/mv"
}

# security's line of the identity `$2` named `$3`, numbered `$1`.
identity() {
  echo "  $1) $2 \"$3\" (CSSMERR_TP_NOT_TRUSTED)" >>"$dir/identities"
}

# The folder `$1` holds nothing.
empty() {
  [ -z "$(ls -A "$1")" ]
}

named="A folder another user can write"
for write in g+w o+w; do
  freshSign
  mkdir -m 0755 "$folder"
  chmod "$write" "$folder"
  run sign "$keychain" "$folder" "$program"
  expect "$named" "sign into a folder $write exits $status, not 1" [ "$status" -eq 1 ]
  expect "$named" "sign into a folder $write says \"$err\", not one line naming $folder" \
    [ "$err" = "boomdrive: $folder is writable by a user other than alice: signed nothing" ]
  expect "$named" "sign into a folder $write says \"$out\"" [ -z "$out" ]
  expect "$named" "sign into a folder $write called $(called)" missing "$calls"
  expect "$named" "sign into a folder $write wrote $(ls -A "$folder")" empty "$folder"
done

freshSign
mkdir -m 0755 "$folder"
echo $((uid + 1)) >"$dir/uid"
run sign "$keychain" "$folder" "$program"
expect "$named" "sign into another user's folder exits $status, not 1" [ "$status" -eq 1 ]
expect "$named" "sign into another user's folder says \"$err\", not one line naming $folder" \
  [ "$err" = "boomdrive: $folder is writable by a user other than alice: signed nothing" ]
expect "$named" "sign into another user's folder called $(called)" missing "$calls"
expect "$named" "sign into another user's folder wrote $(ls -A "$folder")" empty "$folder"

named="sign's usage"
freshSign
run sign "$keychain" "$folder"
expect "$named" "sign with two words exits $status, not 2" [ "$status" -eq 2 ]
run sign "$keychain" "$folder" "$program" more
expect "$named" "sign with four words exits $status, not 2" [ "$status" -eq 2 ]
expect "$named" "sign's usage called $(called)" missing "$calls"
expect "$named" "sign's usage made $folder" missing "$folder"

# The stubs' calls of `$1`, on one line each.
calledOf() {
  grep "^$1 " "$calls" 2>/dev/null || true
}
# The first line of `$1`.
first() {
  printf '%s\n' "$1" | sed -n 1p
}
# The copy holds the program's bytes, then a signature of the identity
# `$1`, and runs.
signedBy() {
  holds "$copy" "the flume
signed $1" && moded "$copy" 0755
}
# No file under the case's folder reads the key or the certificate openssl
# wrote.
keyless() {
  [ -z "$(find "$dir" -type f -exec grep -lx -e key -e cert {} +)" ]
}

named="No identity yet"
freshSign
identity 1 "$other" "Another signer"
run sign "$keychain" "$folder" "$program"
madeIn=$(cat "$dir/openssl-folder" 2>/dev/null || true)
expect "$named" "sign exits $status: $err" [ "$status" -eq 0 ]
expect "$named" "sign read the identities by $(calledOf security), not find-identity -p codesigning $keychain" \
  grep -qxF "security find-identity -p codesigning $keychain" "$calls"
expect "$named" "sign ran $(calledOf openssl), not openssl req for a self-signed key and certificate in a folder of its own" \
  [ "$(calledOf openssl)" = "openssl req -x509 -newkey rsa:2048 -nodes -days 7300 -config $madeIn/openssl.cnf -keyout $madeIn/key.pem -out $madeIn/cert.pem" ]
expect "$named" "sign imported by $(calledOf 'security import'), not the key with -x -T /usr/bin/codesign, then the certificate" \
  [ "$(calledOf 'security import')" = "security import $madeIn/key.pem -k $keychain -x -T /usr/bin/codesign
security import $madeIn/cert.pem -k $keychain" ]
for line in 'prompt = no' 'CN = Boomdrive runner' 'basicConstraints = critical,CA:false' \
  'keyUsage = critical,digitalSignature' 'extendedKeyUsage = critical,codeSigning'; do
  expect "$named" "openssl's configuration holds no line $line" grep -qxF "$line" "$dir/openssl.cnf"
done
expect "$named" "sign left the folder openssl wrote in, $madeIn" missing "$madeIn"
expect "$named" "sign says \"$out\", not first that it made the identity $made" \
  [ "$(first "$out")" = "boomdrive: made the code-signing identity Boomdrive runner, $made, in $keychain" ]
expect "$named" "the copy is not signed with the identity made, $made" signedBy "$made"
expect "$named" "sign says \"$out\", not then that it signed the copy with $made" \
  [ "$(printf '%s\n' "$out" | sed -n 2p)" = "boomdrive: signed $copy, made from $program, with Boomdrive runner, $made" ]

named="No key in a file"
expect "$named" "the step's folder for openssl was $madeIn, not one in the case's TMPDIR" \
  names "$madeIn" "$dir/tmp/" ""
expect "$named" "a file holds the key or the certificate: $(find "$dir" -type f -exec grep -lx -e key -e cert {} +)" keyless

named="An identity that cannot be made"
freshSign
printf 'SecKeychainItemImport: Write permissions error.\nsecurity: import failed\n' >"$dir/refuse-import"
run sign "$keychain" "$folder" "$program"
madeIn=$(cat "$dir/openssl-folder" 2>/dev/null || true)
expect "$named" "sign exits $status, not 1" [ "$status" -eq 1 ]
expect "$named" "sign says \"$err\", not one line with the keychain's words" \
  [ "$err" = "boomdrive: could not make the code-signing identity in $keychain: SecKeychainItemImport: Write permissions error. security: import failed" ]
expect "$named" "sign says \"$out\"" [ -z "$out" ]
expect "$named" "sign left the folder openssl wrote in, $madeIn" missing "$madeIn"
expect "$named" "sign signed by $(calledOf codesign)" [ -z "$(calledOf codesign)" ]
expect "$named" "sign wrote $(ls -A "$folder")" empty "$folder"
expect "$named" "a file holds the key or the certificate: $(find "$dir" -type f -exec grep -lx -e key -e cert {} +)" keyless

named="Two identities of the name"
freshSign
identity 1 "$held" "Boomdrive runner"
identity 2 "$other" "Boomdrive runner"
identity 3 "$held" "Boomdrive runner"
run sign "$keychain" "$folder" "$program"
expect "$named" "sign exits $status, not 1" [ "$status" -eq 1 ]
expect "$named" "sign says \"$err\", not one line naming each identity's SHA-1" \
  [ "$err" = "boomdrive: $keychain holds 2 identities named Boomdrive runner, $held, $other: signed nothing; remove all but one" ]
expect "$named" "sign says \"$out\"" [ -z "$out" ]
expect "$named" "sign ran $(calledOf openssl)$(calledOf 'security import')$(calledOf codesign)" \
  [ -z "$(calledOf openssl)$(calledOf 'security import')$(calledOf codesign)" ]
expect "$named" "sign wrote $(ls -A "$folder")" empty "$folder"

# A copy and its source the step made before, from an older build, signed
# with the identity `$1`, and the keychain holding $held.
older=
signedBefore() {
  older=$dir/store/older/bin/flume
  identity 1 "$held" "Boomdrive runner"
  mkdir -m 0755 "$folder"
  printf 'the older flume\nsigned %s\n' "$1" >"$copy"
  chmod 0755 "$copy"
  echo "$older" >"$source"
}
# The folder holds only the copy and its source, or only the names `$@`.
only() {
  [ "$(inFolder)" = "$*" ]
}
# The folder's names, on one line.
inFolder() {
  find "$folder" -mindepth 1 -maxdepth 1 -exec basename {} \; | sort | paste -s -d ' ' -
}

named="A new build"
freshSign
signedBefore "$held"
run sign "$keychain" "$folder" "$program"
expect "$named" "sign exits $status: $err" [ "$status" -eq 0 ]
expect "$named" "sign signed by $(calledOf 'codesign --force'), not the identity's SHA-1 with the identifier flume, no timestamp and the keychain, on flume.new" \
  [ "$(calledOf 'codesign --force')" = "codesign --force --sign $held --keychain $keychain --identifier flume --timestamp=none $copy.new" ]
expect "$named" "sign moved by $(calledOf mv), not the copy onto flume, then its version onto flume.version, then its source onto flume.source, each by mv -f" \
  [ "$(calledOf mv)" = "mv -f $copy.new $copy
mv -f $version.new $version
mv -f $source.new $source" ]
expect "$named" "the copy is not the program signed with $held" signedBy "$held"
expect "$named" "flume.source holds $(cat "$source"), not $program" holds "$source" "$program"
expect "$named" "flume.version is not the bytes of the program's" cmp -s "$given" "$version"
expect "$named" "the folder holds $(inFolder), not flume, flume.source and flume.version alone" \
  only flume flume.source flume.version
expect "$named" "sign says \"$out\", not one line naming the program" \
  [ "$out" = "boomdrive: signed $copy, made from $program, with Boomdrive runner, $held" ]
expect "$named" "sign says \"$err\" on standard error" [ -z "$err" ]
expect "$named" "sign ran $(calledOf openssl)$(calledOf 'security import')" \
  [ -z "$(calledOf openssl)$(calledOf 'security import')" ]

# The same build, its flume.version the same bytes as the package's, and
# again with neither there.
named="The same build"
for kept in version none; do
  freshSign
  [ "$kept" = version ] || rm -f "$given"
  identity 1 "$held" "Boomdrive runner"
  run sign "$keychain" "$folder" "$program"
  before=$(
    ls -lai "$folder"
    cat "$copy" "$source"
    cat "$version" 2>/dev/null || true
  )
  rm -f "$calls"
  run sign "$keychain" "$folder" "$program"
  expect "$named" "sign with $kept exits $status: $err" [ "$status" -eq 0 ]
  expect "$named" "sign with $kept signed again by $(calledOf 'codesign --force')" [ -z "$(calledOf 'codesign --force')" ]
  expect "$named" "sign with $kept did not verify the copy's signature: $(called)" \
    [ "$(calledOf 'codesign --verify')" = "codesign --verify -R =certificate leaf = H\"$held\" $copy" ]
  expect "$named" "sign with $kept changed a file of the folder" [ "$(
    ls -lai "$folder"
    cat "$copy" "$source"
    cat "$version" 2>/dev/null || true
  )" = "$before" ]
  expect "$named" "sign with $kept says \"$out$err\" again" [ -z "$out$err" ]
done

named="A copy signed with another identity"
freshSign
signedBefore "$other"
echo "$program" >"$source"
run sign "$keychain" "$folder" "$program"
expect "$named" "sign exits $status: $err" [ "$status" -eq 0 ]
expect "$named" "sign signed by $(calledOf 'codesign --force'), not the identity $held" \
  [ "$(calledOf 'codesign --force')" = "codesign --force --sign $held --keychain $keychain --identifier flume --timestamp=none $copy.new" ]
expect "$named" "the copy is not the program signed with $held" signedBy "$held"
expect "$named" "flume.source holds $(cat "$source"), not $program" holds "$source" "$program"
expect "$named" "sign says \"$out\", not one line naming the program" \
  [ "$out" = "boomdrive: signed $copy, made from $program, with Boomdrive runner, $held" ]

named="A signing refused"
freshSign
signedBefore "$held"
before=$(
  ls -lai "$folder"
  cat "$copy" "$source"
)
printf '%s: errSecInternalComponent\n' "$copy.new" >"$dir/refuse-sign"
run sign "$keychain" "$folder" "$program"
expect "$named" "sign exits $status, not 1" [ "$status" -eq 1 ]
expect "$named" "sign says \"$err\", not one line with codesign's words" \
  [ "$err" = "boomdrive: could not sign $program into $folder: $copy.new: errSecInternalComponent" ]
expect "$named" "sign says \"$out\"" [ -z "$out" ]
expect "$named" "the folder holds $(inFolder), not flume and flume.source alone" \
  only flume flume.source
expect "$named" "sign changed flume or flume.source" [ "$(
  ls -lai "$folder"
  cat "$copy" "$source"
)" = "$before" ]

named="A copy not put in place"
freshSign
signedBefore "$held"
printf '%s\n%s\n' "$copy" "mv: rename $copy.new to $copy: Operation not permitted" >"$dir/refuse-move"
run sign "$keychain" "$folder" "$program"
expect "$named" "sign exits $status, not 1" [ "$status" -eq 1 ]
expect "$named" "sign says \"$err\", not one line with the rename's words" \
  [ "$err" = "boomdrive: could not sign $program into $folder: mv: rename $copy.new to $copy: Operation not permitted" ]
expect "$named" "sign says \"$out\"" [ -z "$out" ]
expect "$named" "sign changed flume" holds "$copy" "the older flume
signed $held"
expect "$named" "sign left flume.source, holding $(cat "$source" 2>/dev/null)" missing "$source"
expect "$named" "the folder holds $(inFolder), not flume alone" only flume

# The cases of the version file beside the copy, which flume reads beside
# the executable it runs, so the copy gives the version its package
# installed (a-tool-reads-its-version-from-the-package-that-installed-it;
# design Decision 3 of the change
# the-set-writes-flumes-inbox-and-sources-for-each-drive).
named="A new build with its version"
freshSign
signedBefore "$held"
run sign "$keychain" "$folder" "$program"
expect "$named" "sign exits $status: $err" [ "$status" -eq 0 ]
expect "$named" "flume.version holds $(cat "$version" 2>/dev/null), not 0.57.1" holds "$version" 0.57.1
expect "$named" "flume.version is not the bytes of the program's" cmp -s "$given" "$version"
expect "$named" "sign put flume.version in place by $(calledOf mv), not by a rename after the copy's and before the source's" \
  [ "$(calledOf mv)" = "mv -f $copy.new $copy
mv -f $version.new $version
mv -f $source.new $source" ]

named="The same build with another version beside it"
for beside in missing 0.55.0; do
  freshSign
  identity 1 "$held" "Boomdrive runner"
  run sign "$keychain" "$folder" "$program"
  if [ "$beside" = missing ]; then
    rm -f "$version"
  else
    echo "$beside" >"$version"
  fi
  before=$(
    ls -li "$copy" "$source"
    cat "$copy" "$source"
  )
  rm -f "$calls"
  run sign "$keychain" "$folder" "$program"
  expect "$named" "sign with flume.version $beside exits $status: $err" [ "$status" -eq 0 ]
  expect "$named" "sign with flume.version $beside signed again by $(calledOf 'codesign --force')" \
    [ -z "$(calledOf 'codesign --force')" ]
  expect "$named" "sign with flume.version $beside left it holding $(cat "$version" 2>/dev/null), not 0.57.1" \
    holds "$version" 0.57.1
  expect "$named" "sign with flume.version $beside changed flume or flume.source" [ "$(
    ls -li "$copy" "$source"
    cat "$copy" "$source"
  )" = "$before" ]
  expect "$named" "the folder holds $(inFolder), not flume, flume.source and flume.version alone" \
    only flume flume.source flume.version
  expect "$named" "sign with flume.version $beside says \"$out\", not one line naming it" \
    [ "$out" = "boomdrive: wrote $version, from $given" ]
  expect "$named" "sign with flume.version $beside says \"$err\" on standard error" [ -z "$err" ]
done

# A program with no flume.version beside it, from a new build and from the
# same build, each with one from an earlier build beside the copy.
named="A package that names no version"
freshSign
signedBefore "$held"
echo 0.55.0 >"$version"
rm -f "$given"
run sign "$keychain" "$folder" "$program"
expect "$named" "sign of a new build exits $status: $err" [ "$status" -eq 0 ]
expect "$named" "sign of a new build left flume.version, holding $(cat "$version" 2>/dev/null)" missing "$version"
expect "$named" "the folder holds $(inFolder), not flume and flume.source alone" only flume flume.source
freshSign
rm -f "$given"
identity 1 "$held" "Boomdrive runner"
run sign "$keychain" "$folder" "$program"
echo 0.55.0 >"$version"
run sign "$keychain" "$folder" "$program"
expect "$named" "sign of the same build exits $status: $err" [ "$status" -eq 0 ]
expect "$named" "sign of the same build left flume.version, holding $(cat "$version" 2>/dev/null)" missing "$version"
expect "$named" "sign of the same build says \"$out\", not one line naming flume.version" \
  [ "$out" = "boomdrive: removed $version, since $program has no version beside it" ]
expect "$named" "the folder holds $(inFolder), not flume and flume.source alone" only flume flume.source

# A version file the step cannot put in place, for a new build, and again
# for the same build, which removes the source so the agent runs the
# package's own flume.
named="A version not put in place"
freshSign
signedBefore "$held"
printf '%s\n%s\n' "$version" "mv: rename $version.new to $version: Operation not permitted" >"$dir/refuse-move"
run sign "$keychain" "$folder" "$program"
expect "$named" "sign exits $status, not 1" [ "$status" -eq 1 ]
expect "$named" "sign says \"$err\", not one line with the rename's words" \
  [ "$err" = "boomdrive: could not sign $program into $folder: mv: rename $version.new to $version: Operation not permitted" ]
expect "$named" "sign says \"$out\"" [ -z "$out" ]
expect "$named" "sign left flume.source, holding $(cat "$source" 2>/dev/null)" missing "$source"
expect "$named" "the folder holds $(inFolder), not flume alone" only flume
freshSign
identity 1 "$held" "Boomdrive runner"
run sign "$keychain" "$folder" "$program"
echo 0.55.0 >"$version"
printf '%s\n%s\n' "$version" "mv: rename $version.new to $version: Operation not permitted" >"$dir/refuse-move"
run sign "$keychain" "$folder" "$program"
expect "$named" "sign of the same build exits $status, not 1" [ "$status" -eq 1 ]
expect "$named" "sign of the same build says \"$err\", not one line with the rename's words" \
  [ "$err" = "boomdrive: could not keep the version of $program beside $copy: mv: rename $version.new to $version: Operation not permitted" ]
expect "$named" "sign of the same build left flume.source, holding $(cat "$source" 2>/dev/null)" missing "$source"
expect "$named" "the folder holds $(inFolder), not flume and flume.version alone" only flume flume.version
