# The set's marketplace of Claude Code plugins, every plugin a tool of
# the set ships but boom's, named `boomdrive`: one folder of regular
# files, never a link into the store, from which Claude Code's own
# commands install each plugin. Nothing is compiled. Each plugin,
# `copied` below, is copied whole from the tool's source at the set's
# version of it: timber's `plugins/claude-code` of the tree at its tag,
# `timberSource`, its guard's mode kept, Flume's `plugins/claude`, sluice's `plugins/sluice` and
# `plugins/sluice-board` of the tree at its tag, `sluiceSource`, since the
# set's timber and sluice, each the file of its release, have no
# source of their own, and worktrunk's `plugins/worktrunk` of the tree at its tag,
# `worktrunkSource`, since its package's source holds only what its build
# compiles. The marketplace lists each at its tool's version, and the
# build fails where a manifest says another. No plugin's manifest names a
# version, so the marketplace's entry gives
# each its tool's, which Claude Code reads (design Decision 4 of the change
# the-set-writes-flumes-inbox-and-sources-for-each-drive). A tool whose
# package names no version, as where the set does not know it
# (../tool-version.nix), gives its plugins' entries none, and the build then
# checks no version of their manifests.
#
# boom's plugin is the one plugin of the set's tools it does not list:
# boom's own module links it in the system profile and puts it on each
# login's CLAUDE_CODE_PLUGIN_DIRS, where the host turns boom on, with the
# runner or without, so one installer loads it, beside the boom of its
# release
# (the-set-installs-its-plugins-into-claude-code-only-by-claude-codes-own-commands).
#
# `plugins` gives the marketplace's list; `marketplace` and `sources` give
# the rest of what is written, for the evaluated cases.
{
  lib,
  runCommand,
  writeText,
  jq,
  timber,
  timberSource,
  flume,
  sluice,
  sluiceSource,
  worktrunk,
  worktrunkSource,
}:
let
  # Each plugin copied whole: `from` the folder it is copied from, `tool`
  # the set's tool whose version it is listed at, and `named` false where
  # its manifest names no version, so the marketplace's entry gives it;
  # where it names one, the build holds it to the tool's.
  copied = [
    {
      name = "timber";
      tool = timber;
      from = "${timberSource}/plugins/claude-code";
      named = false;
      description = "timber: an ecosystem's own publish command refused in a timber repository, naming timber publish";
    }
    {
      name = "flume";
      tool = flume;
      from = "${flume.src}/plugins/claude";
      named = false;
      description = "Flume: its hooks for the agents it starts, /launch to start a place, and its status over MCP";
    }
    {
      name = "sluice";
      tool = sluice;
      from = "${sluiceSource}/plugins/sluice";
      named = false;
      description = "sluice: set it up in a repository, submit work and read verdicts, and run tests and previews";
    }
    {
      name = "sluice-board";
      tool = sluice;
      from = "${sluiceSource}/plugins/sluice-board";
      named = false;
      description = "sluice's board: the queue in a session, a band above the prompt, a /sluice pane and a status line";
    }
    {
      name = "worktrunk";
      tool = worktrunk;
      from = "${worktrunkSource}/plugins/worktrunk";
      named = false;
      description = "worktrunk: guidance on its configuration, and each session's activity in wt list";
    }
  ];

  plugins = map (
    plugin:
    {
      inherit (plugin) name description;
      source = "./plugins/${plugin.name}";
    }
    // lib.optionalAttrs (plugin.tool ? version) { inherit (plugin.tool) version; }
  ) copied;

  # A copied plugin's copy, and the build's check of its manifest's
  # version against its tool's.
  copyOf =
    plugin:
    let
      inherit (plugin) name;
      inherit (plugin.tool) version;
      unnamed = lib.optionalString (!(plugin.named or true)) ''[ "$said" != none ] && '';
    in
    ''
      cp -RL ${plugin.from} "$out/plugins/${name}"
    ''
    + lib.optionalString (plugin.tool ? version) ''
      said=$(jq -r '.version // "none"' "$out/plugins/${name}/.claude-plugin/plugin.json")
      if ${unnamed}[ "$said" != ${lib.escapeShellArg version} ]; then
        echo "${name}'s plugin says $said, not the set's ${plugin.tool.pname} ${version}" >&2
        exit 1
      fi
    '';

  json = name: value: writeText name (builtins.toJSON value);
  marketplace = {
    name = "boomdrive";
    description = "The Boomdrive set's Claude Code plugins: every plugin its tools ship, Flume's, sluice's, timber's and worktrunk's";
    owner.name = "agentplot";
    inherit plugins;
  };
in
runCommand "boomdrive-claude-plugins"
  {
    nativeBuildInputs = [ jq ];
    passthru = {
      inherit plugins marketplace;
      sources = lib.listToAttrs (
        map (plugin: {
          inherit (plugin) name;
          value = plugin.from;
        }) copied
      );
    };
    meta = {
      description = "The Boomdrive set's Claude Code marketplace";
      license = with lib.licenses; [
        asl20
        mit
      ];
    };
  }
  ''
    mkdir -p "$out/.claude-plugin" "$out/plugins"
    cp -L ${json "marketplace.json" marketplace} "$out/.claude-plugin/marketplace.json"
    ${lib.concatStrings (map copyOf copied)}
    chmod -R u+w "$out"
    links=$(find "$out" -type l)
    if [ -n "$links" ]; then
      echo "the marketplace holds links: $links" >&2
      exit 1
    fi
  ''
