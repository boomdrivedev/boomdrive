{
  pkgs,
  lib,
  config,
  inputs,
  ...
}:

let
  # proto from its own release build: nixpkgs trails it by minor versions or
  # more. Linux takes the static musl build, so no loader needs patching.
  proto =
    let
      version = "0.63.1";
      system = pkgs.stdenv.hostPlatform.system;
      target =
        {
          aarch64-darwin = "aarch64-apple-darwin";
          x86_64-darwin = "x86_64-apple-darwin";
          aarch64-linux = "aarch64-unknown-linux-musl";
          x86_64-linux = "x86_64-unknown-linux-musl";
        }
        .${system} or (throw "proto ${version}: no release build for ${system}");
      hashes = {
        aarch64-apple-darwin = "8bfde4c862381eeb6e82d0858bb6215732cbd1e384e4eae45da8fa08095e0ffd";
        x86_64-apple-darwin = "aaaff78c7125de1b765f00177f35da75ee16fb1363e07632ace27213ff5d893b";
        aarch64-unknown-linux-musl = "111f5b6a38d3979ebafbc095c8d91ef69c99d1f018addb3582179d4ab91b3441";
        x86_64-unknown-linux-musl = "8596b98ccd833d1203e71931ba25e866d3239f9d3859c922a035a7b830f29d17";
      };
    in
    pkgs.stdenvNoCC.mkDerivation {
      pname = "proto";
      inherit version;
      src = pkgs.fetchurl {
        url = "https://github.com/moonrepo/proto/releases/download/v${version}/proto_cli-${target}.tar.xz";
        sha256 = hashes.${target};
      };
      sourceRoot = "proto_cli-${target}";
      installPhase = ''
        runHook preInstall
        install -Dm755 -t $out/bin proto proto-shim
        runHook postInstall
      '';
    };

  # The application toolchain .prototools pins (moon and Rust), on PATH.
  # proto's home is this repository's, in the git common dir so every
  # worktree shares it, and only this repository's pins are read.
  protoHome = ''
    PROTO_HOME="$(${lib.getExe pkgs.git} rev-parse --path-format=absolute --git-common-dir)/proto"
    export PROTO_HOME
  '';
  activate = ''
    ${protoHome}
    eval "$(${proto}/bin/proto activate bash --export --no-bin --config-mode upwards 2>/dev/null)"
  '';

  # git, which boomdrive:test runs: nixpkgs' build, pinned by devenv.lock
  # and asserted to be this version where it goes on PATH. Bump the version
  # with the lock.
  gitVersion = "2.55.0";

  # gh, which site-address/scripts/apply.sh reads the user's GitHub token
  # from (`gh auth token`) for the site's address's apply: nixpkgs' build,
  # pinned by devenv.lock and asserted to be this version as git is.
  ghVersion = "2.100.0";

  # recutils, whose recfix weir-branch runs on every record file it writes,
  # and so boomdrive-crew:test runs: nixpkgs' build, pinned by devenv.lock
  # and asserted to be this version as git is.
  recutilsVersion = "1.9";

  # The nix project's tools: the nix its type check and test evaluate
  # with, nixfmt its format runs, and statix, deadnix and actionlint its
  # lint runs. nixpkgs' builds, pinned by devenv.lock and asserted to be
  # these versions as git is. treefmt.nix's nixfmt and deadnix are the same
  # packages.
  nixVersion = "2.34.8";
  nixfmtVersion = "1.5.0";
  statixVersion = "0.5.8-unstable-2026-07-17";
  deadnixVersion = "1.3.2";
  actionlintVersion = "1.7.12";

  # cargo-nextest, which runs each crate's test task: each test in a
  # process of its own, so the gate finds a child a test leaves running
  # (each-tools-tests-run-under-cargo-nextest;
  # a-leaked-child-fails-its-test). nixpkgs' build, pinned by devenv.lock
  # and asserted to be this version, the one sluice's tree pins, so every
  # host that runs the gate runs the same (tools-at-their-pinned-versions).
  nextestVersion = "0.9.143";

  # cargo-deny, which root:licenses runs over the license of each crate
  # the workspace's build resolves, by deny.toml
  # (a-tools-dependencies-leave-its-license-free;
  # the-gates-use-cargo-deny-ast-grep-and-gitleaks): nixpkgs' build,
  # pinned by devenv.lock and asserted to be this version, the one boom's
  # tree pins, as git is.
  cargoDenyVersion = "0.20.2";

  # The site's tools: bun, which installs its packages and runs Astro, and
  # Node.js, which runs Astro's bin under bun, nixpkgs' builds pinned by
  # devenv.lock and asserted to be these versions as git is; and Biome,
  # which formats the site's TypeScript, JavaScript and CSS through
  # treefmt.nix, whose Biome is the same package
  # (each-tracked-file-has-a-formatter).
  bunVersion = "1.4.2";
  nodeVersion = "24.20.0";
  biomeVersion = "2.5.13";

  # flock, which nix:test's case of the places' compiler cache server's
  # refresh, nix/tests/caches-refresh.sh, takes the places' lock with, as
  # the refresh and rustc's wrapper of the set's logins do: nixpkgs'
  # build, pinned by devenv.lock and asserted to be this version as git
  # is.
  flockVersion = "0.4.0";

  # clang-format, which treefmt.nix runs over the launcher's menu,
  # nix/packages/launcher.m, the tree's one Objective-C file: nixpkgs'
  # clang-tools, pinned by devenv.lock and asserted to be this version as
  # git is. treefmt.nix's clang-format is the same package.
  clangFormatVersion = "21.1.8";

  # Vale, which the shell's prose runs over the site's words
  # (the-glossary-is-the-sites-one-vocabulary), from its own release, as
  # boomdrive-web's shell took it: nixpkgs trails it (3.17.1 against
  # 3.24.0). Bump the version and the four hashes from the release's
  # checksums file.
  valeVersion = "3.24.0";
  valeAssets = {
    aarch64-darwin = {
      os = "macOS_arm64";
      sha256 = "87b513f26499f6657c15cf7175ba5b058a7c1ff2bb2d4e07265db2dd43451e44";
    };
    x86_64-darwin = {
      os = "macOS_64-bit";
      sha256 = "eeb39e86f1daac27cc2a77fef3af1824d50559bdc22329fb25fb921c80c79472";
    };
    aarch64-linux = {
      os = "Linux_arm64";
      sha256 = "104cbd349279e50c4cb40adb70adf345d93cc4a3a0191f9e68bdccb97086b582";
    };
    x86_64-linux = {
      os = "Linux_64-bit";
      sha256 = "867534ddb678abca7f214bc4706ead0922bd5252ffe8035fc227013f66c8b214";
    };
  };
  vale =
    let
      system = pkgs.stdenv.hostPlatform.system;
      asset = valeAssets.${system} or (throw "vale ${valeVersion}: no release build for ${system}");
    in
    pkgs.stdenvNoCC.mkDerivation {
      pname = "vale";
      version = valeVersion;
      src = pkgs.fetchurl {
        url = "https://github.com/errata-ai/vale/releases/download/v${valeVersion}/vale_${valeVersion}_${asset.os}.tar.gz";
        inherit (asset) sha256;
      };
      sourceRoot = ".";
      installPhase = ''
        runHook preInstall
        install -Dm755 vale $out/bin/vale
        runHook postInstall
      '';
    };

  # macOS's /bin/sh, bash 3.2.57 in POSIX mode, which nix:mac-sh reads the
  # scripts a Mac runs by /bin/sh with: nix/modules/activate.sh, which the
  # nix-darwin module's activation runs as `/bin/sh activate.sh`, and
  # nix/packages/launcher.sh, the launcher's script, run by its `#!/bin/sh`
  # (the-gate-reads-each-mac-script-with-macos-bin-sh). Built from GNU's
  # release of the version Apple's /bin/sh reports, since nixpkgs carries
  # no bash 3 and a Linux host that runs the gate has no such /bin/sh of
  # its own (tools-at-their-pinned-versions).
  # Its parser is made again from parse.y by bison, since the release's
  # y.tab.c predates its patches, and its C, of 2006, is compiled as C89
  # with the warnings today's compilers make errors let pass. Given to
  # nix:mac-sh by its path and on no PATH, so the shell's sh and bash stay
  # nixpkgs' bash 5.
  macShVersion = "3.2.57";
  macSh = pkgs.stdenv.mkDerivation {
    pname = "bash";
    version = macShVersion;
    src = pkgs.fetchurl {
      url = "mirror://gnu/bash/bash-${macShVersion}.tar.gz";
      hash = "sha256-P6na+F6/NQaPCQzlEoPd7rPHXrW8cLGkp8sFhov+BqQ=";
    };
    nativeBuildInputs = [ pkgs.bison ];
    configureFlags = [
      "--without-bash-malloc"
      "--disable-nls"
    ];
    env = {
      YACC = "bison -y";
      NIX_CFLAGS_COMPILE = lib.concatStringsSep " " [
        "-std=gnu89"
        "-fcommon"
        "-Wno-implicit-function-declaration"
        "-Wno-implicit-int"
        "-Wno-int-conversion"
        "-Wno-incompatible-pointer-types"
      ];
    };
    hardeningDisable = [ "format" ];
    meta.mainProgram = "bash";
  };

  # The flake's inputs as flake.lock locks them, fetched by this shell
  # outside the gate's sandbox.
  flakeInputs = import ./nix/inputs.nix { };

  # The notes' tools
  # (boomdrives-version-is-git-cliffs-from-its-conventional-commits):
  # git-cliff, which renders the notes under cliff.toml, for root:releases
  # and release-preview, and convco, which root:commits holds each commit
  # to the convention with. The flake's nixpkgs' builds, pinned by
  # flake.lock and asserted to be these versions as git is
  # (tools-at-their-pinned-versions).
  gitCliffVersion = "2.14.2";
  convcoVersion = "0.7.2";
  # jq, which nix:test's cases of the activation's Claude Code step run,
  # and whose version root:toolchain reads: the flake's nixpkgs' build
  # (tools-at-their-pinned-versions).
  jqVersion = "1.8.2";
  flakePkgs = flakeInputs.inputs.nixpkgs.legacyPackages.${pkgs.stdenv.hostPlatform.system};

  # taplo, which the policies project's checks run: its format over the
  # library's TOML, its type check of each policy against the JSON Schema
  # of the format it names, and its reading of a policy as JSON. The
  # flake's nixpkgs' build, asserted to be this version as jq is, and the
  # package treefmt's taplo runs, so the root's format and the library's
  # read TOML alike (tools-at-their-pinned-versions).
  taploVersion = "0.10.0";
  taplo =
    assert flakePkgs.taplo.version == taploVersion;
    flakePkgs.taplo;

  # shellcheck and shfmt, which the examples project's lint and format run
  # over the family's example and its test: this shell's nixpkgs' builds,
  # asserted to be these versions as taplo is, and the packages treefmt's
  # shellcheck and shfmt run, so the root's format and the project's read
  # each script alike (tools-at-their-pinned-versions).
  shellcheckVersion = "0.11.0";
  shellcheck =
    assert pkgs.shellcheck.version == shellcheckVersion;
    pkgs.shellcheck;
  shfmtVersion = "3.14.1";
  shfmt =
    assert pkgs.shfmt.version == shfmtVersion;
    pkgs.shfmt;

  # The flake's outputs, called with the lock's inputs as nix/tests calls
  # them.
  setOutputs =
    let
      outputs = (import ./flake.nix).outputs (flakeInputs.inputs // { inherit self; });
      self = outputs // {
        outPath = toString ./.;
        inherit (flakeInputs) inputs;
        inherit outputs;
        _type = "flake";
      };
    in
    outputs;

  # The set the runner's tests prove
  # (the-gate-proves-the-flakes-set-with-its-own-binaries): the flake's own
  # packages for this shell's system, so they are the paths the family's
  # cache holds.
  set = setOutputs.packages.${pkgs.stdenv.hostPlatform.system};

  # The set's Flume's own write of an account's host.toml, compiled from
  # the source flake.lock locks Flume at (nix/flume-attach.nix).
  flumeAttach = import ./nix/flume-attach.nix {
    inherit (flakeInputs.inputs.flume.packages.${pkgs.stdenv.hostPlatform.system}) flume;
  };

  # The packages site/bun.lock locks, as bun's install cache holds them,
  # fetched by this shell outside the gate's sandbox, from which
  # site:install installs with no network. flume's function at the set's
  # flume tag, flake.lock's input `flume`, which owns how a site's packages
  # reach a sandboxed gate (flumes-site-installs-its-packages-with-no-network);
  # a tag that changes its arguments fails this shell's evaluation in the
  # change that moves it
  # (the-gate-proves-the-flakes-set-with-its-own-binaries).
  sitePackages = import "${flakeInputs.inputs.flume}/site/packages.nix" {
    inherit pkgs lib;
    lock = ./site/bun.lock;
    manifest = ./site/package.json;
  };

  # The packages site-address/bun.lock locks, the Alchemy program's that
  # declares the site's address, fetched by this shell outside the gate's
  # sandbox by the same function at the same tag, from which
  # site-address:install installs with no network, as site:install does.
  siteAddressPackages = import "${flakeInputs.inputs.flume}/site/packages.nix" {
    inherit pkgs lib;
    lock = ./site-address/bun.lock;
    manifest = ./site-address/package.json;
  };

  # OpenSpec, which root:specs and root:changes validate with: flume's
  # release, built as nixpkgs builds its older one. Bump the version, then
  # each hash from the mismatch the build reports.
  openspecVersion = "1.14.3";
  openspec = pkgs.openspec.overrideAttrs (
    finalAttrs: _: {
      version = openspecVersion;
      src = pkgs.fetchFromGitHub {
        owner = "Fission-AI";
        repo = "OpenSpec";
        tag = "v${finalAttrs.version}";
        hash = "sha256-tdTX0nkDe/aNZgLckh6/B6BtoSb40w0Y5qzg+d1LjHU=";
      };
      pnpmDeps = pkgs.fetchPnpmDeps {
        inherit (finalAttrs) pname version src;
        pnpm = pkgs.pnpm_10;
        fetcherVersion = 3;
        hash = "sha256-fKm4sBdTDeQfIiE0k301jtRbiuJrBE7YIEBu8RZxuXI=";
      };
    }
  );

  # devenv's own script that makes the files it declares, Claude Code's
  # among them, run from the repository's root.
  writeFiles = ''
    cd ${lib.escapeShellArg config.devenv.root} || exit
    ${config.tasks."devenv:files".exec}
  '';

  # Allium's checker, run by models:typecheck over the design models
  # (models/). From its own release: nixpkgs holds none. Bump the version
  # and the four hashes from the release's assets' digests.
  alliumVersion = "3.7.2";
  alliumAssets = {
    aarch64-darwin = {
      target = "aarch64-apple-darwin";
      sha256 = "3de3acfbc7874d92c63ce4fbb92ff4333348743471b885ed15318e9401f6fc36";
    };
    x86_64-darwin = {
      target = "x86_64-apple-darwin";
      sha256 = "15bf4e8e46fb76634572a03b90b9ccb7c53bb3a05db8cbd5080634c783911393";
    };
    aarch64-linux = {
      target = "aarch64-unknown-linux-gnu";
      sha256 = "6a21afc1347bfcdb82e566ddf696e1e0b5aa56fe4acbc3428bd29f33c00a2465";
    };
    x86_64-linux = {
      target = "x86_64-unknown-linux-gnu";
      sha256 = "f299548d8401a761ea5059abd202d1918da4c4ec445dc6c62db287755bf961da";
    };
  };
  alliumAsset = alliumAssets.${pkgs.stdenv.hostPlatform.system};
  allium = pkgs.stdenvNoCC.mkDerivation {
    pname = "allium";
    version = alliumVersion;
    src = pkgs.fetchurl {
      url = "https://github.com/juxt/allium-tools/releases/download/v${alliumVersion}/allium-${alliumAsset.target}.tar.gz";
      inherit (alliumAsset) sha256;
    };
    sourceRoot = ".";
    installPhase = "install -Dm755 allium $out/bin/allium";
  };
