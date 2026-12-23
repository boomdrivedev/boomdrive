#!/bin/sh
# The modules' activation, run as the set's user:
#
#   activate.sh millpond <file>
#   activate.sh plugins <herdr> <plugin>...
#   activate.sh herdr <source>
#   activate.sh secretspec <source>
#   activate.sh claude <flume> <jq> <marketplace> <plugin>... [-- <plugin>...]
#   activate.sh managed <path> [<source>]
#   activate.sh sign <keychain> <folder> <program>
#
# millpond links ~/.config/millpond/config.toml, under XDG_CONFIG_HOME where
# it is set, to the module's rendering of millpond's host configuration. A
# link there is replaced. A file or folder there that is no link is moved
# once, to config.toml.before-nix, and both paths are named. Where
# config.toml.before-nix is there already, it changes neither, names both
# and fails. It says a line only where it moved or linked something.
#
# plugins links each herdr plugin, in order, with herdr's own command,
# `<herdr> plugin link <plugin>`, which records it in herdr's own file and
# starts no server. herdr runs with standard input from /dev/null and
# every HERDR_* variable of its caller's unset, so it reaches the user's
# own herdr home and no server's. herdr's answer is left unsaid where the
# link holds; a link herdr refuses is said in one line naming the plugin
# and herdr's words, and stops no other. It exits 0.
#
# herdr writes <source>, the set's herdr configuration, which starts each
# pane's shell in login mode, to herdr's own file,
# ~/.config/herdr/config.toml, under XDG_CONFIG_HOME where it is set, and
# only where nothing stands at that path: a file, a link, even one to
# nothing, or a folder there is the home's own, and it changes none of
# them (the-set-starts-herdrs-pane-shells-in-login-mode). It writes a
# temporary file beside the path, of mode 0644, and links it there, which
# fails where anything came there meanwhile, so it never writes over a
# file it did not make. It reads and sets no HERDR_CONFIG_PATH. It says
# one line naming the path where it wrote the file, and nothing where
# something stood there; a write that fails is said in one line naming
# the path and why. It exits 0.
#
# secretspec writes <source>, the set's SecretSpec file, which names the
# provider the host names alone, to SecretSpec's user-global file,
# ~/.config/secretspec/config.toml, under XDG_CONFIG_HOME where it is set,
# and only where nothing stands at that path nor at
# ~/Library/Application Support/secretspec/config.toml, the earlier path
# whose file SecretSpec moves to the first on its first run on macOS: a
# file, a link, even one to nothing, or a folder at either is the home's
# own, holding the person's own providers and aliases, and it changes
# none of them (the-set-writes-secretspecs-provider-only-where-a-user-has-none).
# It writes as herdr does, a temporary file beside the path, of mode 0644,
# linked there, so it never writes over a file it did not make. It says
# one line naming the path where it wrote the file, and nothing where
# something stood there; a write that fails is said in one line naming
# the path and why. It exits 0.
#
# claude installs the set's marketplace of Claude Code plugins,
# <marketplace>, into every Claude Code home of Flume's accounts and Claude
# Code's default home, by Claude Code's own commands alone
# (the-set-installs-its-plugins-into-claude-code-only-by-claude-codes-own-commands).
# It finds `claude` on its PATH, and where it finds none it says so in one
# line and runs nothing. It reads the homes from `<flume> --json status`,
# with <jq>: the `home` of each account of `.status.host.pools[].accounts[]`
# whose `program` is `claude` and which gives one, each once, in the order
# status gives them, after the default home, with CLAUDE_CONFIG_DIR unset;
# where Flume's status cannot be read, it says so in one line and takes the
# default home alone. In each home, with CLAUDE_CONFIG_DIR set to it or
# unset, and standard input from /dev/null, it runs `claude plugin
# marketplace add <marketplace> --json`, which adds `boomdrive` or points it
# at this build, and `claude plugin list --json`. Then, each naming
# `<plugin>@boomdrive` with `--json`, it runs `install` for each plugin
# before `--` the list lacks, `update --scope user` for each the list holds
# at another version than the marketplace's, and `uninstall` for each after
# `--` the list holds. It names no other marketplace or plugin, and removes
# no marketplace. Each command Claude Code refuses or fails is said in one
# line, naming the home, the command and Claude Code's words, the `message`
# of its answer, and stops no other. It says nothing where every command
# held, and exits 0.
#
# managed is nix-darwin's root step for each of Claude Code's two managed
# documents, run as root once for each: the telemetry document
# (the-set-sends-claude-codes-telemetry-only-to-the-hosts-collector), whose
# <path> is 10-boomdrive-telemetry.json in Claude Code's managed-settings.d,
# and the transcripts document
# (the-set-keeps-claude-codes-transcripts-a-year-wherever-it-installs-flume),
# whose <path> is 10-boomdrive-transcripts.json there. Given <source>, it
# writes <source> to <path> whole, as a regular file of mode 0644, by a
# temporary file beside it renamed over the path, and only where no regular
# file there has the same bytes and mode. A link standing there is replaced.
# It makes the path's folder, and any folder above it, with mode 0755 where
# it is missing. Given none, it removes the file or link at <path> where one
# stands. It reads, writes and removes nothing else in the folder. It says
# one line naming the path where it wrote or removed it, and nothing where
# nothing differed or nothing stood; a write or a removal that fails is said
# in one line naming the path and why. It exits 0.
#
# sign is nix-darwin's step, run as root before nix-darwin loads its agents
# (on-macos-flume-hosts-service-runs-a-signed-copy). It makes <folder> with
# mode 0755 where it is not there, and goes on only where <folder> is owned
# by the user it runs as and no other user can write it: otherwise it makes
# no identity, signs nothing, writes nothing there and fails. It finds the
# host's code-signing identity, Boomdrive runner, in <keychain>. Where the
# keychain holds none, it makes one: a key and a self-signed certificate for
# code signing, written in a folder only it reads, which goes whatever
# happens, and imported, the key non-extractable and usable by
# /usr/bin/codesign alone. Where the keychain holds two or more, it signs
# nothing and fails, naming each. It names the copy, its source and its
# identifier after <program>'s base name, flume for Flume's `bin/flume`:
# it keeps <folder>/<name> a copy of <program> signed with the identity
# under the identifier <name>, and <folder>/<name>.source naming
# <program>. Beside the copy it keeps <folder>/<name>.version the same
# bytes as <name>.version beside <program>, the version file of the
# package that installed it, which flume reads beside the executable it
# runs, so the copy gives the version its package installed; where
# <program> has none beside it, the folder keeps none
# (a-tool-reads-its-version-from-the-package-that-installed-it). Where
# the copy is not there, the source names another program, or the copy is
# not signed with the identity, it copies <program> to <name>.new, signs
# that with no timestamp, removes <name>.source, renames the copy over
# <name>, puts the version file in place by a rename from
# <name>.version.new, or removes the folder's, then writes the source by a
# rename, so the source never names a program the copy was not made from,
# nor one whose version file is not beside it. Otherwise, on the same
# build, it signs nothing, and writes the version file alone where it is
# missing or differs, or removes it where <program> has none, saying one
# line naming it; where nothing differs, it changes nothing and says
# nothing. A copy it cannot make, sign or put in place leaves <name> as it
# was and no other file, and fails; a version file it cannot put in place
# or remove leaves <name>.source unwritten and no other file, so the agent
# runs the package's own flume, and fails. Each line of what it made goes
# to standard output, and a refusal to standard error.
set -eu

