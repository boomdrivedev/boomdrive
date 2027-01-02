#!/bin/sh
# The cases of a user's part's `switch`, nix/user-part.sh, which
# nix/check.sh test runs beside the evaluated ones: each runs it by sh in a
# scratch folder that holds a home, an /etc and two paths, `one` and `two`,
# with stand-ins for what only a Linux machine has: nix-env, which keeps the
# generations as nix does and waits for the lock nix waits for, sd-switch,
# which refuses a folder that is not there, systemctl, flock and timeout.
# Each records its call. nix/user-part-boot.nix runs the real ones in a
# guest.
# It prints each failure as one line, nix: <case>: <what>, and nothing where
# every case holds.
set -eu

lines=$(cd "$(dirname "$0")/.." && pwd)/user-part.sh
scratch=$(cd "$(mktemp -d)" && pwd -P)
trap 'rm -rf "$scratch"' EXIT
cases=0

# A stand-in `$1`, which records its call and then runs the lines it reads.
standIn() {
  {
    echo '#!/bin/sh'
    echo "echo \"$1 \$*\" >>'$dir/calls'"
    cat
  } >"$dir/bin/$1"
  chmod +x "$dir/bin/$1"
}

# An sd-switch that changes every service.
switches() {
  standIn sd-switch <<'STUB'
while [ $# -gt 0 ]; do
  case $1 in
  --old-units | --new-units)
    [ -d "$2" ] || {
      echo "$2 is not a directory" >&2
      exit 1
    }
    ;;
  esac
  shift
done
STUB
}

# A manager that says `$1` of itself and `$2` of each unit, with systemctl's
# own status: zero for `running` alone, and for a unit that failed. With
# both outputs closed off it ends by a broken pipe, as the real one was
# seen to.
answers() {
  standIn systemctl <<STUB
case \$* in
*is-system-running*) echo "$1"; [ "$1" = running ] ;;
*is-failed*) echo "$2"; [ "$2" = failed ] ;;
*) exit 141 ;;
esac
STUB
}

# A path `$1` of a part, with the units after it, each a service that
# default.target wants.
part() {
  path=$dir/$1
  shift
  mkdir -p "$path/systemd/user/default.target.wants" "$path/empty/systemd/user"
  for unit in "$@"; do
    echo "[Service]" >"$path/systemd/user/$unit"
    ln -s "../$unit" "$path/systemd/user/default.target.wants/$unit"
  done
  printf '#!/bin/sh\necho "activate %s" >>"%s/calls"\n' "${path##*/}" "$dir" >"$path/activate"
  {
    echo '#!/bin/sh'
    echo "user=$(id -un) home='$dir/home' profile='$profile' etc='$dir/etc'"
    echo "PATH='$dir/bin':\$PATH"
    cat "$lines"
  } >"$path/switch"
  chmod +x "$path/activate" "$path/switch"
}

# A case's folder.
fresh() {
  cases=$((cases + 1))
  dir=$scratch/$cases
  profile=$dir/home/.local/state/nix/profiles/boomdrive
  folder=$dir/home/.config/systemd/user
  mkdir -p "$dir/bin" "$dir/etc/systemd/user" "$dir/home"
  : >"$dir/calls"
  standIn nix-env <<'STUB'
profile=$2
if [ -e "$profile.lock" ]; then
  echo "waiting for lock on profile" >&2
  exit 124
fi
case $3 in
--set)
  n=1
  while [ -L "$profile-$n-link" ]; do n=$((n + 1)); done
  ln -s "$4" "$profile-$n-link"
  ;;
--switch-generation) n=$4 ;;
esac
ln -sfn "${profile##*/}-$n-link" "$profile"
STUB
  switches
  standIn flock </dev/null
  standIn timeout <<'STUB'
shift 3
"$@"
STUB
  answers running active
  part one a.service b.service
  part two b.service c.service
}

# The `switch` of the path `$1` with the rest: its status and its words.
run() {
  : >"$dir/calls"
  switch=$1/switch
  shift
  status=0
  said=$(env -u XDG_CONFIG_HOME HOME="$dir/home" sh "$switch" "$@" 2>&1 </dev/null) || status=$?
}

# A failure of the case `$named`, saying `$1`, where the test after it fails.
expect() {
  what=$1
  shift
  if ! "$@"; then
    echo "nix: $named: $what"
  fi
}

says() {
  printf '%s\n' "$said" | grep -qF "$1"
}

