# shellcheck shell=sh disable=SC2154
# The host's check caches in every login of the set's user (design
# Decision 4 of the change
# an-agents-checks-share-the-hosts-caches-with-the-merge-queue;
# a-places-checks-share-the-hosts-caches-with-the-merge-queue): caches.nix
# puts these lines in `environment.extraInit`, after four variables of its
# own, so every login shell runs them, the one Flume reads each agent's
# environment from among them. The four are the set's user's home, rustc's
# wrapper, the compiler cache and the places' socket. The wrapper runs the
# package's sccache while it holds the places' lock shared, so the places'
# server's refresh waits for each compile through it (Decision 2 of the
# change the-places-cache-server-sees-the-queues-writes). For a shell of
# the set's user, the lines turn moon's shared worktree cache on in moon's
# `read` mode, and, where the places' server answers on its socket, make
# rustc's wrapper that wrapper, sccache through that server, which only
# reads the compiler cache. So a check run in a place outside sluice takes
# each result the merge queue made, and writes neither cache. A shell
# started while the places' server is down compiles with rustc alone, and
# a client that starts a server after the job died starts one that only
# reads. A shell of another HOME keeps its environment. sluice's own
# entries set each of these variables again for its runs. The lines unset
# the four at their end.
if [ "${HOME-}" = "$boomdrive_caches_home" ]; then
  MOON_CACHE_SHARED_WORKTREE_CACHE=true
  MOON_CACHE="read"
  export MOON_CACHE_SHARED_WORKTREE_CACHE MOON_CACHE
  if [ -S "$boomdrive_caches_socket" ]; then
    RUSTC_WRAPPER=$boomdrive_caches_wrapper
    SCCACHE_DIR=$boomdrive_caches_dir
    SCCACHE_SERVER_UDS=$boomdrive_caches_socket
    SCCACHE_LOCAL_RW_MODE=READ_ONLY
    export RUSTC_WRAPPER SCCACHE_DIR SCCACHE_SERVER_UDS SCCACHE_LOCAL_RW_MODE
  fi
fi
unset boomdrive_caches_home boomdrive_caches_wrapper boomdrive_caches_dir boomdrive_caches_socket
