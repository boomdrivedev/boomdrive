#!/bin/sh
# examples:typecheck: the family's example and its test are scripts that
# macOS's /bin/sh reads (the-gate-reads-each-mac-script-with-macos-bin-sh):
# a person on a Mac runs `sh examples/claim-to-main.sh` by /bin/sh, and
# examples:test runs under the shell's sh. The shell is devenv.nix's bash
# 3.2.57, the version macOS's /bin/sh is, given by BOOMDRIVE_MAC_SH and the
# same on every host that runs the gate (tools-at-their-pinned-versions).
# It reads each script in POSIX mode, as /bin/sh does, with `-n`, running
# none, and once for each, since `-n` reads only the first file it is
# given. Each failure is one line, examples: mac-sh: <script>: <what>.
set -eu

if [ -z "${BOOMDRIVE_MAC_SH:-}" ]; then
  echo "examples: mac-sh: BOOMDRIVE_MAC_SH is not set: the devenv shell sets it" >&2
  exit 1
fi

failed=0
for script in examples/claim-to-main.sh examples/check-claim-to-main.sh; do
  if [ ! -f "$script" ]; then
    echo "examples: mac-sh: $script: no such script"
    failed=1
  elif ! words=$("$BOOMDRIVE_MAC_SH" --posix -n "$script" 2>&1); then
    words=$(printf '%s\n' "$words" | tr '\n' ' ')
    echo "examples: mac-sh: $script: macOS's /bin/sh cannot read it: ${words% }"
    failed=1
  fi
done
[ "$failed" = 0 ] || exit 1
echo "examples: mac-sh: macOS's /bin/sh reads the example and its test"
