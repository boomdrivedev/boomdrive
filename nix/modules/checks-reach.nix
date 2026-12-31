# What the Boomdrive module gives sluice's own module of the other tools'
# folders and sockets: `services.sluice.settings.credentials.deny`, which
# sluice adds to its own list of what no check reaches
# (a-check-never-reaches-a-credential-of-its-host). sluice names no tool, so
# the host's settings do, and the set knows them
# (the-module-gives-each-tool-the-settings-the-set-knows). The list is each
# folder of ../tool-folders.nix, whatever the tools' switches say, since a
# folder can stand from before its tool was turned off, and with it each key
# that the host's own settings of a tool name by its path: millpond's
# `secrets` folder, and timber's signing key and credentials.
#
# It is given wherever sluice's module is on, with the set's switch or
# without, at the module's normal priority, so a host's own `deny` adds to it
# and only a `lib.mkForce` takes from it. sluice's module writes the file
# (each-tools-module-writes-its-own-file-from-one-option-per-key).
#
# sluice refuses a file that holds a key it does not know, whole. So the list
# is given only where the sluice module at the set's pin declares the key,
# and it comes on by itself with the first pin that does.
#
# Flume's socket lies in a folder that the user's id names. The id is the
# host's `users.users.<name>.uid`; where the host declares none, it is the
# first that the system gives a person, 501 on macOS and 1000 on Linux, and a
# warning says how to name it.
{ platform }:
{
  config,
  lib,
  options,
  ...
}:
let
  darwin = platform == "darwin";
  cfg = config.services;
  user = if darwin then config.system.primaryUser else cfg.sluice.user;

  # nix-darwin gives `uid` no default, so reading one not given throws.
  read = builtins.tryEval (config.users.users.${toString user}.uid or null);
  declared = if read.success then read.value else null;
  first = if darwin then 501 else 1000;

  tools = import ../tool-folders.nix {
    inherit platform;
    uid = if declared == null then first else declared;
  };

  settingsOf = option: option.type.getSubOptions [ ];
  settings = settingsOf options.services.sluice.settings;
  known = settings ? credentials && settingsOf settings.credentials ? deny;

  # The keys that the host's own settings name. A path that is neither
  # absolute nor under `~/` is its own tool's to refuse, and sluice refuses
  # it too.
  timber = cfg.timber.settings;
  given =
    lib.filter (path: builtins.isString path && (lib.hasPrefix "/" path || lib.hasPrefix "~/" path))
      (
        [
          (cfg.boomdrive.millpond.settings.secrets or null)
          (timber.signing.key or null)
        ]
        ++ (
          let
            credentials = timber.credentials or null;
          in
          if builtins.isAttrs credentials then builtins.attrValues credentials else [ ]
        )
      );
in
{
  config = lib.mkIf (cfg.sluice.enable && known) {
    services.sluice.settings.credentials.deny = lib.unique (
      lib.concatMap (tool: tool.folders) (builtins.attrValues tools) ++ given
    );
    warnings = lib.optional (declared == null) ''
      users.users.${toString user}.uid is not set, so the set names Flume's socket to sluice by the id ${toString first}, the first that the system gives a person: set users.users.${toString user}.uid to what `id -u ${toString user}` prints, so that no check reaches the socket of another id.
    '';
  };
}
