# What the Boomdrive module gives Flume's own module of boom's drive
# variable. boom takes its drive from `--drive`, else `BOOM_DRIVE`, else
# `local` (boom-takes-its-drive-from-drive-boom-drive-or-local), and Flume
# sets each variable that the host's agent settings name in
# `drive_variables` to the place's drive at each agent's start
# (an-agents-settings-give-it-its-places-drive). The set knows that boom
# reads `BOOM_DRIVE` (the-module-gives-each-tool-the-settings-the-set-knows),
# so where a host turns boom on, with the set's switch or without,
# `services.flume.settings.agents.drive_variables` is `[ "BOOM_DRIVE" ]`,
# and each agent Flume starts on the host runs boom, and boom's plugin's
# hooks, against the store of its place's drive
# (flumes-agents-take-booms-drive-variable-where-boom-is-on). `[agents]` is
# the host's table for every agent, so every stream, kind and repository
# takes the list. It is given by `lib.mkDefault`, so a host's own list,
# `[ ]` among them, replaces it whole, as Flume takes the list whole from
# the first layer that gives it, and a key a host sets beside it in
# `agents` is kept. With boom off, no key of Flume's `agents` is given.
# Nothing else: Flume's own module writes `[agents]` of its file
# (each-tools-module-writes-its-own-file-from-one-option-per-key).
{ config, lib, ... }:
{
  config = lib.mkIf config.services.boom.enable {
    services.flume.settings.agents.drive_variables = lib.mkDefault [ "BOOM_DRIVE" ];
  };
}