usage() {
  echo "usage: activate.sh millpond <file>" >&2
  echo "       activate.sh plugins <herdr> <plugin>..." >&2
  echo "       activate.sh herdr <source>" >&2
  echo "       activate.sh secretspec <source>" >&2
  echo "       activate.sh claude <flume> <jq> <marketplace> <plugin>... [-- <plugin>...]" >&2
  echo "       activate.sh managed <path> [<source>]" >&2
  echo "       activate.sh sign <keychain> <folder> <program>" >&2
  exit 2
}

# `$1`'s lines as one.
oneline() {
  words=$(printf '%s\n' "$1" | tr '\n' ' ')
  printf '%s' "${words% }"
}

# millpond's host configuration, at millpond's own path.
millpond() {
  linked "$1" "${XDG_CONFIG_HOME:-$HOME/.config}/millpond"
}

# `$1` linked at `$2`/config.toml, as millpond says.
linked() {
  file=$1
  folder=$2
  target=$folder/config.toml
  aside=$target.before-nix

  if [ -L "$target" ] && [ "$(readlink "$target")" = "$file" ]; then
    return
  fi
  if [ -e "$target" ] && [ ! -L "$target" ]; then
    if [ -e "$aside" ] || [ -L "$aside" ]; then
      echo "boomdrive: $target is no link and $aside is there already: left both, linked nothing; move one aside to link $file" >&2
      exit 1
    fi
    mv "$target" "$aside"
    echo "boomdrive: moved $target to $aside"
  fi
  mkdir -p "$folder"
  ln -sfn "$file" "$target"
  echo "boomdrive: linked $target to $file"
}

