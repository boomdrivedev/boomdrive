# The folders and sockets in which each tool of the set keeps its stores, its
# keys and the sockets on which it takes commands, for the user whose id is
# `uid` on `platform`, "darwin" or "linux", by the names of
# tool-requirements.nix. modules/checks-reach.nix names them to sluice, which
# keeps every check from them
# (a-check-never-reaches-a-credential-of-its-host).
#
# An entry holds `folders`, each absolute or under `~/`, a folder and not a
# socket's own path, since on Linux sluice keeps an open run from a socket
# that is bound again only by its folder; `source`, for a tool whose source
# the flake has, the files of that source that say so and the words by which
# they do; and `open`, each folder of the tool's that is not named, with
# why. nix/tests/checks-reach.nix fails a tool of the set with no entry, an
# entry that names no folder and says no reason, and a pin whose source no
# longer says an entry's words. So the change that moves a tool's pin moves
# its entry, and a tool joins the set with one.
#
# A folder that only a later or an earlier version of a tool keeps is named
# too, since it can stand from before, and one that is not there keeps a check
# from nothing. No tool's settings are named where they hold no key.
#
# This is the one list, for a host that the modules set up and for one that
# install.sh does. install.sh writes no file of sluice's, since a tool's file
# is written by its own tool
# (a-tools-file-is-written-only-by-its-own-module-by-hand-or-by-a-local-layer):
# a command of sluice's own is to keep the list there, given from this file,
# and sluice has none yet. So `uid` and `platform` are arguments, and nothing
# here reads a module's configuration.
{ platform, uid }:
let
  darwin = platform == "darwin";
in
{
  boom = {
    folders = [
      "~/.local/share/boom"
      "~/.local/state/boom"
    ];
    source = {
      "crates/boom/src/host.rs" = [ ''SOCKET: &str = "host.sock"'' ];
      "crates/boom/src/hook.rs" = [ "~/.local/state/boom/sessions" ];
      "crates/boom/src/store.rs" = [ ".local/share/boom" ];
    };
  };

  flume = {
    folders = [
      "~/.local/state/flume"
      "/tmp/flume-${toString uid}"
    ];
    source = {
      "crates/flume/src/host/config.rs" = [
        ''xdg("XDG_STATE_HOME", ".local/state").map(|dir| dir.join("flume"))''
      ];
      "crates/flume/src/served.rs" = [ ''tmp.join(format!("flume-{}"'' ];
    };
    open = {
      "~/.local/share/flume" =
        "it holds the places, whose checks read and write their own checkouts there, and the kinds";
      "~/.cache/flume" = "it holds only what Flume can make again";
      "~/.config/flume" =
        "it holds settings and names, and no key: the host's key is in the system's key store, which sluice's own list names";
    };
  };

  ghostty = {
    folders = [ ];
    open."~/.config/ghostty" = "it holds settings alone: Ghostty keeps no store, no key and no socket";
  };

  headwater = {
    folders = [
      "~/.local/share/headwater"
      "~/.local/state/headwater"
    ];
    source = {
      "crates/headwater-store/src/drive_store.rs" = [ "~/.local/state/headwater" ];
      "crates/headwater-store/src/notes_folder.rs" = [ "~/.local/share/headwater" ];
    };
  };

  # herdr's sockets lie in its configuration's folder, each session's in one
  # of its own.
  herdr = {
    folders = [
      "~/.config/herdr"
      "~/.local/state/herdr"
    ];
    source = {
      "src/config/io.rs" = [
        ".config/{}"
        ".local/state/{}"
      ];
      "src/session.rs" = [ ''join("herdr.sock")'' ];
    };
  };

  millpond = {
    folders = [
      "~/.local/share/millpond"
      "~/.local/state/millpond"
    ];
    source = {
      "crates/millpond/src/host/mod.rs" = [ "$XDG_DATA_HOME/millpond" ];
      "crates/millpond/src/store/open.rs" = [ "~/.local/state/millpond" ];
    };
  };

  # Rex is a finished program, whose source the flake does not have. On Linux
  # its server is the user's own, or the system's.
  rex = {
    folders =
      if darwin then
        [ "~/Library/Application Support/rex" ]
      else
        [
          "~/.local/state/rex"
          "/run/user/${toString uid}/rex"
          "/run/rex"
          "/var/lib/rex"
        ];
    open."~/.config/rex" = "it holds settings alone";
  };

  rollway = {
    folders = [
      "~/.local/share/rollway"
      "~/.local/state/rollway"
    ];
    source."crates/rollway/src/store/drive_store.rs" = [ "~/.local/state/rollway" ];
    open."~/.config/rollway" = "it holds settings alone, which name a key by its path";
  };

  secretspec = {
    folders = [ ];
    open."~/.config/secretspec" =
      "it names a provider and holds no secret: each key is in the provider's own store, and sluice's own list names the system's key store and each password manager's";
  };

  sluice = {
    folders = [ ];
    open."~/.local/state/sluice" =
      "sluice keeps every check from its own keys and its own socket by its own list, and each check runs in a checkout there";
  };

  # `signing` is the key that timber's own example of its file names.
  timber = {
    folders = [
      "~/.config/timber/signing"
      "~/.local/share/timber/host"
      "~/.local/state/timber"
    ];
    source = {
      "crates/timber/src/bindings/mod.rs" = [ "~/.config/timber/signing" ];
      "crates/timber/src/commands/serve/host.rs" = [ "~/.local/state/timber" ];
      "crates/timber/src/profiles/signer/mod.rs" = [ "timber/host/signing.key" ];
    };
    open."~/.local/share/timber/layout" =
      "it holds published files, which a check may install, and each is judged by its signature";
  };

  worktrunk = {
    folders = [ ];
    open."~/.config/worktrunk" =
      "it holds settings and approvals alone: worktrunk keeps no store, no key and no socket";
  };
}
