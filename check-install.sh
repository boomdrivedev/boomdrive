#!/bin/sh
# shellcheck disable=SC2016 # the stubs' bodies expand at their run.
# root:install: the install's scenarios, each run of install.sh on a
# scratch home whose PATH holds stubs of the programs it runs (uname,
# curl, sudo, nix, Nix's installer, flume, launchctl and id), each of
# which writes its arguments to a log. The nix stub gives the install and
# the uninstall a profile of install-cases/profiles/ for nix profile list,
# and reads it with the shell's own nix, which fetches nothing:
# install-cases/profiles/set.json is an earlier release's set beside the
# person's own ripgrep, none.json the person's ripgrep alone, and
# release.json the five elements this release's install adds and its
# git, whose flake the cases move to the tag the install adds. The curl
# stub answers the install's ask for the latest release with GitHub's
# redirect to the tag v0.56.0, or fails it where a case says so. Each
# scenario runs under the devenv shell's sh and, where BOOMDRIVE_MAC_SH
# is set, under macOS's /bin/sh, bash 3.2.57 in POSIX mode
# (the-gate-reads-each-mac-script-with-macos-bin-sh). Each line is one
# scenario, pass or fail: the scenarios prove
# the-one-install-is-a-script-that-adds-the-set-from-the-flake, and the
# command line's refusals are one table of cases
# (wrong-input-is-one-table-of-cases-for-each-input).
#
#   sh check-install.sh
set -u

tree=$(cd "$(dirname "$0")" && pwd)
scratch=$(mktemp -d "${TMPDIR:-/tmp}/check-install.XXXXXX")
trap 'rm -rf "$scratch"' EXIT
status=0
fail() {
  echo "install: fail: $*"
  status=1
}
pass() {
  echo "install: pass: $*"
}

# The tag of the release that the curl stub says GitHub marks latest,
# which the install adds where it is given no --version, and the install's
# one ask of GitHub for it, as the curl stub logs it.
tag=v0.56.0
latest=https://github.com/boomdrivedev/boomdrive/releases/latest
ask="curl -fsS -o /dev/null -w %{redirect_url} $latest"

# The shell's own nix, found before a case narrows the PATH: the nix stub
# runs it for the uninstall's eval of the profile's JSON, which fetches
# nothing.
real_nix=$(command -v nix 2>/dev/null || true)
flake=github:boomdrivedev/boomdrive/$tag

# The real programs the install and the stubs run, each linked into one
# folder, so no other program of the host, nix among them, is on the
# PATH a case gives.
tools=$scratch/tools
mkdir -p "$tools"
for tool in sh cat cp mkdir rm mktemp awk sed grep readlink chmod printf tr env shasum sha256sum; do
  found=$(command -v "$tool" 2>/dev/null) || continue
  case $found in
  /*) ln -s "$found" "$tools/$tool" ;;
  esac
done

# The stub installer the stub curl gives, and a copy of install.sh that
# pins its digest in place of Nix's, so a case can run past the check.
installer=$scratch/nix-installer
cat >"$installer" <<'EOF'
#!/bin/sh
echo "installer $*" >>"$STUB_LOG"
while [ $# -gt 0 ]; do
  [ "$1" = --nix-extra-conf-file ] && cat "$2" >"$STUB_LOG.nix-conf"
  shift
done
cp "$STUB_NIX" "$STUB_BIN/nix"
EOF
if command -v shasum >/dev/null 2>&1; then
  stub_digest=$(shasum -a 256 "$installer" | awk '{ print $1 }')
else
  stub_digest=$(sha256sum "$installer" | awk '{ print $1 }')
fi
pinned=$scratch/install-pinned.sh
sed "s/^nix_installer_sha256=.*/nix_installer_sha256=$stub_digest/" "$tree/install.sh" >"$pinned"

# The stubs. STUB_* are the case's, which install.sh reads none of.
stubs=$scratch/stubs
mkdir -p "$stubs"
cat >"$stubs/uname" <<'EOF'
#!/bin/sh
case $1 in
-s) echo "$STUB_SYSTEM" ;;
-m) echo "$STUB_MACHINE" ;;
esac
EOF
cat >"$stubs/curl" <<'EOF'
#!/bin/sh
echo "curl $*" >>"$STUB_LOG"
case "$*" in
*/releases/latest)
  [ "${STUB_LATEST_EXIT:-0}" -eq 0 ] || exit "$STUB_LATEST_EXIT"
  printf '%s' "$STUB_LATEST"
  exit 0
  ;;