# The names of the environment's HERDR_* variables, one a line. A function
# of its own, called inside `$( )`, since no `case` may stand inside one:
# macOS's /bin/sh, bash 3.2.57, reads a pattern's bare `)` there as the
# substitution's end and so cannot read the file, and shfmt drops the
# POSIX leading `(` that would spare it.
herdrs() {
  env | while IFS= read -r line; do
    case $line in HERDR_*=*) echo "${line%%=*}" ;; esac
  done
}

plugins() {
  herdr=$1
  shift
  for plugin in "$@"; do
    if ! words=$(
      names=$(herdrs)
      for name in $names; do
        unset "$name"
      done
      "$herdr" plugin link "$plugin" </dev/null 2>&1
    ); then
      words=$(printf '%s\n' "$words" | tr '\n' ' ')
      echo "boomdrive: herdr did not link $plugin: ${words% }" >&2
    fi
  done
}

# `$1` written to `$2`/config.toml only where nothing stands there nor at
# any path after them, as herdr and secretspec say.
once() {
  source=$1
  folder=$2
  shift 2
  path=$folder/config.toml
  for stands in "$path" "$@"; do
    if [ -e "$stands" ] || [ -L "$stands" ]; then
      return
    fi
  done
  if ! words=$(fresh "$source" "$folder" "$path" 2>&1); then
    echo "boomdrive: did not write $path: $(oneline "$words")" >&2
    return
  fi
  echo "boomdrive: wrote $path"
}

# herdr's own file, written from `$1` only where nothing stands there.
herdrConfig() {
  once "$1" "${XDG_CONFIG_HOME:-$HOME/.config}/herdr"
}

# SecretSpec's user-global file, written from `$1` only where nothing
# stands there nor at its earlier path on macOS.
secretspecConfig() {
  once "$1" "${XDG_CONFIG_HOME:-$HOME/.config}/secretspec" \
    "$HOME/Library/Application Support/secretspec/config.toml"
}

# <source> made the file <path> in <folder>, 0644: written beside it and
# hard-linked there, which fails where anything stands at the path, so it
# never replaces one.
fresh() {
  source=$1
  folder=$2
  path=$3
  mkdir -p "$folder" || return 1
  temporary=$(mktemp "$path.XXXXXX") || return 1
  if ! cat "$source" >"$temporary" || ! chmod 0644 "$temporary" ||
    ! ln "$temporary" "$path"; then
    rm -f "$temporary"
    return 1
  fi
  rm -f "$temporary"
}

# Claude Code's command `claude $@` in the home $home, its default where
# $home is empty: its answer in `answer`. Where Claude Code refuses or
# fails it, one line names $where, the command and the answer's `message`,
# or else Claude Code's words, and it returns 1.
ask() {
  if answer=$(
    if [ -n "$home" ]; then
      CLAUDE_CONFIG_DIR=$home
      export CLAUDE_CONFIG_DIR
    else
      unset CLAUDE_CONFIG_DIR
    fi
    "$claude" "$@" </dev/null 2>"$errors"
  ); then
    return 0
  fi
  message=$(printf '%s\n' "$answer" | "$jq" -r '.message // empty' 2>/dev/null) || message=
  if [ -z "$message" ]; then
    message=$(oneline "$(cat "$errors" 2>/dev/null)")
  fi
  if [ -z "$message" ]; then
    message=$(oneline "$answer")
  fi
  message=$(oneline "$message")
  echo "boomdrive: Claude Code refused \`claude $*\` in $where: $message" >&2
  return 1
}

# The second word of the line of `$2` whose first word is `$1`.
versionOf() {
  printf '%s\n' "$2" | awk -v name="$1" '$1 == name { print $2; exit }'
}

