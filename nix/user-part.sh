# shellcheck shell=sh disable=SC2154
# The program `switch` of a user's part of the set (user-part.nix), which
# gives it `user`, `home`, `profile` and `etc`, the system's /etc, above
# these lines:
#
#   switch           puts the path it lies in in place
#   switch --check   says what that would change, and changes nothing
#
# It runs as the user alone, with no root. It makes the path the current
# generation of the user's profile, links the path's units into the user's
# own folder of units by way of the profile, has sd-switch end, restart and
# start what differs from the path before, then runs the module's
# activation. A generation that holds the path already is switched to and
# not made again, so the program of an earlier generation is the way back.
# It says each change in a line. Run again, it starts a unit that is down
# and changes nothing else. It reads and writes no data of a tool's.
#
# A switch that was cut short left `<profile>.before`, the path that the
# units still run from, so the next one compares with that path.
set -eu

case ${1:-} in
'') check= ;;
--check) check=yes ;;
*)
  echo "usage: switch [--check]" >&2
  exit 2
  ;;
esac

refuse() {
  echo "boomdrive: $1" >&2
  exit 1
}

# Says the change `$1`, and is true where it is to be made.
change() {
  echo "boomdrive: ${check:+would }$1"
  [ -z "$check" ]
}

self=$(dirname "$(readlink -f "$0")")
before=$profile.before
folder=${XDG_CONFIG_HOME:-$HOME/.config}/systemd/user
failed=0

[ "$(id -un)" = "$user" ] ||
  refuse "this is the part of the set of $user, and you are $(id -un): changed nothing"
[ "$HOME" = "$home" ] ||
  refuse "this part of the set is made for the home $home, and yours is $HOME: changed nothing"

# A user who has the set's NixOS module too would have two of each service
# and two writers of each file.
activation=$(sed -n 's/^ExecStart=\([^ ]*\).*/\1/p' "$etc/systemd/user/nixos-activation.service" 2>/dev/null) || activation=
if [ -n "$activation" ] &&
  grep -qF "\"\$(id -un)\" = $user ]" "$activation" && grep -q 'activate\.sh' "$activation"; then
  refuse "this machine's own configuration sets up the set for $user, by its NixOS module: take services.boomdrive, services.flume, services.sluice and services.timber out of it first, or keep the module and not this part: changed nothing"
fi

# Every unit and every link of who wants it, by its path in the folder.
units=$(cd "$self/systemd/user" && find . -mindepth 1 ! -type d | sed 's|^\./||' | sort)
for unit in $units; do
  path=$folder/$unit
  if [ -e "$path" ] || [ -L "$path" ]; then
    case $(readlink "$path") in
    "$profile"/*) ;;
    *) refuse "$path is there and is not this part's: move it aside first: changed nothing" ;;
    esac
  fi
done

XDG_RUNTIME_DIR=${XDG_RUNTIME_DIR:-/run/user/$(id -u)}
DBUS_SESSION_BUS_ADDRESS=${DBUS_SESSION_BUS_ADDRESS:-unix:path=$XDG_RUNTIME_DIR/bus}
export XDG_RUNTIME_DIR DBUS_SESSION_BUS_ADDRESS
systemctl --user show-environment >/dev/null 2>&1 ||
  refuse "no systemd manager of $user answers, which runs the services: sign in, or have the machine's owner run \`loginctl enable-linger $user\`: changed nothing"
[ -e "/var/lib/systemd/linger/$user" ] ||
  echo "boomdrive: $user does not linger, so the services end at the last sign-out: the machine's owner turns it on, by \`loginctl enable-linger $user\`"

if [ -z "$check" ]; then
  mkdir -p "$(dirname "$profile")" "$folder"
  exec 9>"$profile.lock"
  flock -n 9 || refuse "another switch of $user runs: changed nothing"
fi

# The path that the units run from: none at the first switch.
if [ -L "$before" ]; then
  old=$(readlink "$before")
elif [ -e "$profile" ]; then
  old=$(readlink -f "$profile")
else
  old=/var/empty
fi

# The profile.
if [ "$(readlink -f "$profile")" = "$self" ]; then
  echo "boomdrive: $self is in place already"
elif change "make $self the current generation of $profile"; then
  ln -sfn "$old" "$before"
  generation=
  for link in "$profile"-*-link; do
    if [ "$(readlink -f "$link")" = "$self" ]; then
      generation=${link#"$profile-"}
      generation=${generation%-link}
    fi
  done
  if [ -n "$generation" ]; then
    nix-env --profile "$profile" --switch-generation "$generation" 9>&-
  else
    nix-env --profile "$profile" --set "$self" 9>&-
  fi
fi

# The units: each by way of the profile, so a link holds from one version
# to the next, and only a unit that comes or goes changes one.
for unit in $units; do
  if [ ! -L "$folder/$unit" ] && change "link $folder/$unit"; then
    mkdir -p "$(dirname "$folder/$unit")"
    ln -s "$profile/systemd/user/$unit" "$folder/$unit"
  fi
done
for path in "$folder"/* "$folder"/*.wants/*; do
  case $(readlink "$path") in
  "$profile"/*)
    if [ ! -e "$self/systemd/user/${path#"$folder/"}" ] && change "remove $path"; then
      rm "$path"
    fi
    ;;
  esac
done

# The services. sd-switch names those that it ends, restarts and starts.
if [ -n "$check" ]; then
  sd-switch --dry-run --old-units "$old/systemd/user" --new-units "$self/systemd/user" |
    sed 's/^/boomdrive: would change the services: /'
  if [ "$(readlink -f "$old/activate")" != "$(readlink -f "$self/activate")" ]; then
    change "run the activation $self/activate, which differs from the one before" || true
  fi
else
  sd-switch --timeout 180000 --old-units "$old/systemd/user" --new-units "$self/systemd/user" 9>&- ||
    refuse "the services did not all change, for the reason above: run $self/switch again once it is mended"
  rm -f "$before"
  "$self/activate" 9>&- || {
    echo "boomdrive: a step of the activation failed, for the reason above" >&2
    failed=1
  }
fi

# The login line, written only where the user's shell reads no file of
# their own yet.
line="[ ! -e $profile/etc/profile.d/boomdrive.sh ] || . $profile/etc/profile.d/boomdrive.sh"
shell=$(getent passwd "$user" | cut -d: -f7)
case ${shell##*/} in
zsh) startup=$HOME/.zprofile ;;
bash)
  startup=$HOME/.profile
  for each in "$HOME/.bash_login" "$HOME/.bash_profile"; do
    if [ -e "$each" ]; then startup=$each; fi
  done
  ;;
*) startup=$HOME/.profile ;;
esac
if [ ! -e "$startup" ] && [ ! -L "$startup" ]; then
  if change "write $startup, by which a login finds the set"; then
    printf '%s\n' "$line" >"$startup"
  fi
elif ! grep -qsF "$profile/etc/profile.d/boomdrive.sh" "$startup"; then
  echo "boomdrive: a login does not find the set until $startup holds this line: $line"
fi

[ -z "$check" ] || exit 0
for unit in "$self"/systemd/user/*.service; do
  unit=${unit##*/}
  if systemctl --user --quiet is-failed "$unit"; then
    echo "boomdrive: $unit failed: see \`journalctl --user --unit $unit\`" >&2
    failed=1
  fi
done
exit "$failed"