esac
while [ $# -gt 0 ]; do
  [ "$1" = -o ] && cp "$STUB_INSTALLER" "$2"
  shift
done
EOF
cat >"$stubs/sudo" <<'EOF'
#!/bin/sh
echo "sudo $*" >>"$STUB_LOG"
if [ "$1" = tee ]; then
  cat >>"$STUB_LOG.sudo-tee"
  exit "${STUB_TEE_EXIT:-0}"
fi
EOF
cat >"$stubs/nix" <<'EOF'
#!/bin/sh
echo "nix $*" >>"$STUB_LOG"
case "$*" in
*"config show substituters") echo "$STUB_SUBSTITUTERS" ;;
*"config show trusted-public-keys") echo "$STUB_KEYS" ;;
*"profile add"*)
  mkdir -p "$HOME/.nix-profile/bin"
  cp "$STUB_FLUME" "$HOME/.nix-profile/bin/flume"
  ;;
*"profile list --json") cat "$STUB_PROFILE" ;;
*"profile remove"*) exit "${STUB_REMOVE_EXIT:-0}" ;;
*getFlake*) printf '%s' "$STUB_REVISION" ;;
*" eval "*) exec "$STUB_REAL_NIX" "$@" ;;
esac
EOF
cat >"$stubs/flume" <<'EOF'
#!/bin/sh
echo "flume $*" >>"$STUB_LOG"
exit "${STUB_FLUME_EXIT:-0}"
EOF
cat >"$stubs/launchctl" <<'EOF'
#!/bin/sh
echo "launchctl $*" >>"$STUB_LOG"
case $1 in
print)
  for label in $STUB_LOADED; do
    [ "$2" = "gui/501/$label" ] && exit 0
  done
  exit 113
  ;;
