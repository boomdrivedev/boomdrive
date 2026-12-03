# The set's marketplace of Claude Code plugins, every plugin a tool of
# the set ships but boom's, named `boomdrive` (record 0044, points 1, 2, 4
# and 5, and its amendments of 2026-11-13 and 2026-11-18; design Decision
# 5 of the change crews-companions-come-with-the-flake, design Decision 4
# of the change timber-comes-with-boomdrives-flake, and the design of the
# fix the-sets-marketplace-holds-every-tools-claude-code-plugins): one folder
# of regular files, never a link into the store (record 0022 as amended
# on 2026-11-11), from which Claude Code's own commands install each
# plugin. Nothing is compiled. It holds:
#
# - `pendingyou`: Pending You's hooks and its skill, and no wake mod, which
#   is Pending You's folder's, loaded from there (record 0044, point 5),
#   and no MCP server, since Claude Code renames a plugin's server and
#   Pending You's hooks and words call `mcp__pendingyou__*`. Each hook runs
#   the launcher in Pending You's folder by the session's `HOME`, so one
#   marketplace serves every host.
# - each other plugin, `copied` below, copied whole from the tool's own
#   flake's build where it builds the plugin, crew's, and otherwise from
#   the source the set builds the tool from: Plannotator's `apps/hook`, as
#   Plannotator's own marketplace names it, timber's `plugins/claude-code`,
#   its guard's mode kept, Flume's `plugins/claude`, sluice's
#   `plugins/sluice` and `plugins/sluice-board`, and worktrunk's
#   `plugins/worktrunk` of the tree at its tag, `worktrunkSource`, since
#   its package's source holds only what its build compiles. The
#   marketplace lists each at its tool's version, and the build fails
#   where a manifest says another; worktrunk's names none, so Claude Code
#   reads the marketplace's.
#
# boom's plugin is the one plugin of the set's tools it does not list:
# boom's own module links it in the system profile and puts it on each
# login's CLAUDE_CODE_PLUGIN_DIRS, where the host turns boom on, with the
# runner or without, so one installer loads it, beside the boom of its
# release (the-set-installs-its-plugins-into-claude-code-only-by-claude-codes-own-commands;
# design Decision 4 of the change the-set-turns-boom-on-with-its-own-switch).
#
# Pending You's skill, `skill`, is nix/packages/pendingyou-skill.md: the
# text https://www.pendingyou.com/skill-stub.md served on 2026-11-11,
# unchanged, since `init` fetches it from that address, which is not
# versioned.
#
# `plugins` gives the marketplace's list and `hooks` Pending You's hooks,
# each event's groups as hooks.json holds them; `marketplace`, `pendingyou`
# and `sources` give the rest of what is written, for the evaluated cases.
{
  lib,
  runCommand,
  writeText,
  jq,
  pendingyou,
  plannotator,
  timber,
  flume,
  sluice,
  crew,
  worktrunk,
  worktrunkSource,
  skill,
}:
let
  # Pending You's hooks: its `init`'s CLAUDE_HOOKS, then its
  # PERMISSION_HOOKS, in their order, as Pending You 0.41.0's
  # dist/claude.js gives them, which the test holds them to. Each has
  # `init`'s 10-second timeout, but SessionEnd's, which have none.
  specs = [
    {
      event = "SessionStart";
      sub = "pickup";
    }
    {
      event = "UserPromptSubmit";
      sub = "handoff";
    }
    {
      event = "Stop";
      sub = "stopcheck";
    }
    {
      event = "SessionEnd";
      sub = "presence";
      timeout = null;
    }
    {
      event = "PermissionRequest";
      sub = "permission";
    }
    {
      event = "PostToolUse";
      sub = "permission-done";
    }
    {
      event = "PostToolUseFailure";
      sub = "permission-done";
    }
    {
      event = "SessionEnd";
      sub = "permission-done";
      timeout = null;
    }
    {
      event = "Notification";
      sub = "notify";
      matcher = "permission_prompt";
    }
  ];

  # A hook's group, as `init` writes it: the launcher by the session's
  # HOME, as its `hookLine` quotes it.
  groupOf =
    spec:
    let
      timeout = spec.timeout or 10;
    in
    lib.optionalAttrs (spec ? matcher) { inherit (spec) matcher; }
    // {
      hooks = [
        (
          {
            type = "command";
            command = ''"$HOME/.config/pendingyou/bin/pendingyou-hook" ${spec.sub} --app claude-code || true'';
          }
          // lib.optionalAttrs (timeout != null) { inherit timeout; }
        )
      ];
    };
  hooks = lib.mapAttrs (_: map groupOf) (lib.groupBy (spec: spec.event) specs);

  # Each plugin copied whole: `from` the folder it is copied from, `tool`
  # the set's tool whose version it is listed at, and `named` false where
  # its manifest names no version, so the marketplace's entry gives it;
  # where it names one, the build holds it to the tool's.
  copied = [
    {
      name = "plannotator";
      tool = plannotator;
      from = "${plannotator.src}/apps/hook";
      description = "Plannotator: review a plan in the browser, and annotate a document";
    }
    {
      name = "timber";
      tool = timber;
      from = "${timber.src}/plugins/claude-code";
      description = "timber: an ecosystem's own publish command refused in a timber repository, naming timber publish";
    }
    {
      name = "flume";
      tool = flume;
      from = "${flume.src}/plugins/claude";
      description = "Flume: its hooks for the agents it starts, /launch to start a place, and its status over MCP";
    }
    {
      name = "sluice";
      tool = sluice;
      from = "${sluice.src}/plugins/sluice";
      description = "sluice: set it up in a repository, submit work and read verdicts, and run tests and previews";
    }
    {
      name = "sluice-board";
      tool = sluice;
      from = "${sluice.src}/plugins/sluice-board";
      description = "sluice's board: the queue in a session, a band above the prompt, a /sluice pane and a status line";
    }
    {
      name = "crew";
      tool = crew;
      from = "${crew}/plugin";
      description = "crew: role briefs, the crew command, and the skill for managing teams";
    }
    {
      name = "worktrunk";
      tool = worktrunk;
      from = "${worktrunkSource}/plugins/worktrunk";
      named = false;
      description = "worktrunk: guidance on its configuration, and each session's activity in wt list";
    }
  ];

  plugins = [
    {
      name = "pendingyou";
      source = "./plugins/pendingyou";
      inherit (pendingyou) version;
      description = "Pending You: ask your person on a card, and pick up their answer";
    }
  ]
  ++ map (plugin: {
    inherit (plugin) name description;
    source = "./plugins/${plugin.name}";
    inherit (plugin.tool) version;
  }) copied;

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
      said=$(jq -r '.version // "none"' "$out/plugins/${name}/.claude-plugin/plugin.json")
      if ${unnamed}[ "$said" != ${lib.escapeShellArg version} ]; then
        echo "${name}'s plugin says $said, not the set's ${plugin.tool.pname} ${version}" >&2
        exit 1
      fi
    '';

  json = name: value: writeText name (builtins.toJSON value);
  marketplace = {
    name = "boomdrive";
    description = "The Boomdrive set's Claude Code plugins: every plugin its tools ship, Flume's, sluice's, crew's, timber's and worktrunk's, and crew's companions'";
    owner.name = "agentplot";
    inherit plugins;
  };

  # Pending You's plugin, file by file: its manifest names no MCP server,
  # it holds no .mcp.json, and its hooks name no module.
  manifest = {
    name = "pendingyou";
    inherit (pendingyou) version;
    description = "Pending You's hooks and skill, for the set's Pending You";
    author.name = "recordplane";
    homepage = "https://www.pendingyou.com";
  };
  hooksFile = {
    description = "Pending You's hooks, which run the launcher in Pending You's folder.";
    inherit hooks;
  };
  pendingyouFiles = {
    ".claude-plugin/plugin.json" = json "plugin.json" manifest;
    "hooks/hooks.json" = json "hooks.json" hooksFile;
    "skills/pendingyou/SKILL.md" = skill;
  };
in
runCommand "boomdrive-claude-plugins"
  {
    nativeBuildInputs = [ jq ];
    passthru = {
      inherit hooks plugins marketplace;
      pendingyou = {
        inherit manifest hooksFile;
        files = builtins.attrNames pendingyouFiles;
      };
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
    mkdir -p "$out/.claude-plugin" "$out/plugins/pendingyou"
    cp -L ${json "marketplace.json" marketplace} "$out/.claude-plugin/marketplace.json"
    ${lib.concatStrings (
      lib.mapAttrsToList (path: source: ''
        install -D -m 0644 ${source} "$out/plugins/pendingyou/${path}"
      '') pendingyouFiles
    )}
    ${lib.concatStrings (map copyOf copied)}
    chmod -R u+w "$out"
    links=$(find "$out" -type l)
    if [ -n "$links" ]; then
      echo "the marketplace holds links: $links" >&2
      exit 1
    fi
  ''
