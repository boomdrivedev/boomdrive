# What the Boomdrive module gives Flume's own module of crew's source of
# kinds: with crew's module on, whether or not the set's switch is, the source
# `crew`, `services.flume.sources.crew`, naming the roles file crew
# writes, `~/.local/state/crew/flume/roles.toml`, and crew's kinds folder,
# `~/.local/share/flume/kinds/crew`, each under the home of the user Flume
# runs as, and no other key
# (the-module-gives-each-tool-the-settings-the-set-knows). Each key is
# given by `lib.mkDefault`, so a host's own value in
# services.flume.sources.crew wins, key by key; with crew's module off, no
# source of crew's is given. Nothing else: the module writes no file of
# Flume's, which Flume's own module renders from its `sources` and links
# at ~/.config/flume/sources/crew.toml
# (each-tools-module-writes-its-own-file-from-one-option-per-key), makes
# neither the roles file nor the kinds folder, which are crew's, and names
# no source in any other tool's file.
{ config, lib, ... }:
{
  config = lib.mkIf config.services.crew.enable {
    services.flume.sources.crew = {
      kinds_dir = lib.mkDefault "~/.local/share/flume/kinds/crew";
      roles = lib.mkDefault "~/.local/state/crew/flume/roles.toml";
    };
  };
}