bootout) exit "${STUB_BOOTOUT_EXIT:-0}" ;;
esac
EOF
cat >"$stubs/id" <<'EOF'
#!/bin/sh
echo "id $*" >>"$STUB_LOG"
echo 501
EOF
cat >"$stubs/determinate-nixd" <<'EOF'
#!/bin/sh
exit 0
EOF
chmod +x "$stubs"/* "$installer"

shells="sh"
[ -n "${BOOMDRIVE_MAC_SH:-}" ] && shells="sh mac"

# Runs the install `$script` under the shell `$shell` for the case `$1`,
# with the stubs the case names in $with and the flags after it, and no
# terminal on its standard input. Where $page is yes, it runs the script
# as the page's command does, as the argument of `sh -c`. Sets $code,
# $said, $log and $home.
run() {
  case_dir=$scratch/$shell/$1
  shift
  home=$case_dir/home
  bin=$case_dir/bin
  log=$case_dir/log
  mkdir -p "$home" "$bin"
  : >"$log"
  for stub in uname curl sudo $with; do
    cp "$stubs/$stub" "$bin/$stub"
  done
  if [ "$shell" = mac ]; then
    runner="$BOOMDRIVE_MAC_SH --posix"
  else
    runner="sh"
  fi
  if [ "${page:-}" = yes ]; then
    set -- -c "$(cat "$script")" install "$@"
  else
    set -- "$script" "$@"
  fi
  code=0
  # shellcheck disable=SC2086 # $runner is a shell and its flag.
  said=$(env -i HOME="$home" PATH="$bin:$tools" TMPDIR="$case_dir" \
    STUB_LOG="$log" STUB_BIN="$bin" STUB_NIX="$stubs/nix" \
    STUB_FLUME="$stubs/flume" STUB_FLUME_EXIT="${flume_exit:-0}" \
    STUB_INSTALLER="$installer" STUB_SYSTEM="${system:-Darwin}" STUB_MACHINE="${machine:-arm64}" \
    STUB_SUBSTITUTERS="${substituters:-}" STUB_KEYS="${keys:-}" STUB_TEE_EXIT="${tee_exit:-0}" \
    STUB_REAL_NIX="$real_nix" STUB_PROFILE="$profiles/${profile:-set}.json" STUB_REVISION="${revision:-}" \
    STUB_LOADED="${loaded:-}" STUB_BOOTOUT_EXIT="${bootout_exit:-0}" STUB_REMOVE_EXIT="${remove_exit:-0}" \
    STUB_LATEST="${redirect-https://github.com/boomdrivedev/boomdrive/releases/tag/$tag}" \
    STUB_LATEST_EXIT="${latest_exit:-0}" \
    $runner "$@" 2>&1 </dev/null) || code=$?
}

# Whether the log holds a line equal to $1.
logged() {
  grep -qxF -- "$1" "$log"
}

# The log's lines but the install's ask of GitHub for its latest release.
unasked() {
  grep -vxF -- "$ask" "$log"
}

# How many times the log holds the install's ask.
asked() {
  grep -cxF -- "$ask" "$log"
}

cloud=https://cloud.example
one_time=a-one-time-code
attach="--cloud $cloud --code $one_time"
cache=https://boomdrive.cachix.org
key=boomdrive.cachix.org-1:vHLgmasPg2jKqkvPXWOOrYzspoGL2xxsW4fAuHBtiag=
add="nix --extra-experimental-features nix-command flakes profile add --inputs-from $flake $flake#flume $flake#sluice $flake#herdr $flake#herdr-plugins $flake#rollway nixpkgs#git"

# The profiles the nix stub gives: install-cases/profiles/'s, and
# release.json's set moved to the tag the install adds.
profiles=$scratch/profiles
mkdir -p "$profiles"
cp "$tree"/install-cases/profiles/*.json "$profiles/"
sed "s|github:boomdrivedev/boomdrive/v0\.1\.0|$flake|" "$tree/install-cases/profiles/release.json" >"$profiles/release.json"

# The nixpkgs revision that the set's flake in install-cases/profiles/
# locks, and the labels of setup's agents.
set_nixpkgs=9a1c3e5b7d2f4a6c8e0b1d3f5a7c9e1b3d5f7a9c
labels="io.github.agentplot.boomdrive io.github.agentplot.sluice"

# Writes a plist of each label after $2 into the LaunchAgents of the
# case $1's home.
plists() {
  dir=$scratch/$shell/$1/home/Library/LaunchAgents
  shift
  mkdir -p "$dir"
  for label in "$@"; do
    printf '<plist version="1.0"><dict><key>Label</key><string>%s</string></dict></plist>\n' "$label" >"$dir/$label.plist"
  done
}

# Whether $said names each element of the set and git as one the
# uninstall takes out, and not ripgrep.
names_the_set() {
  for name in boomdrive crew flume sluice herdr herdr-plugins git; do
    printf '%s\n' "$said" | grep -qF "  $name, from" || return 1
  done
  ! printf '%s\n' "$said" | grep -qF "  ripgrep, from"
}

# Whether the attach command is the last line of the log, and no line
# before it holds the code.
attached() {
  [ "$(sed -n '$p' "$log")" = "flume host attach --cloud $cloud $one_time" ] &&
    ! sed '$d' "$log" | grep -qF "$one_time"
}

# Scenario: No version of its own.
if grep -Eq '^[[:space:]]*version=' "$tree/install.sh"; then
  fail "install.sh sets version=: $(grep -En '^[[:space:]]*version=' "$tree/install.sh")"
else
  pass "install.sh has no line version="
fi

for shell in $shells; do
  script=$tree/install.sh
  system='' machine='' substituters='' keys='' tee_exit='' flume_exit='' page=''
  revision='' loaded='' bootout_exit='' remove_exit='' latest_exit=''
  unset redirect
  # The install's cases run with the person's own ripgrep alone in the
  # profile, unless a case gives another.
  profile=none

  # The command line's refusals, one case of install-cases/usage/ for
  # each kind: A flag that is not the install's, Part of the attach
  # command and The uninstall with an attach command among them. A case's
  # first line is the flags, as sh words, and the rest the install's
  # answer, its exit then its words, compared as they are
  # (wrong-input-is-one-table-of-cases-for-each-input).
  with="nix flume launchctl id"
  for case_file in "$tree"/install-cases/usage/*; do
    name=${case_file##*/}
    flags=$(sed -n 1p "$case_file")
    want=$(sed 1d "$case_file")
    eval "set -- $flags"
    run "usage-$name" "$@"
    got=$(printf 'exit %s\n%s' "$code" "$said")
    if [ "$got" = "$want" ] && [ ! -s "$log" ]; then
      pass "$shell: install-cases/usage/$name answers as the case gives and runs nothing"
    elif [ -s "$log" ]; then
      fail "$shell: install-cases/usage/$name runs a program:
$(cat "$log")"
    else
      fail "$shell: install-cases/usage/$name answers otherwise than the case gives.
