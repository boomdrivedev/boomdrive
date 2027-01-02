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
# A switch that ends short leaves `<profile>.unfinished`, each path that a
# service may still run from, one a line, so the next one, of whichever
# path, compares with each and finishes it. It waits for no other switch,
# and for nix-env, which waits for the profile's lock, two minutes.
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
unfinished=$profile.unfinished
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
# By its answer alone: systemctl's status is no zero for a manager that is
# degraded too, and its messages are left where they go, since a systemctl
# with both of its outputs closed off was seen to end by a broken pipe.
# sd-switch changes nothing, and says nothing, where a manager stops or is
# in maintenance.
state=$(systemctl --user is-system-running) || true
case $state in
initializing | starting | running | degraded) ;;
maintenance | stopping)
  refuse "the systemd manager of $user says that it is $state, and it starts no service so: run this again once it runs: changed nothing"
  ;;
*)
  refuse "no systemd manager of $user answers, which runs the services: sign in, or have the machine's owner run \`loginctl enable-linger $user\`: changed nothing"
  ;;
esac
[ -e "/var/lib/systemd/linger/$user" ] ||
  echo "boomdrive: $user does not linger, so the services end at the last sign-out: the machine's owner turns it on, by \`loginctl enable-linger $user\`"

if [ -z "$check" ]; then
  mkdir -p "$(dirname "$profile")" "$folder"
  # Not `<profile>.lock`, which is nix-env's own.
  exec 9>"$profile.switch-lock"
  flock -n 9 || refuse "another switch of $user runs: changed nothing"
fi

# Each path that a service may run from: the profile's, and those of each
# switch that ended short. `<profile>.before` is an earlier version's record
# of one.
olds=$(
  {
    [ ! -L "$profile.before" ] || readlink "$profile.before"
    [ ! -e "$unfinished" ] || cat "$unfinished"
    [ ! -e "$profile" ] || readlink -f "$profile"
  } | awk 'NF && !seen[$0]++'
)

# Runs nix-env on the profile, which waits for the profile's lock for ever.
generations() {
  ended=0
  timeout -k 10 120 nix-env --profile "$profile" "$@" 9>&- || ended=$?
  case $ended in
  0) ;;
  124 | 137)
    refuse "nix-env did not end in two minutes, since another program of nix's holds $profile.lock or the store: the services go on as they were: run $self/switch again once that one has ended"
    ;;
  *)
    refuse "nix-env did not change $profile, for the reason above: the services go on as they were: run $self/switch again once it is mended"
    ;;
  esac
}

# The profile.
if [ "$(readlink -f "$profile")" = "$self" ]; then
  echo "boomdrive: $self is in place already"
elif change "make $self the current generation of $profile"; then
  printf '%s\n' "${olds:-$self/empty}" >"$unfinished.new"
  mv "$unfinished.new" "$unfinished"
  generation=
  for link in "$profile"-*-link; do
    if [ "$(readlink -f "$link")" = "$self" ]; then
      generation=${link#"$profile-"}
      generation=${generation%-link}
    fi
  done
  if [ -n "$generation" ]; then
    generations --switch-generation "$generation"
  else
    generations --set "$self"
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
# It refuses a folder that is not there, so the first switch, and a path
# that is gone from the store, compare with this path's own empty one.
for old in ${olds:-"$self/empty"}; do
  [ -d "$old/systemd/user" ] || old=$self/empty
  if [ -n "$check" ]; then
    said=$(sd-switch --dry-run --old-units "$old/systemd/user" --new-units "$self/systemd/user") ||
      refuse "sd-switch does not say what would change, for the reason above: changed nothing"
    printf '%s\n' "$said" | sed '/^$/d; s/^/boomdrive: would change the services: /'
  else
    sd-switch --timeout 180000 --old-units "$old/systemd/user" --new-units "$self/systemd/user" 9>&- ||
      refuse "the services did not all change, for the reason above: run $self/switch again once it is mended"
  fi
done
if [ -n "$check" ]; then
  if [ -e "$unfinished" ] || [ "$(readlink -f "$profile/activate")" != "$(readlink -f "$self/activate")" ]; then
    change "run the activation $self/activate" || true
  fi
else
  rm -f "$unfinished" "$profile.before"
  "$self/activate" 9>&- || {
    echo "boomdrive: a step of the activation failed, for the reason above" >&2
    failed=1
  }
fi

# The login line, for zsh and for bash, whichever is the user's, since each
# reads files of its own: in the file that a login of the shell reads, only
# where there is none yet. bash reads the first alone of ~/.bash_profile,
# ~/.bash_login and ~/.profile, and sh the last.
line="[ ! -e $profile/etc/profile.d/boomdrive.sh ] || . $profile/etc/profile.d/boomdrive.sh"
bash=$HOME/.profile
for each in "$HOME/.bash_login" "$HOME/.bash_profile"; do
  if [ -e "$each" ]; then bash=$each; fi
done
for startup in "$HOME/.zprofile" "$bash"; do
  shell=bash
  [ "$startup" = "$bash" ] || shell=zsh
  if [ ! -e "$startup" ] && [ ! -L "$startup" ]; then
    if change "write $startup, by which a login of $shell finds the set"; then
      printf '%s\n' "$line" >"$startup"
    fi
  elif ! grep -qsF "$profile/etc/profile.d/boomdrive.sh" "$startup"; then
    echo "boomdrive: a login of $shell does not find the set until $startup holds this line: $line"
  fi
done

[ -z "$check" ] || exit 0
for unit in "$self"/systemd/user/*.service; do
  unit=${unit##*/}
  if [ "$(systemctl --user is-failed "$unit")" = failed ]; then
    echo "boomdrive: $unit failed: see \`journalctl --user --unit $unit\`" >&2
    failed=1
  fi
done
exit "$failed"
