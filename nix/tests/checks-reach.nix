# The cases on the folders and sockets that no check reaches
# (a-check-never-reaches-a-credential-of-its-host): each tool of the set has
# its entry in ../tool-folders.nix, in the words of its own source at the
# set's pin, and sluice's `[credentials] deny` holds each, on nix-darwin and
# on NixOS, whatever the tools' switches say.
t:
let
  inherit (t) inputs lib outputs;

  requirements = import ../tool-requirements.nix;
  foldersOf = platform: uid: import ../tool-folders.nix { inherit platform uid; };
  allOf = tools: lib.concatMap (tool: tool.folders) (builtins.attrValues tools);

  # The key declared as sluice's module declares it, for a pin whose module
  # does not. It gives no default and no description, so it merges with the
  # module's own once the pin has one.
  knows =
    { lib, ... }:
    {
      options.services.sluice.settings = lib.mkOption {
        type = lib.types.submodule {
          options.credentials = lib.mkOption {
            type = lib.types.nullOr (
              lib.types.submodule {
                options.deny = lib.mkOption { type = lib.types.nullOr (lib.types.listOf lib.types.str); };
              }
            );
          };
        };
      };
    };
  pinKnows = lib.hasInfix "deny = unset" (
    builtins.readFile "${inputs.sluice.outPath}/nix/modules/options.nix"
  );

  platforms = {
    "nix-darwin" = {
      system = t.darwinSystem;
      # The set's modules with sluice's alone on and the set's switch off.
      without = t.darwinOf [
        outputs.darwinModules.default
        { services.sluice.enable = true; }
        knows
      ];
      tools = foldersOf "darwin";
      first = 501;
      home = "/Users/alice";
    };
    NixOS = {
      system = t.nixosSystem;
      without = t.nixosOf [
        outputs.nixosModules.default
        {
          services.sluice = {
            enable = true;
            user = "alice";
          };
        }
        knows
      ];
      tools = foldersOf "linux";
      first = 1000;
      home = "/home/alice";
    };
  };
  onEach =
    scenario: check:
    lib.mapAttrs' (platform: host: {
      name = "${scenario} on ${platform}";
      value = check host;
    }) platforms;

  with' =
    host: given:
    host.system {
      imports = [
        knows
        given
      ];
    };

  # sluice's `[credentials]` in `evaluated`, null where it has none.
  credentialsOf = evaluated: evaluated.config.services.sluice.settings.credentials or null;
  denyOf = evaluated: (credentialsOf evaluated).deny or [ ];

  # `evaluated` names each of `folders` to sluice.
  names =
    evaluated: folders:
    let
      missing = lib.subtractLists (denyOf evaluated) folders;
    in
    t.expect (missing == [ ]) "sluice's deny leaves out ${toString missing}";

  warns =
    evaluated: lib.any (lib.hasInfix "users.users.alice.uid is not set") evaluated.config.warnings;

  # Whether `path` is `folder` or lies in it.
  within = folder: path: path == folder || lib.hasPrefix "${folder}/" path;