The case gives:
$want
The install answers:
$got"
    fi
  done

  # Scenario: Linux.
  system=Linux machine=aarch64
  # shellcheck disable=SC2086
  run linux --yes $attach
  if [ "$code" -eq 2 ] && [ ! -s "$log" ]; then
    case $said in
    *services.boomdrive*"code is not spent"*) pass "$shell: Linux exits 2, naming services.boomdrive and that the code is not spent, and installs nothing" ;;
    *) fail "$shell: Linux exits 2 without naming services.boomdrive and the code: $said" ;;
    esac
  else
    fail "$shell: Linux exits $code, or installs something: $said"
  fi

  # Scenario: A Mac that is not Apple silicon.
  system=Darwin machine=x86_64
  # shellcheck disable=SC2086
  run intel --yes $attach
  if [ "$code" -eq 2 ] && [ ! -s "$log" ]; then
    case $said in
    *"Apple silicon"*) pass "$shell: an Intel Mac exits 2, naming Apple silicon, and installs nothing" ;;
    *) fail "$shell: an Intel Mac exits 2 without naming Apple silicon: $said" ;;
    esac
  else
    fail "$shell: an Intel Mac exits $code, or installs something: $said"
  fi
  system='' machine=''

  # Scenario: Nix sets up the set.
  with="nix"
  mkdir -p "$scratch/$shell/nix-set/home/.config/flume"
  ln -s /nix/store/0000000000000000000000000000000-flume-config.toml \
    "$scratch/$shell/nix-set/home/.config/flume/config.toml"
  # shellcheck disable=SC2086
  run nix-set --yes $attach
  if [ "$code" -eq 2 ] && [ ! -s "$log" ]; then
    case $said in
    *"Nix store"*"flume host attach --cloud $cloud $one_time"*"code is not spent"*) pass "$shell: flume's file that links into the store exits 2, names the attach command alone and installs nothing" ;;
    *) fail "$shell: flume's file that links into the store exits 2 without naming the attach command alone: $said" ;;
    esac
  else
    fail "$shell: flume's file that links into the store exits $code, or installs something: $said"
  fi

  # Scenario: Another release's set in the profile.
  profile='set'
  # shellcheck disable=SC2086
  run other-release --yes $attach
  if [ "$code" -eq 2 ] && ! unasked | grep -Eq 'profile add|^flume |^(sudo|curl) '; then
    case $said in
    *"0.1.0"*"${tag#v}"*"install.sh --uninstall"*) pass "$shell: another release's set in the profile exits 2, naming both versions and install.sh --uninstall, and installs nothing" ;;
    *) fail "$shell: another release's set in the profile exits 2 without naming both versions and install.sh --uninstall: $said" ;;
    esac
  else
    fail "$shell: another release's set in the profile exits $code, or installs something: $said
$(cat "$log")"
  fi

  # Scenario: This release's set in the profile, its flume in the
  # profile's folder of programs.
  profile=release
  with="nix flume"
  mkdir -p "$scratch/$shell/this-release/home/.nix-profile/bin"
  cp "$stubs/flume" "$scratch/$shell/this-release/home/.nix-profile/bin/flume"
  # shellcheck disable=SC2086
  run this-release $attach
  if [ "$code" -eq 0 ] && attached && ! grep -q 'profile add' "$log"; then
    pass "$shell: this release's set in the profile adds nothing and runs the attach command"
  else
    fail "$shell: this release's set in the profile exits $code, adds something or does not attach: $said
$(cat "$log")"
  fi
  profile=none

  # Scenario: No Nix, and no answer.
  with=""
  # shellcheck disable=SC2086
  run no-answer $attach
  if [ "$code" -eq 2 ] && [ "$(cat "$log")" = "$ask" ]; then
    case $said in
    *"Nix 2."*"$cache"*"--yes"*"code is not spent"*) pass "$shell: no Nix and no --yes off a terminal names Nix, the cache and --yes, exits 2 and fetches nothing" ;;
    *) fail "$shell: no Nix and no --yes exits 2 without naming Nix, the cache and --yes: $said" ;;
    esac
  else
    fail "$shell: no Nix and no --yes exits $code, or fetches more than the latest release's tag: $said"
  fi

  # Scenario: Nix's installer whose digest is not the pinned one.
  # shellcheck disable=SC2086
  run digest --yes $attach
  if [ "$code" -eq 1 ] && ! grep -q '^installer ' "$log" && ! grep -q '^flume ' "$log"; then
    case $said in
    *"$stub_digest"*"is not run"*) pass "$shell: an installer whose digest is not the pinned one exits 1, naming its digest, and is not run" ;;
    *) fail "$shell: an installer whose digest is not the pinned one exits 1 without naming its digest: $said" ;;
    esac
  else
    fail "$shell: an installer whose digest is not the pinned one exits $code, or is run: $said"
  fi

  # Scenario: No Nix, and yes.
  script=$pinned
  # shellcheck disable=SC2086
  run no-nix --yes $attach
  conf=$(cat "$log.nix-conf" 2>/dev/null)
  want_conf="experimental-features = nix-command flakes
extra-substituters = $cache
extra-trusted-public-keys = $key"
  if [ "$code" -eq 0 ] &&
    grep -q '^curl .*https://releases\.nixos\.org/nix/nix-[0-9.]*/install$' "$log" &&
    grep -q '^installer --daemon --yes --nix-extra-conf-file ' "$log" &&
    [ "$conf" = "$want_conf" ] && logged "$add" && attached; then
    pass "$shell: no Nix and --yes installs Nix with the cache in its configuration, adds the set at $tag and runs the attach command"
  else
    fail "$shell: no Nix and --yes exits $code, or does not install Nix with the cache, add the set and attach: $said