# Whether the home's list, $held, holds `$1`.
holding() {
  printf '%s\n' "$held" | awk -v name="$1" '$1 == name { found = 1 } END { exit !found }'
}

# The set's plugins in the home `$1`, Claude Code's default where empty.
inHome() {
  home=$1
  if [ -n "$home" ]; then
    where=$home
  else
    where="Claude Code's default home"
  fi
  ask plugin marketplace add "$marketplace" --json || true
  held=
  if ask plugin list --json; then
    held=$(printf '%s\n' "$answer" | "$jq" -r '
      .[]? | select((.id // "") | endswith("@boomdrive"))
      | "\(.id | rtrimstr("@boomdrive")) \(.version // "")"
    ' 2>/dev/null) || held=
  fi
  for plugin in $installing; do
    if ! holding "$plugin"; then
      ask plugin install "$plugin@boomdrive" --json || true
    elif [ "$(versionOf "$plugin" "$held")" != "$(versionOf "$plugin" "$offered")" ]; then
      ask plugin update "$plugin@boomdrive" --scope user --json || true
    fi
  done
  for plugin in $removing; do
    if holding "$plugin"; then
      ask plugin uninstall "$plugin@boomdrive" --json || true
    fi
  done
}

sessions() {
  flume=$1
  jq=$2
  marketplace=$3
  shift 3
  installing=
  removing=
  side=installing
  for plugin in "$@"; do
    if [ "$plugin" = -- ]; then
      side=removing
    elif [ "$side" = installing ]; then
      installing="$installing $plugin"
    else
      removing="$removing $plugin"
    fi
  done

  if ! claude=$(command -v claude); then
    echo "boomdrive: found no claude on PATH, so no Claude Code home has the set's plugins" >&2
    return
  fi
  errors=$(mktemp "${TMPDIR:-/tmp}/boomdrive.XXXXXXXX") || errors=/dev/null
  if [ "$errors" != /dev/null ]; then
    trap 'rm -f "$errors"' EXIT
  fi
  offered=$("$jq" -r '.plugins[]? | "\(.name) \(.version // "")"' \
    "$marketplace/.claude-plugin/marketplace.json" 2>/dev/null) || offered=

  if status=$("$flume" --json status </dev/null 2>"$errors") &&
    homes=$(printf '%s\n' "$status" | "$jq" -r '
      .status.host.pools[]?.accounts[]?
      | select(.program == "claude") | .home
      | select(type == "string" and . != "")
    ' 2>/dev/null); then
    homes=$(printf '%s\n' "$homes" | awk 'NF && !seen[$0]++')
  else
    words=$(oneline "$(cat "$errors" 2>/dev/null)")
    if [ -z "$words" ]; then
      words=$(oneline "$status")
    fi
    echo "boomdrive: could not read Flume's status, so the set's Claude Code plugins go into Claude Code's default home alone: $words" >&2
    homes=
  fi

  inHome ""
  while IFS= read -r each; do
    [ -n "$each" ] || continue
    inHome "$each"
  done <<HOMES
$homes
HOMES
}

# <source> written to <path>, 0644, its folders made 0755 where they are
# missing.
document() {
  source=$1
  path=$2
  under=$(dirname "$path")
  if [ ! -d "$under" ]; then
    (umask 022 && mkdir -p "$under") || return 1
  fi
  if [ -d "$path" ] && [ ! -L "$path" ]; then
    echo "a folder is there"
    return 1
  fi
  temporary=$(mktemp "$path.XXXXXX") || return 1
  if ! cat "$source" >"$temporary" || ! chmod 0644 "$temporary"; then
    rm -f "$temporary"
    return 1
  fi
  if [ -L "$path" ]; then
    rm -f "$path" || {
      rm -f "$temporary"
      return 1
    }
  fi
  mv -f "$temporary" "$path" || {
    rm -f "$temporary"
    return 1
  }
}

managed() {
  path=$1
  if [ $# -eq 1 ]; then
    if [ ! -e "$path" ] && [ ! -L "$path" ]; then
      return
    fi
    if [ -d "$path" ] && [ ! -L "$path" ]; then
      echo "boomdrive: did not remove $path: a folder is there" >&2
      return
    fi
    if ! words=$(rm -f "$path" 2>&1); then
      words=$(printf '%s\n' "$words" | tr '\n' ' ')
      echo "boomdrive: did not remove $path: ${words% }" >&2
      return
    fi
    echo "boomdrive: removed $path"
    return
  fi
  source=$2
  if [ -f "$path" ] && [ ! -L "$path" ] && cmp -s "$source" "$path" &&
    [ -n "$(find "$path" -prune -perm 0644)" ]; then
    return
  fi
  if ! words=$(document "$source" "$path" 2>&1); then
    words=$(printf '%s\n' "$words" | tr '\n' ' ')
    echo "boomdrive: did not write $path: ${words% }" >&2
    return
  fi
  echo "boomdrive: wrote $path"
}

# The distinct SHA-1s of the identities for code signing named Boomdrive
# runner in the keychain `$1`, in `shas`, and how many there are, in
# `count`.
lookup() {
  if ! listed=$(security find-identity -p codesigning "$1" 2>&1); then
    echo "boomdrive: could not read the identities in $1: $(oneline "$listed")" >&2
    exit 1
  fi
  shas=$(printf '%s\n' "$listed" | awk -v name='"Boomdrive runner"' 'index($0, name) { print $2 }' | sort -u)
  count=$(printf '%s\n' "$shas" | awk 'NF { n++ } END { print n + 0 }')
}

# A key and a self-signed certificate for code signing named Boomdrive
# runner, made in a folder of its own that only this user reads and that
# goes whatever happens, then imported into the keychain `$1`, the key
# non-extractable and usable by codesign alone.
identity() (
  keychain=$1
  umask 077
  # Named under TMPDIR, which macOS's mktemp -d alone does not read.
  made=$(mktemp -d "${TMPDIR:-/tmp}/boomdrive.XXXXXXXX")
  trap 'rm -rf "$made"' EXIT
  trap 'exit 1' HUP INT TERM
  cat >"$made/openssl.cnf" <<'CONFIG'
[req]
prompt = no
distinguished_name = name
x509_extensions = extensions

[name]
CN = Boomdrive runner

[extensions]
basicConstraints = critical,CA:false
keyUsage = critical,digitalSignature
extendedKeyUsage = critical,codeSigning
CONFIG
  if ! words=$(openssl req -x509 -newkey rsa:2048 -nodes -days 7300 \
    -config "$made/openssl.cnf" -keyout "$made/key.pem" -out "$made/cert.pem" 2>&1) ||
    ! words=$(security import "$made/key.pem" -k "$keychain" -x -T /usr/bin/codesign 2>&1) ||
    ! words=$(security import "$made/cert.pem" -k "$keychain" 2>&1); then
    echo "boomdrive: could not make the code-signing identity in $keychain: $(oneline "$words")" >&2
    exit 1
  fi
)

# The copy's version file, `$version`, made the bytes of the program's,
# `$given`, by a rename from `$version.new`, or removed where the program
# has none, saying nothing; its status is the step's that failed.
versioned() {
  if [ -e "$given" ]; then
    rm -f "$version.new" &&
      cp "$given" "$version.new" &&
      chmod 0644 "$version.new" &&
      mv -f "$version.new" "$version"
  else
    rm -f "$version"
  fi
}

sign() {
  keychain=$1
  folder=$2
  program=$3

  # The folder: made where it is not there, and trusted only where it is a
  # folder the step's own user owns and no other user can write. It
  # changes no owner and no mode.
  if [ ! -e "$folder" ] && [ ! -L "$folder" ]; then
    if ! words=$(mkdir -m 0755 "$folder" 2>&1); then
      echo "boomdrive: could not sign $program into $folder: $(oneline "$words")" >&2
      exit 1
    fi
  fi
  listing=$(ls -ldn "$folder")
  mode=$(printf '%s\n' "$listing" | awk '{ print $1 }')
  owner=$(printf '%s\n' "$listing" | awk '{ print $3 }')
  case $mode in
  d????-??-*) shut=yes ;;
  *) shut=no ;;
  esac
  if [ "$shut" = no ] || [ "$owner" != "$(id -u)" ]; then
    echo "boomdrive: $folder is writable by a user other than $(id -un): signed nothing" >&2
    exit 1
  fi

  # The identity: the one the keychain holds, or one made where it holds
  # none. A listing it cannot read makes none, so a second is never made
  # beside one it could not see.
  lookup "$keychain"
  if [ "$count" -eq 0 ]; then
    identity "$keychain"
    lookup "$keychain"
    if [ "$count" -eq 0 ]; then
      echo "boomdrive: could not make the code-signing identity in $keychain: it lists none named Boomdrive runner after the import" >&2
      exit 1
    fi
    if [ "$count" -eq 1 ]; then
      echo "boomdrive: made the code-signing identity Boomdrive runner, $shas, in $keychain"
    fi
  fi
  if [ "$count" -gt 1 ]; then
    each=$(printf '%s\n' "$shas" | awk 'NR > 1 { printf ", " } { printf "%s", $0 }')
    echo "boomdrive: $keychain holds $count identities named Boomdrive runner, $each: signed nothing; remove all but one" >&2
    exit 1
  fi
  sha=$shas

  # The copy, named after the program: made only where none is there, it
  # was made from another program, or it is not signed with the identity.
  # Its version file, beside it, is the bytes of the one beside the
  # program, or none where the program has none
  # (a-tool-reads-its-version-from-the-package-that-installed-it).
  name=$(basename "$program")
  copy=$folder/$name
  source=$folder/$name.source
  given=$(dirname "$program")/$name.version
  version=$folder/$name.version
  if [ -e "$copy" ] && [ "$(cat "$source" 2>/dev/null)" = "$program" ] &&
    codesign --verify -R "=certificate leaf = H\"$sha\"" "$copy" >/dev/null 2>&1; then
    # The same build: its version file alone, where it differs. One it
    # cannot keep removes the source, so the agent runs the package's own
    # flume.
    if [ -e "$given" ]; then
      if cmp -s "$given" "$version"; then
        return 0
      fi
    elif [ ! -e "$version" ] && [ ! -L "$version" ]; then
      return 0
    fi
    if ! words=$(versioned 2>&1); then
      rm -f "$version.new" "$source"
      echo "boomdrive: could not keep the version of $program beside $copy: $(oneline "$words")" >&2
      exit 1
    fi
    if [ -e "$given" ]; then
      echo "boomdrive: wrote $version, from $given"
    else
      echo "boomdrive: removed $version, since $program has no version beside it"
    fi
    return 0
  fi
  # Made and signed beside the copy, which stays as it was where either
  # fails.
  if ! words=$({ cp "$program" "$copy.new" && chmod 0755 "$copy.new"; } 2>&1) ||
    ! words=$(codesign --force --sign "$sha" --keychain "$keychain" \
      --identifier "$name" --timestamp=none "$copy.new" 2>&1); then
    rm -f "$copy.new"
    echo "boomdrive: could not sign $program into $folder: $(oneline "$words")" >&2
    exit 1
  fi
  # Put in place with its source removed first and written last, after
  # its version file, so the source never names a program the copy was
  # not made from, nor one whose version file is not beside it.
  if ! words=$({
    rm -f "$source" &&
      mv -f "$copy.new" "$copy" &&
      versioned &&
      printf '%s\n' "$program" >"$source.new" &&
      mv -f "$source.new" "$source"
  } 2>&1); then
    rm -f "$copy.new" "$version.new" "$source.new"
    echo "boomdrive: could not sign $program into $folder: $(oneline "$words")" >&2
    exit 1
  fi
  echo "boomdrive: signed $copy, made from $program, with Boomdrive runner, $sha"
}

case ${1:-} in
millpond)
  [ $# -eq 2 ] || usage
  millpond "$2"
  ;;
plugins)
  [ $# -ge 3 ] || usage
  shift
  plugins "$@"
  ;;
herdr)
  [ $# -eq 2 ] || usage
  herdrConfig "$2"
  ;;
secretspec)
  [ $# -eq 2 ] || usage
  secretspecConfig "$2"
  ;;
claude)
  [ $# -ge 5 ] || usage
  shift
  sessions "$@"
  ;;
managed)
  [ $# -eq 2 ] || [ $# -eq 3 ] || usage
  shift
  managed "$@"
  ;;
sign)
  [ $# -eq 4 ] || usage
  shift
  sign "$@"
  ;;
*) usage ;;
esac