in
{
  # The system tools are this file's, pinned by devenv.lock, and the
  # release's flake.lock's; moon and Rust are .prototools', installed by
  # the boomdrive:proto:install task on entering the shell and activated by
  # enterShell. git, gh, recutils, OpenSpec, the nix project's tools, the
  # release's, the policy library's taplo, the example's shellcheck and
  # shfmt, the site's and clang-format are the releases pinned above, never
  # the host's
  # (tools-at-their-pinned-versions).
  packages = [
    # Allium's checker (models:typecheck).
    allium
    (
      assert pkgs.git.version == gitVersion;
      pkgs.git
    )
    (
      assert pkgs.gh.version == ghVersion;
      pkgs.gh
    )
    (
      assert pkgs.recutils.version == recutilsVersion;
      pkgs.recutils
    )
    (
      assert pkgs.nix.version == nixVersion;
      pkgs.nix
    )
    (
      assert pkgs.nixfmt.version == nixfmtVersion;
      pkgs.nixfmt
    )
    (
      assert pkgs.statix.version == statixVersion;
      pkgs.statix
    )
    (
      assert pkgs.deadnix.version == deadnixVersion;
      pkgs.deadnix
    )
    (
      assert pkgs.actionlint.version == actionlintVersion;
      pkgs.actionlint
    )
    (
      assert pkgs.cargo-nextest.version == nextestVersion;
      pkgs.cargo-nextest
    )
    # The license of each crate the workspace's build resolves
    # (root:licenses; deny.toml).
    (
      assert pkgs.cargo-deny.version == cargoDenyVersion;
      pkgs.cargo-deny
    )
    (
      assert pkgs.bun.version == bunVersion;
      pkgs.bun
    )
    (
      assert pkgs.nodejs_24.version == nodeVersion;
      pkgs.nodejs_24
    )
    (
      assert pkgs.biome.version == biomeVersion;
      pkgs.biome
    )
    (
      assert pkgs.flock.version == flockVersion;
      pkgs.flock
    )
    # treefmt's clang-format, which lays out nix/packages/launcher.m.
    (
      assert pkgs.clang-tools.version == clangFormatVersion;
      pkgs.clang-tools
    )
    vale
    (
      assert flakePkgs.git-cliff.version == gitCliffVersion;
      flakePkgs.git-cliff
    )
    (
      assert flakePkgs.jq.version == jqVersion;
      flakePkgs.jq
    )
    (
      assert flakePkgs.convco.version == convcoVersion;
      flakePkgs.convco
    )
    taplo
    shellcheck
    shfmt
    proto
    openspec
  ];

  # The flake's inputs as flake.lock locks them, fetched by this shell
  # outside the gate's sandbox and given to the nix project's checks by
  # their store paths, which they read with no network and no nix daemon.
  env.BOOMDRIVE_FLAKE_INPUTS = builtins.toJSON flakeInputs.paths;

  # The site's packages, given to site:install by their store path
  # (site/scripts/install.sh).
  env.BOOMDRIVE_SITE_PACKAGES = "${sitePackages}";

  # The site's address's packages, given to site-address:install by their
  # store path (site-address/scripts/install.sh).
  env.BOOMDRIVE_SITE_ADDRESS_PACKAGES = "${siteAddressPackages}";

  # Alchemy's telemetry off wherever the shell runs it, as the cloud's
  # shell turns it off: site-address/scripts/apply.sh refuses to run
  # without it.
  env.ALCHEMY_TELEMETRY_DISABLED = "1";

  # crew's setup skill, from crew's tree at the tag devenv.yaml's input
  # `crew` names, given to site:build by its store path: the build publishes
  # this file, as it stands, at /start/setting-up-crew/SKILL.md at the root
  # of boomdrive.dev (src/pages/start/setting-up-crew/SKILL.md.ts). A new
  # skill reaches the site by moving the input's tag and running
  # `devenv update crew`.
  env.BOOMDRIVE_CREW_SKILL = "${inputs.crew}/plugin/skills/setting-up-crew/SKILL.md";

  # The set's Flume and sluice, given to the runner's tests by their paths
  # (crates/boomdrive/tests/family.rs) and on no PATH, so a shell's `sluice
  # exec` still runs the host's sluice. The shell substitutes them from the
  # family's cache where the host's nix trusts it, and builds them where it
  # does not. It pushes nothing: the cache's workflow alone pushes
  # (the-set-reaches-a-host-from-the-familys-cache), until the user rules
  # on devenv's own push.
  env.BOOMDRIVE_SET_FLUME = lib.getExe set.flume;
  env.BOOMDRIVE_SET_SLUICE = lib.getExe set.sluice;

  # The set's other tools that read an account's host.toml, and the set's
  # Flume's own write of one with no cloud (nix/flume-attach.nix), given
  # the same way to the runner's test that each tool reads the file its
  # set's Flume writes (crates/boomdrive/tests/host_toml.rs).
  env.BOOMDRIVE_SET_BOOM = lib.getExe set.boom;
  env.BOOMDRIVE_SET_HEADWATER = lib.getExe set.headwater;
  env.BOOMDRIVE_SET_MILLPOND = lib.getExe set.millpond;
  env.BOOMDRIVE_SET_ROLLWAY = lib.getExe set.rollway;
  env.BOOMDRIVE_SET_TIMBER = lib.getExe set.timber;
  env.BOOMDRIVE_SET_FLUME_ATTACH = lib.getExe flumeAttach;

  # macOS's /bin/sh, given to nix:mac-sh by its path and on no PATH.
  env.BOOMDRIVE_MAC_SH = lib.getExe macSh;
  cachix.pull = [ "boomdrive" ];

  # Claude Code's project files (boomdrives-devenv-declares-its-mcp-servers):
  # .mcp.json from the servers below and .claude/settings.json, each a
  # regular file devenv copies out of the store at every entry to the shell
  # and git ignores. Never a link into the store: Claude Code watches a
  # project's settings by their real path, so a link had every session
  # watching all of /nix/store and reading it again at every change to the
  # store, which on 2026-11-11 held a host's store behind its sessions and
  # hung every program from it. The servers are hosted, need no sign-in and
  # start no process on the host: devenv's, which searches packages and
  # devenv's options, named here because a list of the repository's own
  # replaces devenv's default; and Astro's documentation, astro-docs, for
  # the Astro release site/package.json pins. Every server named is
  # approved by name in the settings, so a session in a trusted folder, a
  # place among them, starts them and asks nothing. OpenSpec's skills and
  # commands under .claude/ are tracked, as the openspec pinned above
  # writes them, and written again when that pin moves: `openspec init
  # --tools claude --profile custom`, with the user's OpenSpec
  # configuration naming sluice's ten workflows, propose, explore, new,
  # continue, apply, ff, sync, archive, bulk-archive and verify.
  claude.code = {
    enable = true;
    mcpServers."mcp.devenv.sh" = {
      type = "http";
      url = "https://mcp.devenv.sh";
    };
    mcpServers.astro-docs = {
      type = "http";
      url = "https://mcp.docs.astro.build/mcp";
    };
  };
  files.${config.claude.code.settingsPath} = {
    json.enabledMcpjsonServers = lib.attrNames config.claude.code.mcpServers;
    copyMode = "copy";
  };
  files.".mcp.json".copyMode = "copy";

  # moon's task archives (.moon/cache/outputs) are a link into the git common
  # dir, so every worktree shares them. The rest of .moon/cache records the
  # checkout's absolute paths and stays its own.
  enterShell = ''
    # devenv's files, Claude Code's above, made here as well as by devenv's
    # own task: a place's readiness is sluice's equip, which sources this
    # script from `devenv print-dev-env` and runs no task, and the agent
    # started after it reads them as it starts
    # (boomdrives-devenv-declares-its-mcp-servers). Its words go to no
    # output a caller reads the environment from, and a working copy where
    # they cannot be written still gets its shell.
    if ! (${writeFiles}) >/dev/null; then
      echo "devenv.nix: Claude Code's files were not written in ${config.devenv.root}" >&2
    fi
    if _moon_root="$(git rev-parse --show-toplevel 2>/dev/null)" &&
      _moon_common="$(git rev-parse --path-format=absolute --git-common-dir 2>/dev/null)"; then
      _moon_cache="$_moon_root/.moon/cache"
      [ -L "$_moon_cache" ] && rm -f "$_moon_cache"
      mkdir -p "$_moon_common/moon-outputs" "$_moon_cache"
      if [ ! -L "$_moon_cache/outputs" ]; then
        rm -rf "$_moon_cache/outputs"
        ln -s "$_moon_common/moon-outputs" "$_moon_cache/outputs"
      fi
      # moon puts $MOON_HOME/bin on every task's PATH too: this repository's,
      # beside proto's, so no moon of the user's runs in a task.
      MOON_HOME="$_moon_common/moon-home"
      export MOON_HOME
    fi
    unset _moon_root _moon_common _moon_cache
    # A sluice run is handed its share of the host's cores (SLUICE_JOBS):
    # cargo builds and runs tests with that many, so the runs the host's
    # bound lets go at once share its cores rather than each taking them
    # all. A session's own shell, with no SLUICE_JOBS, keeps every core.
    if [ -n "''${SLUICE_JOBS:-}" ]; then
      CARGO_BUILD_JOBS="$SLUICE_JOBS"
      RUST_TEST_THREADS="$SLUICE_JOBS"
      export CARGO_BUILD_JOBS RUST_TEST_THREADS
    fi
    # Only activates: sluice sources this inside its executor, where
    # nothing may be installed.
    ${activate}
  '';

  # The versions .prototools lists, installed on entering the shell, before
  # enterShell activates them and before devenv's own treefmt run formats
  # with the pinned rustfmt. Rust is rustup's first, with the components
  # rust-toolchain.toml names: proto's own install of it leaves them out.
  # A task, not part of enterShell: the script `devenv print-dev-env` prints
  # holds enterShell and none of the tasks, so a check run sourcing it never
  # installs.
  tasks."boomdrive:proto:install" = {
    exec = ''
      cd "$(${lib.getExe pkgs.git} rev-parse --show-toplevel)"
      ${pkgs.rustup}/bin/rustup toolchain install
      ${protoHome}
      ${proto}/bin/proto install --config-mode upwards
    '';
    before = [
      "devenv:enterShell"
      "devenv:treefmt:run"
    ];
  };

  # The notes since the newest tag: git-cliff's, under cliff.toml, headed
  # `Unreleased`, since timber's publish names each version, so the
  # preview names none. It writes nothing.
  scripts.release-preview = {
    description = "The notes since the newest tag, git-cliff's under cliff.toml, headed Unreleased: timber's publish names the version";
    exec = ''
      set -euo pipefail
      cd "$(git rev-parse --show-toplevel)"
      exec git-cliff --unreleased
    '';
  };

  # The site's scripts, each run in site/, each check the gate's own task
  # but Vale, the writers' own.
  scripts.vocab = {
    description = "The glossary into Vale's vocabulary and terms: moon run site:vocab";
    exec = ''
      cd "$DEVENV_ROOT/site"
      exec moon run site:vocab "$@"
    '';
  };
  # Vale is the writers' check of their words and no task of the gate's
  # (the-glossary-is-the-sites-one-vocabulary): prose writes the
  # vocabulary, then runs Vale, and site-check runs it after the site's own
  # tasks.
  scripts.prose = {
    description = "Vale over the site's words, after vocab: the writers' own, no task of the gate's";
    exec = ''
      cd "$DEVENV_ROOT/site"
      moon run site:vocab && exec vale src/content "$@"
    '';
  };
  scripts.site-check = {
    description = "The site's checks: its type check, build and tests, then Vale over its words";
    exec = ''
      cd "$DEVENV_ROOT/site"
      moon run site:check site:build site:test "$@" && exec prose
    '';
  };
  scripts.site-dev = {
    description = "The site on localhost, drafts included";
    exec = ''
      cd "$DEVENV_ROOT/site"
      moon run site:install
      exec bun run dev "$@"
    '';
  };
  # The site served in a place, for a preview: run as `sluice exec <branch>
  # -- site-serve`, on the port sluice holds for the worktree
  # (.config/sluice.toml). devenv's process manager keeps it up once the
  # command exits; `sluice release` runs site-stop.
  scripts.site-serve = {
    description = "The place's own site on its web port, for a preview";
    exec = ''
      if [ -z "''${SLUICE_PORT_WEB:-}" ]; then
        echo "site-serve: SLUICE_PORT_WEB is unset; run it as \`sluice exec <branch> -- site-serve\`" >&2
        exit 1
      fi
      mkdir -p "$DEVENV_STATE"
      echo "$SLUICE_PORT_WEB" >"$DEVENV_STATE/site-port"
      devenv up -d site || exit 1
      for _ in $(seq 120); do
        if (exec 3<>"/dev/tcp/127.0.0.1/$SLUICE_PORT_WEB") 2>/dev/null; then
          echo "http://127.0.0.1:$SLUICE_PORT_WEB/"
          exit 0
        fi
        sleep 0.5
      done
      echo "site-serve: nothing answered on port $SLUICE_PORT_WEB after a minute" >&2
      exit 1
    '';
  };
  # Nothing to do where nothing was served, which is every candidate's
  # release. A port file left by a process manager that is gone (a reboot)
  # is done once nothing answers on its port.
  scripts.site-stop = {
    description = "Stops the site site-serve served";
    exec = ''
      [ -f "$DEVENV_STATE/site-port" ] || exit 0
      port="$(cat "$DEVENV_STATE/site-port")"
      rm -f "$DEVENV_STATE/site-port"
      devenv processes down 2>/dev/null ||
        ! (exec 3<>"/dev/tcp/127.0.0.1/$port") 2>/dev/null
    '';
  };

  # The dev server site-serve starts, on the port it wrote for the place.
  processes.site.exec = ''
    cd "$DEVENV_ROOT/site"
    exec bun run dev --host 127.0.0.1 --port "$(cat "$DEVENV_STATE/site-port")"
  '';

  treefmt.enable = true;
  treefmt.config = {
    imports = [ ./treefmt.nix ];
    projectRootFile = "devenv.nix";
    programs.taplo.package = taplo;
    # The shellcheck and shfmt on the shell's PATH, which the examples
    # project's lint and format run (tools-at-their-pinned-versions).
    programs.shellcheck.package = shellcheck;
    programs.shfmt.package = shfmt;
  };
}