called() {
  grep -qxF "$1" "$dir/calls"
}

# Everything under the home, each link with what it names.
home() {
  (cd "$dir/home" && find . | sort | while IFS= read -r each; do
    echo "$each $(readlink "$each" || true)"
  done)
}

none() {
  ! "$@"
}

# The sd-switch that compares the path `$1` with the path `$2`.
compared() {
  called "sd-switch --timeout 180000 --old-units $1/systemd/user --new-units $2/systemd/user"
}

named="A user's part's check changes nothing"
fresh
was=$(home)
run "$dir/one" --check
expect "it exits $status, saying $said" [ "$status" -eq 0 ]
expect "it says $said" says "would make $dir/one the current generation"
expect "it changed the home" [ "$(home)" = "$was" ]
expect "it ran nix-env" none grep -q '^nix-env' "$dir/calls"
expect "it ran the activation" none grep -q '^activate' "$dir/calls"
expect "it ran sd-switch as $(grep '^sd-switch' "$dir/calls")" called \
  "sd-switch --dry-run --old-units $dir/one/empty/systemd/user --new-units $dir/one/systemd/user"

named="A user's part put in place"
fresh
run "$dir/one"
expect "it exits $status, saying $said" [ "$status" -eq 0 ]
expect "the profile is $(readlink -f "$profile")" [ "$(readlink -f "$profile")" = "$dir/one" ]
for unit in a.service default.target.wants/b.service; do
  expect "$unit links $(readlink "$folder/$unit")" \
    [ "$(readlink "$folder/$unit")" = "$profile/systemd/user/$unit" ]
done
expect "it did not run the activation" called "activate one"
expect "it did not compare with an empty folder" compared "$dir/one/empty" "$dir/one"
expect "it left $profile.unfinished" [ ! -e "$profile.unfinished" ]
for startup in .profile .zprofile; do
  expect "$startup does not name the profile" \
    grep -qF "$profile/etc/profile.d/boomdrive.sh" "$dir/home/$startup"
done

named="A user's part put in place twice"
was=$(home)
run "$dir/one"
expect "it exits $status, saying $said" [ "$status" -eq 0 ]
expect "it says $said" says "$dir/one is in place already"
expect "it changed the home" [ "$(home)" = "$was" ]
expect "it ran nix-env" none grep -q '^nix-env' "$dir/calls"
expect "it compared other units" called \
  "sd-switch --timeout 180000 --old-units $dir/one/systemd/user --new-units $dir/one/systemd/user"

named="A user's part's second version"
run "$dir/two"
expect "it exits $status, saying $said" [ "$status" -eq 0 ]
expect "it compared other units" called \
  "sd-switch --timeout 180000 --old-units $dir/one/systemd/user --new-units $dir/two/systemd/user"
expect "a.service is still linked" [ ! -L "$folder/a.service" ]
expect "a.service is still wanted" [ ! -L "$folder/default.target.wants/a.service" ]
expect "c.service is not linked" [ -e "$folder/c.service" ]

named="A user's part taken back"
run "$profile-1-link"
expect "it exits $status, saying $said" [ "$status" -eq 0 ]
expect "it did not switch to generation 1" called "nix-env --profile $profile --switch-generation 1"
expect "the profile is $(readlink -f "$profile")" [ "$(readlink -f "$profile")" = "$dir/one" ]
expect "a third generation is there" [ ! -L "$profile-3-link" ]
expect "the home is not as it was at the first version" \
  [ "$(home | grep -v 'boomdrive-2-link')" = "$was" ]

named="A user's part's switch cut short"
fresh
run "$dir/one"
cutShort() {
  standIn sd-switch <<'STUB'
exit 1
STUB
  run "$1"
  switches
}
cutShort "$dir/two"
expect "it exits $status where sd-switch fails" [ "$status" -eq 1 ]
expect "it ran the activation" none called "activate two"
run "$dir/two"
expect "it exits $status, saying $said" [ "$status" -eq 0 ]
expect "it does not compare with the version that the units run from" compared "$dir/one" "$dir/two"
expect "it left $profile.unfinished" [ ! -e "$profile.unfinished" ]

named="A user's part's switch cut short, and another path's after it"
part three c.service
cutShort "$dir/one"
cutShort "$dir/three"
run "$dir/two"
expect "it exits $status, saying $said" [ "$status" -eq 0 ]
for each in one two three; do
  expect "it does not compare with $each, which a service may run from" compared "$dir/$each" "$dir/two"