$(cat "$log")"
  fi
  script=$tree/install.sh

  # Scenario: Nix that uses the cache.
  with="nix"
  substituters="https://cache.nixos.org/ $cache"
  keys="cache.nixos.org-1:6NCHdD59X431o0gWypbMrAURkbJ16ZPMQFGspcDShjY= $key"
  # shellcheck disable=SC2086
  run uses-cache $attach
  if [ "$code" -eq 0 ] && ! unasked | grep -Eq '^(sudo|curl) ' && logged "$add" && attached; then
    pass "$shell: Nix that uses the cache asks nothing, adds the set and runs the attach command"
  else
    fail "$shell: Nix that uses the cache exits $code, or runs sudo or curl, or does not add the set and attach: $said"
  fi

  # Scenario: The latest release.
  run latest --yes
  if [ "$code" -eq 0 ] && [ "$(asked)" -eq 1 ] && [ "$(grep -c '^curl ' "$log")" -eq 1 ] && logged "$add"; then
    case $said in
    *"adds the set at $tag "*) pass "$shell: with no --version, the install asks GitHub once, adds the set at $tag and says so" ;;
    *) fail "$shell: with no --version, the install does not say it adds $tag: $said" ;;
    esac
  else
    fail "$shell: with no --version, the install exits $code, asks GitHub other than once, or does not add the set at $tag: $said
$(cat "$log")"
  fi

  # Scenario: A version given.
  given=github:boomdrivedev/boomdrive/v0.55.12
  run version-given --yes --version v0.55.12
  if [ "$code" -eq 0 ] && ! grep -q '^curl ' "$log" &&
    logged "nix --extra-experimental-features nix-command flakes profile add --inputs-from $given $given#flume $given#sluice $given#herdr $given#herdr-plugins $given#rollway nixpkgs#git"; then
    pass "$shell: --version v0.55.12 asks GitHub nothing and adds the set at v0.55.12"
  else
    fail "$shell: --version v0.55.12 exits $code, asks GitHub, or does not add the set at v0.55.12: $said
$(cat "$log")"
  fi

  # Scenario: GitHub does not answer.
  latest_exit=22
  # shellcheck disable=SC2086
  run no-answer-github --yes $attach
  if [ "$code" -eq 1 ] && [ "$(cat "$log")" = "$ask" ]; then
    case $said in
    *"$latest"*"--version"*"code is not spent"*) pass "$shell: a failed ask of GitHub exits 1, names its address and --version, and installs nothing" ;;
    *) fail "$shell: a failed ask of GitHub exits 1 without naming its address and --version: $said" ;;
    esac
  else
    fail "$shell: a failed ask of GitHub exits $code, or runs more than the ask: $said
$(cat "$log")"
  fi
  latest_exit=''

  # Scenario: GitHub's address names no tag.
  redirect=https://github.com/boomdrivedev/boomdrive/releases
  run no-tag --yes
  if [ "$code" -eq 1 ] && [ "$(cat "$log")" = "$ask" ]; then
    case $said in
    *"$latest"*"--version"*) pass "$shell: an address of GitHub's that names no tag exits 1, names the ask's address and --version, and installs nothing" ;;
    *) fail "$shell: an address of GitHub's that names no tag exits 1 without naming the address and --version: $said" ;;
    esac
  else
    fail "$shell: an address of GitHub's that names no tag exits $code, or runs more than the ask: $said
$(cat "$log")"
  fi
  unset redirect

  # Scenario: The command the page copies.
  page=yes
  # shellcheck disable=SC2086
  run page --yes $attach
  if [ "$code" -eq 0 ] && logged "$add" && attached; then
    pass "$shell: the command the page copies, run as sh -c's argument, adds the set and runs the attach command"
  else
    fail "$shell: the command the page copies exits $code, or does not add the set and attach: $said"
  fi
  page=''

  # Scenario: The set added.
  # shellcheck disable=SC2086
  run set-added --yes $attach
  if [ "$code" -eq 0 ] && logged "$add" && [ "$(grep -c 'profile add' "$log")" -eq 1 ]; then
    case $said in
    *"flume, sluice, herdr with its plugins, Rollway, and git"*) pass "$shell: the set added is one nix profile add of flume, sluice, herdr, its plugins, Rollway and git" ;;
    *) fail "$shell: the set added is not named before the install asks: $said" ;;
    esac
  else
    fail "$shell: the set added exits $code, or is not one nix profile add of the set: $said
