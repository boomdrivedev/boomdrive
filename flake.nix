# The family's host tools, pinned together and built from source: the
# runner at this tree, Flume, sluice, crew, timber, boom, herdr and
# worktrunk each at a release tag through its own flake, timber's herdr
# plugin and boom's Claude Code plugin each from its tool's same tag, and portless at its release tag through this flake's
# recipe (records 0020 and 0023, core.44). Rex, which publishes no
# source, is its own flake's package of its release binary, at the
# release Flume's tree locks (record 0023 as amended on 2026-11-18).
# crew's companions come with
# them (record 0044): Pending You as it publishes it on npm, Plannotator
# and plannotator-tui through numtide/llm-agents.nix's flake at their
# release tags, and their herdr plugins at the commits the lock names.
# The set's marketplace holds every Claude Code plugin its tools ship but
# boom's, which boom's own module loads, each from its tool's pin (record
# 0044 as amended on 2026-11-18). git is
# the host's own. A host's nix substitutes their binaries from the
# family's cache where it trusts it, and builds the same paths where it
# does not (core.47). Its shell, devShells.<system>.default, puts the set on PATH and
# starts herdr (record 0023); the repository's own development shell is
# devenv's (devenv.nix). Everything else of the flake's is under nix/, the
# moon project `nix`.
{
  description = "Boomdrive: the runner, Flume, sluice, crew, timber and Boom, pinned together, with herdr, Rex, Ghostty, portless and worktrunk";

  # The family's cache, for a command run on this flake. A host's
  # configuration names the same two lines in its own nix settings, since
  # nix reads no input's nixConfig (design Decision 4).
  nixConfig = {
    extra-substituters = [ "https://boomdrive.cachix.org" ];
    extra-trusted-public-keys = [
      "boomdrive.cachix.org-1:vHLgmasPg2jKqkvPXWOOrYzspoGL2xxsW4fAuHBtiag="
    ];
  };

  # A tool's tag moves only with the lock, in a change the gate passes
  # (core.45). git is the host's own (record 0023).
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    sluice = {
      url = "github:boomdrivedev/sluice/v0.116.8";
      inputs = {
        nixpkgs.follows = "nixpkgs";
        rust-overlay.follows = "rust-overlay";
        nix-darwin.follows = "nix-darwin";
      };
    };
    flume = {
      url = "github:boomdrivedev/flume/v0.44.0";
      inputs = {
        nixpkgs.follows = "nixpkgs";
        rust-overlay.follows = "rust-overlay";
        nix-darwin.follows = "nix-darwin";
      };
    };
    # crew's flake takes Boomdrive's set at a release tag, for its host
    # module, boomdrive-crew, which the set does not import; it follows
    # this flake, so the lock holds one set and each tool once, and crit,
    # which follows its nixpkgs, follows the set's.
    crew = {
      url = "github:boomdrivedev/crew/v0.69.8";
      inputs = {
        nixpkgs.follows = "nixpkgs";
        nix-darwin.follows = "nix-darwin";
        boomdrive.follows = "";
      };
    };
    # The herdr Flume's tree pins at its tag, which Flume's terminal profile
    # was checked against (record 0023; design Decision 1).
    herdr = {
      url = "github:herdrdev/herdr/v0.9.5";
      inputs = {
        nixpkgs.follows = "nixpkgs";
        rust-overlay.follows = "rust-overlay";
      };
    };
    # Rex, which Flume's Rex profile drives from the PATH, through its own
    # flake by the URL its release keeps for good: the one Flume's tree
    # locks at its tag, which Flume's Rex profile was checked against, and
    # which moves with Flume's pin (record 0023 as amended on 2026-11-18).
    # Its flake packages Rex's release binary, as Rex publishes no source.
    rex = {
      url = "https://pkgs.superlogical.com/rex/nix/preview/0.1.0-preview.14.tar.gz";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    # portless publishes no flake, so the set builds it from its source at
    # its release tag by this flake's recipe, nix/packages/portless.nix
    # (record 0023, core.44).
    portless = {
      url = "github:vercel-labs/portless/v0.17.0";
      flake = false;
    };
    # The worktrunk sluice's tree pins at its tag, which sluice's worktree
    # driver was checked against (record 0023; design Decision 1).
    worktrunk = {
      url = "github:max-sixty/worktrunk/v0.82.0";
      inputs = {
        nixpkgs.follows = "nixpkgs";
        rust-overlay.follows = "rust-overlay";
      };
    };
    # timber through its own flake at its release tag, its CLI, its module
    # and both its plugins, herdr's and Claude Code's, from this one pin
    # (record 0023 as amended on 2026-11-13 and 2026-11-15; design
    # Decision 1).
    timber = {
      url = "github:boomdrivedev/timber/v0.9.0";
      inputs = {
        nixpkgs.follows = "nixpkgs";
        rust-overlay.follows = "rust-overlay";
        nix-darwin.follows = "nix-darwin";
      };
    };
    # boom through its own flake at its release tag, boom and its Claude
    # Code plugin from this one pin at one version, following the set's
    # nixpkgs, rust-overlay and nix-darwin, so the paths are the ones the
    # family's cache holds (the-flakes-set-is-each-tool-at-a-release-tag;
    # plugins-come-from-the-tools-flake; design Decision 1 of the change
    # the-set-turns-boom-on-with-its-own-switch).
    boom = {
      url = "github:boomdrivedev/boom/v0.30.0";
      inputs = {
        nixpkgs.follows = "nixpkgs";
        rust-overlay.follows = "rust-overlay";
        nix-darwin.follows = "nix-darwin";
      };
    };
    # millpond through its own flake at its release tag, whose tick the
    # runner's pass runs for each inbox the host keeps (record 0033).
    millpond = {
      url = "github:boomdrivedev/millpond/v0.1.0";
      inputs = {
        nixpkgs.follows = "nixpkgs";
        rust-overlay.follows = "rust-overlay";
      };
    };
    # crew's companions (record 0044, point 6). Pending You's command line
    # as Pending You publishes it on npm, since its source tags no release
    # and locks no dependency.
    pendingyou = {
      url = "https://registry.npmjs.org/pendingyou/-/pendingyou-0.41.0.tgz";
      flake = false;
    };
    # Plannotator and plannotator-tui, which publish no flake, through
    # numtide/llm-agents.nix's, which builds each from its source at its
    # release tag, at a commit that carries Plannotator 0.28.61 and
    # plannotator-tui 0.9.9.
    llm-agents = {
      url = "github:numtide/llm-agents.nix/3c4f3e7ccf54c7279659536160f9c58de38073c1";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    # Their herdr plugins, which tag no release of their own, each at the
    # commit that names the set's Pending You and plannotator-tui.
    herdr-pendingyou = {
      url = "github:recordplane/herdr-pendingyou/d930a00715c2284254f8cb938fe683dca17163ac";
      flake = false;
    };
    herdr-annotate = {
      url = "github:plannotator/herdr-annotate/a9973b43c1fc90044a9f15755e310e12b8465abb";
      flake = false;
    };
    # The tests' nix-darwin. A host's configuration follows its own, which
    # changes none of the packages.
    nix-darwin = {
      url = "github:nix-darwin/nix-darwin";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    inputs@{ nixpkgs, rust-overlay, ... }:
    let
      inherit (nixpkgs) lib;
      # The systems sluice's flake builds that nixpkgs builds for, each with
      # its job in the cache's workflow: nixpkgs 26.11 refuses
      # x86_64-darwin (design Decision 2).
      systems = [
        "aarch64-darwin"
        "aarch64-linux"
        "x86_64-linux"
      ];
      tagOf = import ./nix/packages/tag.nix { inherit lib; };

      # The flake's own nixpkgs for one system, which the set and the shell
      # are made with, so their paths are the ones the family's cache holds
      # (design Decision 4).
      pkgsOf =
        system:
        import nixpkgs {
          inherit system;
          overlays = [ rust-overlay.overlays.default ];
        };

      # The set for one system (design Decisions 2 and 3), made with the
      # flake's own nixpkgs, so its paths are the ones the family's cache
      # holds (design Decision 4). git is the host's own (record 0023).
      packagesOf =
        system:
        let
          pkgs = pkgsOf system;
          tools = {
            boomdrive = pkgs.callPackage ./nix/packages/boomdrive.nix { platforms = systems; };
            # Flume's and crew's own flakes' packages, unchanged: each tagged
            # tree carries its version (core.44).
            flume = inputs.flume.packages.${system}.flume;
            crew = inputs.crew.packages.${system}.crew;
            # timber's own flake's package, unchanged: its tagged tree
            # carries its version (timber's record 0031; core.44).
            timber = inputs.timber.packages.${system}.default;
            # boom's own flake's packages, unchanged: its tagged tree
            # carries its version, and its plugin is of the same tree at
            # boom's version (the-flakes-set-is-each-tool-at-a-release-tag;
            # plugins-come-from-the-tools-flake; design Decision 1 of the
            # change the-set-turns-boom-on-with-its-own-switch).
            inherit (inputs.boom.packages.${system}) boom boom-claude-plugin;
            # millpond's own flake's package, its tagged tree carrying its
            # version, its git crates fetched by their hashes
            # (nix/packages/millpond.nix; record 0033; core.44).
            millpond = pkgs.callPackage ./nix/packages/millpond.nix {
              package = inputs.millpond.packages.${system}.millpond;
              src = inputs.millpond;
            };
            # sluice's own flake's package, unchanged: its tagged tree
            # carries its version (sluice's record 0111; core.44).
            sluice = inputs.sluice.packages.${system}.default;
            inherit (inputs.herdr.packages.${system}) herdr;
            # Rex's own flake's package, unchanged: Rex's release binary at
            # the release Flume's Rex profile was checked against, its
            # version that release's (record 0023 as amended on
            # 2026-11-18).
            inherit (inputs.rex.packages.${system}) rex;
            worktrunk = import ./nix/packages/worktrunk.nix {
              package = inputs.worktrunk.packages.${system}.worktrunk;
              tag = tagOf (import ./flake.nix).inputs.worktrunk.url;
            };
            # Ghostty from the flake's nixpkgs, at the release Flume's window
            # profile was checked against: built from source on Linux, and on
            # macOS, where nothing builds its app from source, Ghostty's own
            # release as `ghostty-bin` gives it (design Decision 2).
            ghostty = if pkgs.stdenv.hostPlatform.isDarwin then pkgs.ghostty-bin else pkgs.ghostty;
            # portless by this flake's recipe from its source at its release
            # tag, as it publishes no flake (core.44).
            portless = pkgs.callPackage ./nix/packages/portless.nix { src = inputs.portless; };
            # crew's companions (record 0044, point 6): Pending You as it
            # publishes it on npm, run on the flake's Node.js 24.
            pendingyou = pkgs.callPackage ./nix/packages/pendingyou.nix { src = inputs.pendingyou; };
            # Plannotator and plannotator-tui, unchanged, through
            # numtide/llm-agents.nix's flake, which builds each from its
            # source at its release tag, since neither publishes a flake.
            inherit (inputs.llm-agents.packages.${system}) plannotator plannotator-tui;
          };
          pluginOf = tool: pkgs.callPackage ./nix/packages/herdr-plugin.nix { inherit tool; };
          plugins = {
            flume-herdr-plugin = pluginOf tools.flume;
            sluice-herdr-plugin = pluginOf tools.sluice;
          };
        in
        tools
        // plugins
        // {
          default = tools.boomdrive;
          # The way in: an app on macOS and a desktop entry on Linux that
          # runs `flume open` (design Decision 3).
          boomdrive-launcher = pkgs.callPackage ./nix/packages/launcher.nix { };
          # The set's marketplace of every Claude Code plugin its tools
          # ship but boom's, crew's companions', timber's, Flume's,
          # sluice's, crew's and worktrunk's (record 0044, point 2, and its
          # amendments of 2026-11-13 and 2026-11-18), which the modules
          # install into every Claude Code home of Flume's accounts and the
          # default home, the plugins of the tools the host installs
          # (record 0044, point 3). boom's own module loads boom's plugin,
          # so the marketplace does not list it
          # (the-set-installs-its-plugins-into-claude-code-only-by-claude-codes-own-commands;
          # design Decision 4 of the change
          # the-set-turns-boom-on-with-its-own-switch).
          # worktrunk's plugin is of its tree at its tag, as its package's
          # source holds only what its build compiles.
          boomdrive-claude-plugins = pkgs.callPackage ./nix/packages/claude-plugins.nix {
            inherit (tools)
              pendingyou
              plannotator
              timber
              flume
              sluice
              crew
              worktrunk
              ;
            worktrunkSource = inputs.worktrunk;
            skill = ./nix/packages/pendingyou-skill.md;
          };
          # The companions' herdr plugins, each at the commit the lock names
          # (record 0044, point 6): Annotate's bin holds its runtime and the
          # set's plannotator-tui, so herdr's link fetches nothing.
          pendingyou-herdr-plugin = pkgs.callPackage ./nix/packages/pendingyou-herdr-plugin.nix {
            src = inputs.herdr-pendingyou;
          };
          plannotator-herdr-plugin = pkgs.callPackage ./nix/packages/plannotator-herdr-plugin.nix {
            src = inputs.herdr-annotate;
            inherit (tools) plannotator-tui;
          };
          # timber's plugins/herdr at its tag, as Flume's and sluice's are,
          # outside `plugins`, so `herdr-plugins` stays theirs (design
          # Decisions 3 and 9).
          timber-herdr-plugin = pluginOf tools.timber;
          # The two plugins in one package a profile holds, which
          # `boomdrive setup` links from it (record 0009 as amended
          # 2026-11-11).
          herdr-plugins = pkgs.callPackage ./nix/packages/herdr-plugins.nix (
            plugins // { inherit (tools) boomdrive; }
          );
        };
      packages = lib.genAttrs systems packagesOf;

      # A platform's modules (design Decision 4): `boomdrive`, also
      # `default`, is the runner's service, its options the runner's file
      # (record 0020, core.46), with Flume's, sluice's, crew's, timber's and
      # boom's own modules, each as its tool's flake gives it at the tag the
      # lock names, none carried here (record 0023 as amended on
      # 2026-11-15, core.18); and each tool's module again, as its flake
      # gives it. Each tool is turned on by a switch of its own, its
      # module's `enable` or the Boomdrive module's, which the runner's
      # turns on, so a system that imports `default` without the runner
      # takes the tools it turns on and nothing else (record 0023 as amended
      # on 2026-11-18, core.63). boom's switch, `services.boom.enable`, is
      # the host's alone, with the runner or without: the runner's does not
      # turn it on, as it does not turn on crew's
      # (each-tool-of-the-set-has-a-switch-of-its-own; design Decisions 2
      # and 3 of the change the-set-turns-boom-on-with-its-own-switch).
      # Keyed, as Flume's, timber's and boom's are, so a system that
      # imports `default` and `boomdrive`, or `default` and timber's or
      # boom's flake's own module, takes each once.
      tools = [
        "flume"
        "sluice"
        "crew"
        "timber"
        "boom"
      ];
      modulesOf =
        platform: file:
        let
          toolOf = tool: inputs.${tool}."${platform}Modules".${tool};
        in
        rec {
          boomdrive = {
            _file = ./flake.nix;
            key = "github:agentplot/boomdrive#${platform}Modules.boomdrive";
            imports = [ (import file { inherit packages; }) ] ++ map toolOf tools;
          };
          default = boomdrive;
        }
        // lib.genAttrs tools toolOf;
      nixosModules = modulesOf "nixos" ./nix/modules/nixos.nix;
    in
    {
      inherit packages nixosModules;

      # Each tool's version in the set and the least version the set runs
      # with, for each system: `version` the system's package's, or null
      # where the set holds no package of that name, and `least` the one
      # nix/least-versions.nix names. A release's notes name them
      # (each-release-names-each-tools-least-version; design Decision 2 of
      # the change a-set-release-names-each-tools-version).
      lib.versions = lib.genAttrs systems (
        system:
        builtins.mapAttrs (tool: least: {
          version = packages.${system}.${tool}.version or null;
          inherit least;
        }) (import ./nix/least-versions.nix)
      );

      # The boot: a NixOS system with the module, booted on aarch64-linux,
      # the system the boxes run, and on no other system (record 0020 as
      # amended on 2026-11-14; nix/boot.nix).
      checks.aarch64-linux.boot = import ./nix/boot.nix {
        pkgs = pkgsOf "aarch64-linux";
        module = nixosModules.default;
        set = packages.aarch64-linux;
      };

      # A host's way in: the set on PATH, starting herdr on entering
      # (record 0023). The repository's own development shell is devenv's.
      devShells = lib.genAttrs systems (system: {
        default = import ./nix/shell.nix {
          pkgs = pkgsOf system;
          set = packages.${system};
        };
      });

      darwinModules = modulesOf "darwin" ./nix/modules/darwin.nix;
    };
}