done
expect "it left $profile.unfinished" [ ! -e "$profile.unfinished" ]

# What an earlier version's first switch left: the profile and the links in
# place, no service started, and the record of a folder that is not there.
named="A user's part's first switch cut short by an earlier version"
fresh
run "$dir/one"
ln -s "$dir/gone" "$profile.before"
run "$dir/one"
expect "it exits $status, saying $said" [ "$status" -eq 0 ]
expect "it did not compare with an empty folder" compared "$dir/one/empty" "$dir/one"
expect "it left $profile.before" [ ! -L "$profile.before" ]

named="A user's part's switch while nix holds the profile"
fresh
run "$dir/one"
: >"$profile.lock"
run "$dir/two"
expect "it exits $status, not 1" [ "$status" -eq 1 ]
expect "it says $said" says "another program of nix's holds $profile.lock"
expect "it changed a service" none grep -q '^sd-switch' "$dir/calls"
rm "$profile.lock"
run "$dir/two"
expect "it exits $status, saying $said" [ "$status" -eq 0 ]
expect "it does not compare with the first version" compared "$dir/one" "$dir/two"

named="A user's part's switch beside another"
fresh
standIn flock <<'STUB'
exit 1
STUB
run "$dir/one"
expect "it exits $status, not 1" [ "$status" -eq 1 ]
expect "it says $said" says "another switch of"
expect "it ran nix-env" none grep -q '^nix-env' "$dir/calls"

# A refusal: `$said` holds `$1`, and nothing changed.
refused() {
  expect "it exits $status, not 1" [ "$status" -eq 1 ]
  expect "it says $said" says "$1"
  expect "it changed the home" [ "$(home)" = "$was" ]
  expect "it ran nix-env" none grep -q '^nix-env' "$dir/calls"
}

named="A user's part beside the module"
fresh
was=$(home)
cat >"$dir/etc/activation" <<ACTIVATION
if [ "\$(id -un)" = $(id -un) ]; then
  sh /nix/store/example-activate.sh link /nix/store/example-flume-config.toml || true
fi
ACTIVATION
echo "ExecStart=$dir/etc/activation " >"$dir/etc/systemd/user/nixos-activation.service"
run "$dir/one"
refused "by its NixOS module"

named="A user's part beside another user's module"
fresh
cat >"$dir/etc/activation" <<'ACTIVATION'
if [ "$(id -un)" = somebody-else ]; then
  sh /nix/store/example-activate.sh link /nix/store/example-flume-config.toml || true
fi
ACTIVATION
echo "ExecStart=$dir/etc/activation " >"$dir/etc/systemd/user/nixos-activation.service"
run "$dir/one"
expect "it exits $status, saying $said" [ "$status" -eq 0 ]

named="A user's part beside a unit of the user's own"
fresh
mkdir -p "$folder"
echo "[Service]" >"$folder/a.service"
was=$(home)
run "$dir/one"
refused "$folder/a.service is there and is not this part's"

named="A user's part with no manager"
fresh
was=$(home)
standIn systemctl <<'STUB'
exit 1
STUB
run "$dir/one"
refused "loginctl enable-linger"
answers offline inactive
run "$dir/one"
refused "loginctl enable-linger"

named="A user's part with a manager that stops"
answers stopping inactive
run "$dir/one"
refused "says that it is stopping"

named="A user's part with a manager that is not at rest"
for state in initializing starting degraded; do
  fresh
  answers "$state" inactive
  run "$dir/one"
  expect "it exits $status with $state, saying $said" [ "$status" -eq 0 ]
done

named="A user's part and a login file of the user's own"
fresh
echo "# mine" >"$dir/home/.bash_profile"
run "$dir/one"
expect "it exits $status, saying $said" [ "$status" -eq 0 ]
expect "it says $said" says "until $dir/home/.bash_profile holds this line"
expect "it changed the file" [ "$(cat "$dir/home/.bash_profile")" = "# mine" ]
expect "it wrote .profile" [ ! -e "$dir/home/.profile" ]
expect "it wrote no .zprofile" [ -e "$dir/home/.zprofile" ]

named="A user's part whose service failed"
fresh
answers degraded failed
run "$dir/one"
expect "it exits $status where a service failed" [ "$status" -eq 1 ]
expect "it says $said" says "a.service failed"