$(cat "$log")"
  fi

  # Scenario: No runner and no crew.
  adds=$(printf '%s\n' "$said" | grep 'adds the set')
  if grep -q 'profile add' "$log" && ! grep 'profile add' "$log" | grep -Eq '#boomdrive |#crew ' &&
    [ -n "$adds" ] && ! printf '%s\n' "$adds" | grep -Eqi 'runner|crew'; then
    pass "$shell: the set added names neither the runner nor crew, in its nix profile add or in what it says it adds"
  else
    fail "$shell: the set added names the runner or crew: $adds
$(grep 'profile add' "$log")"
  fi

  # Scenario: An attach command.
  # shellcheck disable=SC2086
  run attach --yes $attach
  if [ "$code" -eq 0 ] && attached; then
    pass "$shell: an attach command is the install's last command, and no program before it has the code"
  else
    fail "$shell: an attach command exits $code, is not the last command, or an earlier program has the code: $said
$(cat "$log")"
  fi

  # Scenario: A refused attach.
  flume_exit=1
  # shellcheck disable=SC2086
  run refused --yes $attach
  if [ "$code" -eq 1 ] && attached; then
    pass "$shell: a refused attach exits 1, the attach's exit"
  else
    fail "$shell: a refused attach exits $code, or does not run the attach command: $said"
  fi
  flume_exit=''

  # Scenario: No attach command.
  run install-only --yes
  if [ "$code" -eq 0 ] && logged "$add" && ! grep -q '^flume ' "$log"; then
    case $said in
    *"boomdrive setup"*) fail "$shell: no attach command names boomdrive setup: $said" ;;
    *"flume host attach"*"github:boomdrivedev/crew"*"crew's stable"*) pass "$shell: no attach command adds the set, attaches nothing, and names flume host attach and crew's flake at crew's stable" ;;
    *) fail "$shell: no attach command does not name flume host attach and crew's flake at crew's stable: $said" ;;
    esac
  else
    fail "$shell: no attach command exits $code, or does not add the set, or attaches: $said"
  fi

  # Scenario: Nix that does not use the cache, and no answer.
  substituters="https://cache.nixos.org/"
  keys="cache.nixos.org-1:6NCHdD59X431o0gWypbMrAURkbJ16ZPMQFGspcDShjY="
  # shellcheck disable=SC2086
  run no-cache $attach
  if [ "$code" -eq 2 ] && ! grep -Eq '^sudo |profile add' "$log"; then
    case $said in
    *"/etc/nix/nix.conf"*"extra-substituters = $cache"*"extra-trusted-public-keys = $key"*"--yes"*) pass "$shell: Nix that does not use the cache, with no --yes, names the file and its lines, exits 2 and changes nothing" ;;
    *) fail "$shell: Nix that does not use the cache, with no --yes, exits 2 without naming the file and its lines: $said" ;;
    esac
  else
    fail "$shell: Nix that does not use the cache, with no --yes, exits $code, or changes something: $said"
  fi

  # Scenario: Nix that does not use the cache, and yes.
  # shellcheck disable=SC2086
  run add-cache --yes $attach
  if [ "$code" -eq 0 ] && logged "sudo tee -a /etc/nix/nix.conf" &&
    [ "$(cat "$log.sudo-tee")" = "extra-substituters = $cache
extra-trusted-public-keys = $key" ] &&
    logged "sudo launchctl kickstart -k system/org.nixos.nix-daemon" &&
    logged "$add" && attached; then
    pass "$shell: Nix that does not use the cache, with --yes, adds its lines to /etc/nix/nix.conf, restarts the daemon, adds the set and runs the attach command"
  else
    fail "$shell: Nix that does not use the cache, with --yes, exits $code, or does not add the lines, restart the daemon, add the set and attach: $said"
  fi

  # Scenario: Determinate's Nix.
  with="nix determinate-nixd"
  # shellcheck disable=SC2086
  run determinate --yes $attach
  if [ "$code" -eq 0 ] && logged "sudo tee -a /etc/nix/nix.custom.conf" &&
    logged "sudo launchctl kickstart -k system/systems.determinate.nix-daemon" && attached; then
    pass "$shell: Determinate's Nix takes the lines in /etc/nix/nix.custom.conf and restarts its own daemon"
  else
    fail "$shell: Determinate's Nix exits $code, or does not take the lines in nix.custom.conf and restart its daemon: $said"
  fi

  # Scenario: A Nix configuration the install cannot write.
  with="nix"
  tee_exit=1
  # shellcheck disable=SC2086
  run read-only --yes $attach
  if [ "$code" -eq 2 ] && ! grep -Eq 'launchctl|profile add' "$log" && ! grep -q '^flume ' "$log"; then
    pass "$shell: a Nix configuration the install cannot write exits 2 and adds nothing"
  else
    fail "$shell: a Nix configuration the install cannot write exits $code, or adds something: $said"
  fi
  tee_exit=''
  substituters='' keys=''

  # The uninstall's cases run with an earlier release's set in the
  # profile, unless a case gives another.
  profile=''

  # Scenario: The uninstall on Linux.
  with="nix launchctl id"
  system=Linux machine=aarch64
  run uninstall-linux --uninstall --yes
  if [ "$code" -eq 2 ] && [ ! -s "$log" ]; then
    case $said in
    *services.boomdrive*) pass "$shell: the uninstall on Linux exits 2, naming services.boomdrive, and runs no nix and no launchctl" ;;
    *) fail "$shell: the uninstall on Linux exits 2 without naming services.boomdrive: $said" ;;
    esac
  else
    fail "$shell: the uninstall on Linux exits $code, or runs something: $said"
  fi
  system='' machine=''

  # Scenario: No answer.
  revision=$set_nixpkgs
  # shellcheck disable=SC2086 # $labels is a list of labels.
  plists no-answer-uninstall $labels
  run no-answer-uninstall --uninstall
  if [ "$code" -eq 2 ] && names_the_set && ! grep -Eq 'profile remove|launchctl bootout' "$log"; then
    case $said in
    *"--yes"*) pass "$shell: the uninstall with no --yes off a terminal names each of the set's elements and --yes, exits 2 and takes nothing out" ;;
    *) fail "$shell: the uninstall with no --yes exits 2 without naming --yes: $said" ;;
    esac
  else
    fail "$shell: the uninstall with no --yes exits $code, does not name each of the set's elements, or takes something out: $said
