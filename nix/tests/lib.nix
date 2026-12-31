# What every case reads: flake.nix imported as an attribute set, and its
# outputs called with the lock's inputs and `self` as this tree, as
# flake-compat calls them.
{ paths }:
let
  inherit ((import ../inputs.nix { inherit paths; })) inputs;
  inherit (inputs.nixpkgs) lib;
  flake = import ../../flake.nix;
  lock = builtins.fromJSON (builtins.readFile ../../flake.lock);
  outputs = flake.outputs (inputs // { inherit self; });
  # The tree by its path, never copied: the checks write nothing.
  self = outputs // {
    outPath = toString ../..;
    inherit inputs outputs;
    _type = "flake";
  };

  # A nix-darwin system of aarch64-darwin whose primary user is alice, at
  # /Users/alice, of the modules `given`.
  darwinOf =
    given:
    inputs.nix-darwin.lib.darwinSystem {
      modules = [
        {
          nixpkgs.hostPlatform = "aarch64-darwin";
          system.primaryUser = "alice";
          users.users.alice.home = "/Users/alice";
          system.stateVersion = 6;
        }
      ]
      ++ given;
    };

  # A NixOS system of x86_64-linux whose normal users are alice and bob, of
  # the modules `given`.
  nixosOf =
    given:
    inputs.nixpkgs.lib.nixosSystem {
      modules = [
        {
          nixpkgs.hostPlatform = "x86_64-linux";
          users.users.alice.isNormalUser = true;
          users.users.bob.isNormalUser = true;
          boot.loader.grub.enable = false;
          fileSystems."/" = {
            device = "/dev/disk/by-label/nixos";
            fsType = "ext4";
          };
          system.stateVersion = "26.11";
        }
      ]
      ++ given;
    };

  # The set's release tag that the cases' systems of the set's modules
  # give in services.boomdrive.version, as the flake that pins the set
  # fills it with lib.pinnedTag
  # (the-set-gives-flume-its-versions-in-host-set).
  setsTag = "v0.56.0";

  # The set's versions in Flume's `set` on `system`, as set-versions.nix
  # gives them: the set's tag without its `v`, and each tool of
  # lib.versions with a version
  # (flume-reads-the-sets-versions-from-its-managed-layers-set-table).
  setVersionsOf = system: {
    version = lib.removePrefix "v" setsTag;
    tools = lib.filterAttrs (_: version: version != null) (
      builtins.mapAttrs (_: given: given.version) outputs.lib.versions.${system}
    );
  };

  # Flume's, sluice's and timber's own modules alone, each from its own
  # flake, turned on with the set's packages of `system`, Flume's terminal
  # and window as the Boomdrive module gives them (apps.nix), the set's
  # versions as set-versions.nix gives them, Flume's sources
  # `headwater` and `rollway` as headwater.nix and rollway.nix give them
  # with the set's switch, the kinds folders of the set's headwater and
  # Rollway plugins, the folders that no check reaches as
  # checks-reach.nix gives them, sluice's caches as caches.nix gives
  # them with the set's switch, under alice's home, and on NixOS the user
  # alice.
  caches = import ../modules/caches.nix { inherit lib; };
  toolsOf =
    platform: system: extra:
    let
      set = outputs.packages.${system};
      home = if platform == "darwin" then "/Users/alice" else "/home/alice";
    in
    map (tool: inputs.${tool}."${platform}Modules".${tool}) [
      "flume"
      "sluice"
      "timber"
    ]
    ++ [
      (import ../modules/checks-reach.nix {
        platform = if platform == "darwin" then "darwin" else "linux";
      })
      (
        { pkgs, ... }:
        {
          services.sluice.settings.caches = caches.entriesOf {
            caches = {
              dir =
                if platform == "darwin" then "${home}/Library/Caches/boomdrive" else "${home}/.cache/boomdrive";
              sccache.package = pkgs.sccache;
            };
            inherit home;
          };
        }
      )
      {
        services = {
          flume = {
            enable = true;
            package = set.flume;
            settings = {
              host = {
                multiplexer = "herdr";
                terminal_app = "ghostty";
              };
              set = setVersionsOf system;
            };
            sources = {
              headwater.kinds_dir = "${set.headwater-boomdrive-plugin}/kinds";
              rollway.kinds_dir = "${set.rollway-boomdrive-plugin}/kinds";
            };
          };
          # sluice's daemon on, as the set's switch turns it on
          # (the-service-manager-starts-each-resident).
          sluice = {
            enable = true;
            daemon.enable = true;
            package = set.sluice;
          };
          timber = {
            enable = true;
            package = set.timber;
          };
        };
      }
      extra
    ];

  # A system of darwinOf's and one of nixosOf's of the tools' own modules
  # alone, each with the module `extra` of more settings beside them.
  toolsDarwinOf = extra: darwinOf (toolsOf "darwin" "aarch64-darwin" extra);
  toolsNixosOf =
    extra:
    nixosOf (
      toolsOf "nixos" "x86_64-linux" {
        imports = [ extra ];
        services = {
          flume.user = "alice";
          sluice.user = "alice";
          timber.user = "alice";
        };
      }
    );
in
{
  inherit
    darwinOf
    flake
    setsTag
    setVersionsOf
    inputs
    lib
    nixosOf
    outputs
    self
    ;

  # flake.lock, which the inputs are read from.
  inherit lock;

  # The version of a tool of the set, its tag in the lock without the v.
  lockedVersion =
    name:
    inputs.nixpkgs.lib.removePrefix "v"
      lock.nodes.${lock.nodes.${lock.root}.inputs.${name}}.original.ref;

  # The systems the flake gives: sluice's flake's, less x86_64-darwin,
  # which nixpkgs 26.11 refuses.
  systems = [
    "aarch64-darwin"
    "aarch64-linux"
    "x86_64-linux"
  ];

  # A failure where `holds` is false, as a list of what fails.
  expect = holds: what: if holds then [ ] else [ what ];

  # A system of darwinOf's with the flake's module enabled for alice, the
  # set's tag `setsTag` given as a flake that pins the set gives it, and
  # the module `given`.
  darwinSystem =
    given:
    darwinOf [
      outputs.darwinModules.default
      {
        services.boomdrive = {
          enable = true;
          version = setsTag;
        };
      }
      given
    ];

  # A system of nixosOf's with the flake's module enabled for alice, the
  # set's tag `setsTag` given as a flake that pins the set gives it, and
  # the module `given`.
  nixosSystem =
    given:
    nixosOf [
      outputs.nixosModules.default
      {
        services.boomdrive = {
          enable = true;
          user = "alice";
          version = setsTag;
        };
      }
      given
    ];

  # The tools' own systems, of more settings and of none, beside the
  # set's systems above.
  inherit toolsDarwinOf toolsNixosOf;
  toolsDarwinSystem = toolsDarwinOf { };
  toolsNixosSystem = toolsNixosOf { };

  # The messages of the assertions a system fails.
  failures =
    evaluated: map (a: a.message) (builtins.filter (a: !a.assertion) evaluated.config.assertions);
}
