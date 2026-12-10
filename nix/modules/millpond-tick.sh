#!/bin/sh
# millpond's tick of each drive services.boomdrive.millpond.drives names,
# which the service manager runs every minute as the set's user, by
# /bin/sh, in the job millpond.nix declares
# (the-service-manager-ticks-millpond):
#
#   millpond-tick.sh <millpond> <drive>...
#
# For each drive, in order, it runs `<millpond> tick --drive <drive>`,
# with standard input from /dev/null, and reads nothing of its answer but
# its exit. A tick that exits other than 0 is said in one line naming the
# drive and millpond's words, its standard error, or its exit where it
# said nothing, and stops no tick after it. It says nothing where every
# tick held, and exits 0.
set -u

if [ $# -lt 1 ]; then
  echo "usage: millpond-tick.sh <millpond> <drive>..." >&2
  exit 2
fi
millpond=$1
shift

for drive in "$@"; do
  if words=$("$millpond" tick --drive "$drive" </dev/null 2>&1 >/dev/null); then
    continue
  else
    status=$?
  fi
  words=$(printf '%s\n' "$words" | tr '\n' ' ')
  words=${words% }
  if [ -z "$words" ]; then
    words="it exited $status"
  fi
  echo "boomdrive: millpond did not tick the drive $drive: $words" >&2
done
exit 0