$(cat "$log")"
  fi

  # Scenario: Nothing to take out.
  profile=none
  run nothing --uninstall
  if [ "$code" -eq 0 ] && ! grep -q 'profile remove' "$log"; then
    case $said in
    *"Nothing is to take out"*) pass "$shell: the uninstall with nothing to take out says so and exits 0" ;;
    *) fail "$shell: the uninstall with nothing to take out does not say so: $said" ;;
    esac
  else
    fail "$shell: the uninstall with nothing to take out exits $code, or takes something out: $said
$(cat "$log")"
  fi
  profile=''

  # Scenario: The set beside the person's own packages.
  run beside --uninstall --yes
  remove="nix --extra-experimental-features nix-command flakes profile remove boomdrive crew flume herdr herdr-plugins sluice git"
  if [ "$code" -eq 0 ] && logged "$remove" && [ "$(grep -c 'profile remove' "$log")" -eq 1 ]; then
    pass "$shell: the uninstall takes out the set's six elements and git with one nix profile remove, and ripgrep stays"
  else
    fail "$shell: the uninstall beside the person's own packages exits $code, or does not remove the seven elements alone: $said
$(cat "$log")"
  fi

  # Scenario: The uninstall asks nothing.
  if ! grep -q '^curl ' "$log"; then
    pass "$shell: the uninstall asks GitHub nothing"
  else
    fail "$shell: the uninstall asks GitHub: $(grep '^curl ' "$log")"
  fi

  # Scenario: This release's set.
  profile=release
  run this-release-uninstall --uninstall --yes
  if [ "$code" -eq 0 ] &&
    logged "nix --extra-experimental-features nix-command flakes profile remove flume herdr herdr-plugins rollway sluice git" &&
    [ "$(grep -c 'profile remove' "$log")" -eq 1 ]; then
    pass "$shell: the uninstall takes out this release's five elements and git with one nix profile remove"
  else
    fail "$shell: the uninstall of this release's set exits $code, or does not remove the six elements alone: $said
$(cat "$log")"
  fi
  profile=''

  # Scenario: A git that the install did not add.
  revision=1111111111111111111111111111111111111111
  run other-git --uninstall --yes
  if [ "$code" -eq 0 ] && logged "${remove% git}" && [ "$(grep -c 'profile remove' "$log")" -eq 1 ]; then
    case $said in
    *"keeps git"*) pass "$shell: a git that the install did not add stays, and the uninstall says so" ;;
    *) fail "$shell: a git that the install did not add stays, and the uninstall does not say so: $said" ;;
    esac
  else
    fail "$shell: a git that the install did not add exits $code, or is taken out: $said
