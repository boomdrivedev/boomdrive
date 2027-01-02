#!/bin/sh
# The cases of a user's part's `switch`, nix/user-part.sh, which
# nix/check.sh test runs beside the evaluated ones: each runs it by sh in a
# scratch folder that holds a home, an /etc and two paths, `one` and `two`,
# with stand-ins for what only a Linux machine has: nix-env, which keeps the
# generations as nix does, and sd-switch, systemctl, flock and getent, which
# record each call. nix/user-part-boot.nix runs the real ones in a guest.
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

# A path `$1` of a part, with the units after it, each a service that
# default.target wants.
part() {
  path=$dir/$1
  shift
  mkdir -p "$path/systemd/user/default.target.wants"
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
  standIn sd-switch </dev/null
  standIn flock </dev/null
  standIn getent <<'STUB'
echo "someone:x:1:1::/:/bin/bash"
STUB
  # No unit has failed, and a manager answers.
  standIn systemctl <<'STUB'
case $* in *is-failed*) exit 1 ;; esac
STUB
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
  "sd-switch --dry-run --old-units /var/empty/systemd/user --new-units $dir/one/systemd/user"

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
expect "it left $profile.before" [ ! -L "$profile.before" ]
expect "the login file does not name the profile" \
  grep -qF "$profile/etc/profile.d/boomdrive.sh" "$dir/home/.profile"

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
standIn sd-switch <<'STUB'
exit 1
STUB
run "$dir/two"
expect "it exits $status where sd-switch fails" [ "$status" -eq 1 ]
expect "it ran the activation" none called "activate two"
standIn sd-switch </dev/null
run "$dir/two"
expect "it exits $status, saying $said" [ "$status" -eq 0 ]
expect "it does not compare with the version that the units run from" called \
  "sd-switch --timeout 180000 --old-units $dir/one/systemd/user --new-units $dir/two/systemd/user"
expect "it left $profile.before" [ ! -L "$profile.before" ]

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

named="A user's part and a login file of the user's own"
fresh
echo "# mine" >"$dir/home/.bash_profile"
run "$dir/one"
expect "it exits $status, saying $said" [ "$status" -eq 0 ]
expect "it says $said" says "until $dir/home/.bash_profile holds this line"
expect "it changed the file" [ "$(cat "$dir/home/.bash_profile")" = "# mine" ]
expect "it wrote .profile" [ ! -e "$dir/home/.profile" ]

named="A user's part whose service failed"
fresh
standIn systemctl </dev/null
run "$dir/one"
expect "it exits $status where a service failed" [ "$status" -eq 1 ]
expect "it says $said" says "a.service failed"