in
{
  # A new tool of the set with no entry is red here.
  "Each tool of the set has its folders" =
    lib.concatMap
      (
        platform:
        let
          tools = foldersOf platform 7;
          named = builtins.attrNames tools;
          set = builtins.attrNames requirements;
        in
        map (tool: "${tool} is a tool of the set, and nix/tool-folders.nix has no entry of it") (
          lib.subtractLists named set
        )
        ++ map (tool: "nix/tool-folders.nix has an entry of ${tool}, which is no tool of the set") (
          lib.subtractLists set named
        )
        ++ lib.concatLists (
          lib.mapAttrsToList (
            name: tool:
            t.expect (
              tool.folders != [ ] || tool.open or { } != { }
            ) "${name} names no folder on ${platform} and says no reason"
            ++ t.expect (
              tool.folders == [ ] || tool ? source || name == "rex"
            ) "${name} names folders and no words of its source that say them"
            ++ map (path: "${name} names ${path} on ${platform}, neither absolute nor under ~/") (
              builtins.filter (
                path: builtins.match "(~|/[a-z]+)/[^/].*" path == null || lib.hasSuffix "/" path
              ) tool.folders
            )
          ) tools
        )
      )
      [
        "darwin"
        "linux"
      ];

  # A pin whose tool moved a folder or a socket is red here.
  "Each tool's source says its folders" = lib.concatLists (
    lib.mapAttrsToList (
      name: tool:
      lib.concatLists (
        lib.mapAttrsToList (
          file: words:
          let
            path = "${inputs.${name}.outPath}/${file}";
            text = if builtins.pathExists path then builtins.readFile path else "";
          in
          map (
            said:
            "${name}'s ${file} at the set's pin does not say ${said}: read where it keeps its stores and sockets now, and move its entry in nix/tool-folders.nix"
          ) (builtins.filter (said: !lib.hasInfix said text) words)
        ) (tool.source or { })
      )
    ) (foldersOf "linux" 7)
  );
}
// onEach "No check reaches a folder of the set's tools" (
  host:
  let
    evaluated = with' host { };
  in
  names evaluated (allOf (host.tools host.first))
  ++ t.expect (warns evaluated) "no warning says that alice's id is not given"
)
// onEach "The folders of a tool that is off are named" (
  host:
  names (with' host {
    services = {
      boom.enable = false;
      flume.enable = false;
      timber.enable = false;
      boomdrive = {
        headwater.enable = false;
        herdr.enable = false;
        millpond.enable = false;
        rex.enable = false;
        rollway.enable = false;
      };
    };
  }) (allOf (host.tools host.first))
)
// onEach "The folders are named without the set's switch" (
  host: names host.without (allOf (host.tools host.first))
)
// onEach "The id that the host gives names Flume's socket" (
  host:
  let
    evaluated = with' host { users.users.alice.uid = 1234; };
  in
  names evaluated (allOf (host.tools 1234))
  ++ t.expect (
    !builtins.elem "/tmp/flume-${toString host.first}" (denyOf evaluated)
  ) "sluice's deny holds the first id's folder beside the given one's"
  ++ t.expect (!warns evaluated) "a warning asks for the id that the host gives"
)
// onEach "The keys that a tool's settings name are named" (
  host:
  names
    (with' host {
      services = {
        boomdrive.millpond.settings.secrets = "/srv/millpond/secrets";
        timber.settings = {
          signing = {
            signer = "laptop";
            key = "~/keys/timber";
          };
          credentials.registry = "/srv/timber/registry";
        };
      };
    })
    [
      "/srv/millpond/secrets"
      "~/keys/timber"
      "/srv/timber/registry"
    ]
)
// onEach "A host's own places stay beside the set's" (
  host:
  names (with' host {
    services.sluice.settings.credentials.deny = [ "~/.config/acme/deploy-key" ];
  }) ([ "~/.config/acme/deploy-key" ] ++ allOf (host.tools host.first))
)
# A place's checkout, sluice's own checkouts and each cache of a check's.
// onEach "Each folder that a check needs stays open" (
  host:
  let
    evaluated = with' host { };
    inherit (evaluated.config.services.sluice.settings) caches;
    absolute =
      path: if lib.hasPrefix "~/" path then "${host.home}/${lib.removePrefix "~/" path}" else path;
    needed = [
      "${host.home}/.local/share/flume/places"
      "${host.home}/.local/share/boomdrive/repositories"
      "${host.home}/.local/share/timber/layout"
      "${host.home}/.local/state/sluice"
    ]
    ++ map (cache: cache.dir) caches
    ++ builtins.filter (socket: socket != null) (map (cache: cache.socket or null) caches);
  in
  lib.concatMap (
    path:
    map (folder: "sluice's deny holds ${folder}, which keeps a check from ${path}") (
      builtins.filter (folder: within (absolute folder) path) (denyOf evaluated)
    )
  ) needed
)
# sluice refuses a file with a key it does not know.
// onEach "A sluice that does not know the list is given none" (
  host:
  let
    credentials = credentialsOf (host.system { });
  in
  if pinKnows then
    t.expect (credentials != null) "the set's sluice knows the list and is given none"
  else
    t.expect (credentials == null) "the set's sluice does not know the list and is given one"
)
// onEach "Without sluice's module, no list is given" (
  host:
  t.expect (
    credentialsOf (host.system { services.sluice.enable = false; }) == null
  ) "a system without sluice's module is given the list"
)