$(cat "$log")"
  fi
  revision=$set_nixpkgs

  # Scenario: A remove that fails.
  remove_exit=1
  run remove-fails --uninstall --yes
  if [ "$code" -eq 1 ]; then
    case $said in
    *"nix profile remove"*) pass "$shell: a nix profile remove that fails exits 1, naming nix profile remove" ;;
    *) fail "$shell: a nix profile remove that fails exits 1 without naming it: $said" ;;
    esac
  else
    fail "$shell: a nix profile remove that fails exits $code: $said"
  fi
  remove_exit=''

  # Scenario: Setup's agents loaded.
  loaded=$labels
  # shellcheck disable=SC2086 # $labels is a list of labels.
  plists agents-loaded $labels
  run agents-loaded --uninstall --yes
  agents_dir=$home/Library/LaunchAgents
  booted=$(grep -n '^launchctl bootout ' "$log" | sed -n '$s/:.*//p')
  removed=$(grep -n 'profile remove' "$log" | sed 's/:.*//')
  if [ "$code" -eq 0 ] &&
    logged "launchctl bootout gui/501/io.github.agentplot.boomdrive" &&
    logged "launchctl bootout gui/501/io.github.agentplot.sluice" &&
    [ ! -e "$agents_dir/io.github.agentplot.boomdrive.plist" ] &&
    [ ! -e "$agents_dir/io.github.agentplot.sluice.plist" ] &&
    [ -n "$booted" ] && [ -n "$removed" ] && [ "$booted" -lt "$removed" ]; then
    pass "$shell: setup's loaded agents are booted out and their plists removed before nix profile remove"
  else
    fail "$shell: setup's loaded agents exit $code, or are not booted out and removed before nix profile remove: $said
$(cat "$log")"
  fi

  # Scenario: An agent that setup did not load.
  plists not-setups org.example.other
  ln -s /nix/store/0000000000000000000000000000000-io.github.agentplot.boomdrive.plist \
    "$scratch/$shell/not-setups/home/Library/LaunchAgents/io.github.agentplot.boomdrive.plist"
  run not-setups --uninstall --yes
  agents_dir=$home/Library/LaunchAgents
  if [ "$code" -eq 0 ] && ! grep -q '^launchctl bootout ' "$log" &&
    [ -f "$agents_dir/org.example.other.plist" ] && [ -L "$agents_dir/io.github.agentplot.boomdrive.plist" ]; then
    pass "$shell: an agent that setup did not load, and setup's plist as a link, are not booted out and stay"
  else
    fail "$shell: an agent that setup did not load exits $code, is booted out, or does not stay: $said
$(cat "$log")"
  fi

  # Scenario: A boot-out that fails.
  loaded=io.github.agentplot.boomdrive
  bootout_exit=1
  plists bootout-fails io.github.agentplot.boomdrive
  run bootout-fails --uninstall --yes
  if [ "$code" -eq 1 ] && [ -f "$home/Library/LaunchAgents/io.github.agentplot.boomdrive.plist" ] &&
    ! grep -q 'profile remove' "$log"; then
    pass "$shell: a boot-out that fails exits 1, keeps the plist and runs no nix profile remove"
  else
    fail "$shell: a boot-out that fails exits $code, removes the plist or runs nix profile remove: $said
$(cat "$log")"
  fi
  bootout_exit=''

  # Scenario: Taken out. The home holds each tool's data and settings, a
  # repository and another agent beside setup's two plists.
  loaded=$labels
  # shellcheck disable=SC2086 # $labels is a list of labels.
  plists taken-out org.example.other $labels
  taken=$scratch/$shell/taken-out/home
  mkdir -p "$taken/.config/boomdrive" "$taken/.local/share/flume" "$taken/Code/app/.git"
  echo 'poll_interval = "1m"' >"$taken/.config/boomdrive/config.toml"
  echo '{}' >"$taken/.local/share/flume/store.json"
  echo 'ref: refs/heads/main' >"$taken/Code/app/.git/HEAD"
  before=$(cd "$taken" && find . ! -type d | grep -v '/io\.github\.agentplot\.[a-z]*\.plist$' | sort)
  run taken-out --uninstall --yes
  after=$(cd "$taken" && find . ! -type d | sort)
  lost=$(printf '%s\n' "$before" | while read -r kept; do
    printf '%s\n' "$after" | grep -qxF -- "$kept" || echo "$kept"
  done)
  if [ "$code" -eq 0 ] && [ -z "$lost" ] && ! grep -Eq '^(sudo|curl) ' "$log" &&
    [ ! -e "$taken/Library/LaunchAgents/io.github.agentplot.boomdrive.plist" ] &&
    [ ! -e "$taken/Library/LaunchAgents/io.github.agentplot.sluice.plist" ]; then
    case $said in
    *"kept Nix, the cache's lines"*"each tool's data and settings"*"repositories"*) pass "$shell: taken out, every file of the home but setup's two plists stays, with no sudo and no curl, and the uninstall says what it kept" ;;
    *) fail "$shell: taken out, the uninstall does not say what it kept: $said" ;;
    esac
  else
    fail "$shell: taken out exits $code, runs sudo or curl, or removes more than setup's two plists:$lost
$said"
  fi
  loaded='' revision=''
done

exit "$status"
